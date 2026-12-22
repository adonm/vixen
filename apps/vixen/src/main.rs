//! Vixen — minimal, zero-`unsafe`, GPU-rendered reading browser on Rune.
//!
//! Modes:
//! - `vixen [url-or-file]`                 Open native Rune desktop browser
//! - `vixen --dump [text|json] <target>`   Headless layout dump (no display required)
//! - `vixen --js <expression>`             Run the Nova-style handle-based JS VM
//! - `vixen --snap out.png [--scene ...]`  Headless Rune PNG screenshot render

#![forbid(unsafe_code)]

mod caps;
mod render;

use std::process::ExitCode;

use caps::{HostClock, HostFs, HostNet};
use render::{render_document, rgba};
use rune::tok::TextStyle;
use rune::{
    App, AppSpec, Cx, El, Latest, ScrollSpec, TextEdit, Tx, col, el, hairline, row, spacer, text,
    text_input,
};
use vixen_browser::{BrowserState, fetch_with_caps, resolve_omnibox};
use vixen_cap::{ClockCap, PermissionPolicy, Url};
use vixen_js::JsVm;
use vixen_style::Palette;

struct FetchOutcome {
    url: Url,
    push_history: bool,
    load_ms: u64,
    result: Result<String, String>,
}

struct VixenApp {
    browser: BrowserState,
    address: TextEdit,
    find_edit: TextEdit,
    fetcher: Latest<FetchOutcome>,
}

impl VixenApp {
    fn new(initial_url: Option<String>) -> Self {
        let mut browser = BrowserState::new(860.0, true);
        if let Some(target) = initial_url {
            let net = HostNet;
            let fs = HostFs;
            let clock = HostClock;
            if let Err(err) = browser.navigate_blocking(&target, &net, &fs, &clock)
                && let Ok(u) = resolve_omnibox(&target)
            {
                browser.commit_error(u, &err.to_string());
            }
        }
        let addr_text = browser.active().url.to_string();
        Self {
            browser,
            address: TextEdit::new(&addr_text),
            find_edit: TextEdit::new(""),
            fetcher: Latest::default(),
        }
    }

    fn sync_address_bar(&mut self) {
        self.address = TextEdit::new(self.browser.active().url.to_string());
    }

    fn navigate(&mut self, input: String, push_history: bool) {
        let url = match resolve_omnibox(&input) {
            Ok(u) => u,
            Err(e) => {
                let fallback = Url::parse("vixen://welcome").unwrap();
                self.browser.commit_error(fallback, &e.to_string());
                self.sync_address_bar();
                return;
            }
        };

        if url.scheme == "vixen" || url.scheme == "file" {
            let net = HostNet;
            let fs = HostFs;
            let clock = HostClock;
            let start = clock.now_ms();
            match fetch_with_caps(&url, &mut self.browser.policy, &net, &fs, &clock) {
                Ok(resp) => {
                    let elapsed = clock.now_ms().saturating_sub(start);
                    self.browser
                        .commit_page(resp.final_url, resp.body, push_history, elapsed);
                }
                Err(e) => self.browser.commit_error(url, &e.to_string()),
            }
            self.sync_address_bar();
            return;
        }

        self.browser.active_mut().loading = true;
        self.address = TextEdit::new(url.to_string());
        let mut policy_snapshot: PermissionPolicy = self.browser.policy.clone();
        self.fetcher.request(url.clone(), move |target| {
            let net = HostNet;
            let fs = HostFs;
            let clock = HostClock;
            let start = clock.now_ms();
            let result = fetch_with_caps(&target, &mut policy_snapshot, &net, &fs, &clock)
                .map(|r| r.body)
                .map_err(|e| e.to_string());
            let load_ms = clock.now_ms().saturating_sub(start);
            FetchOutcome {
                url: target,
                push_history,
                load_ms,
                result,
            }
        });
    }
}

fn on_link_press(app: &mut VixenApp, href: String, new_tab: bool) {
    if new_tab {
        app.browser.new_tab();
    }
    app.navigate(href, true);
}

fn view(app: &VixenApp, _cx: &mut Cx<VixenApp>) -> El {
    let pal = app.browser.palette();
    let active = app.browser.active();

    let tab_bar = render_tab_bar(app, pal);
    let toolbar = render_toolbar(app, pal);
    let bookmarks_bar = render_bookmarks_bar(app, pal);

    let mut body_row = row().w_full().grow(1.0).shrink().fill(rgba(pal.bg));

    let doc_view = col()
        .key("viewport")
        .grow(1.0)
        .shrink()
        .h_full()
        .pt(22.0)
        .pr(28.0)
        .pb(48.0)
        .pl(28.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(render_document(
            &active.doc,
            pal,
            active.zoom,
            &app.browser.find_query,
            on_link_press,
        ));
    body_row = body_row.child(doc_view);

    if app.browser.inspector_open {
        body_row = body_row.child(render_inspector(app, pal));
    }

    let status_bar = render_status_bar(app, pal);

    let mut root = col()
        .w_full()
        .h_full()
        .fill(rgba(pal.bg))
        .child(tab_bar)
        .child(hairline(rgba(pal.border)))
        .child(toolbar);

    if app.browser.find_open {
        root = root.child(render_find_bar(app, pal));
    }

    root.child(bookmarks_bar)
        .child(hairline(rgba(pal.border)))
        .child(body_row)
        .child(hairline(rgba(pal.border)))
        .child(status_bar)
}

fn render_tab_bar(app: &VixenApp, pal: Palette) -> El {
    let mut strip = row()
        .key("tab-bar")
        .w_full()
        .h(38.0)
        .px(10.0)
        .gap(6.0)
        .center_y()
        .fill(rgba(pal.surface));

    let brand = text("VIXEN")
        .font(TextStyle::new(11.5, 700.0))
        .color(rgba(pal.accent));
    strip = strip.child(el().px(6.0).child(brand));

    for (idx, tab) in app.browser.tabs.iter().enumerate() {
        let is_active = idx == app.browser.active_tab;
        let title = if tab.title.chars().count() > 26 {
            let cut: String = tab.title.chars().take(25).collect();
            format!("{cut}…")
        } else {
            tab.title.clone()
        };
        let fill = if is_active {
            rgba(pal.bg)
        } else {
            rgba(pal.surface)
        };
        let fg = if is_active {
            rgba(pal.text)
        } else {
            rgba(pal.muted)
        };

        let mut pill = row()
            .key(format!("tab-{}", tab.id.0))
            .h(28.0)
            .px(10.0)
            .gap(8.0)
            .center_y()
            .radius(7.0)
            .fill(fill)
            .border(1.0, rgba(if is_active { pal.border } else { pal.surface }))
            .child(text(title).font(TextStyle::new(12.5, 500.0)).color(fg))
            .on_press(move |a: &mut VixenApp| {
                a.browser.select_tab(idx);
                a.sync_address_bar();
            });

        if app.browser.tabs.len() > 1 {
            pill = pill.child(
                el().key(format!("close-tab-{}", tab.id.0))
                    .px(4.0)
                    .child(
                        text("×")
                            .font(TextStyle::new(13.0, 500.0))
                            .color(rgba(pal.muted)),
                    )
                    .on_press(move |a: &mut VixenApp| {
                        a.browser.close_tab(idx);
                        a.sync_address_bar();
                    }),
            );
        }
        strip = strip.child(pill);
    }

    let add_btn = el()
        .key("new-tab")
        .size(26.0, 26.0)
        .center()
        .radius(6.0)
        .fill(rgba(pal.bg))
        .border(1.0, rgba(pal.border))
        .child(
            text("+")
                .font(TextStyle::new(14.0, 650.0))
                .color(rgba(pal.text)),
        )
        .on_press(|a: &mut VixenApp| {
            a.browser.new_tab();
            a.sync_address_bar();
        });

    strip.child(add_btn).child(spacer())
}

fn render_toolbar(app: &VixenApp, pal: Palette) -> El {
    let active = app.browser.active();
    let nav_btn = |key: &'static str, label: &'static str, enabled: bool| {
        el().key(key)
            .h(30.0)
            .px(9.0)
            .center()
            .radius(7.0)
            .fill(rgba(pal.surface))
            .border(1.0, rgba(pal.border))
            .child(
                text(label)
                    .font(TextStyle::new(12.5, 600.0))
                    .color(rgba(if enabled { pal.text } else { pal.muted })),
            )
    };

    let back = nav_btn("btn-back", "←", active.can_back()).on_press(|a: &mut VixenApp| {
        if let Some(url) = a.browser.go_back_url() {
            a.navigate(url.to_string(), false);
        }
    });
    let fwd = nav_btn("btn-fwd", "→", active.can_forward()).on_press(|a: &mut VixenApp| {
        if let Some(url) = a.browser.go_forward_url() {
            a.navigate(url.to_string(), false);
        }
    });
    let reload = nav_btn("btn-reload", if active.loading { "…" } else { "↻" }, true).on_press(
        |a: &mut VixenApp| {
            let cur = a.browser.active().url.to_string();
            a.navigate(cur, false);
        },
    );

    let omnibox = text_input(&app.address, TextStyle::new(13.5, 400.0))
        .key("omnibox")
        .label("Address bar")
        .placeholder("Enter URL, local HTML path, or search…", rgba(pal.muted))
        .color(rgba(pal.text))
        .grow(1.0)
        .h(32.0)
        .px(10.0)
        .py(7.0)
        .radius(8.0)
        .fill(rgba(pal.surface))
        .border(1.0, rgba(pal.border))
        .on_edit(|a: &mut VixenApp| &mut a.address)
        .on_submit(|a: &mut VixenApp, _| {
            let target = a.address.text.clone();
            a.navigate(target, true);
        });

    let find_btn = nav_btn("btn-find", "Find", true).on_press(|a: &mut VixenApp| {
        a.browser.find_open = !a.browser.find_open;
    });
    let js_btn = el()
        .key("btn-js")
        .h(30.0)
        .px(9.0)
        .center()
        .radius(7.0)
        .fill(rgba(pal.surface))
        .border(
            1.0,
            rgba(if app.browser.policy.default_scripting {
                pal.accent
            } else {
                pal.border
            }),
        )
        .child(
            text(if app.browser.policy.default_scripting {
                "JS: On"
            } else {
                "JS: Off"
            })
            .font(TextStyle::new(12.0, 600.0))
            .color(rgba(if app.browser.policy.default_scripting {
                pal.accent
            } else {
                pal.muted
            })),
        )
        .on_press(|a: &mut VixenApp| a.browser.toggle_scripting());

    let theme_btn = nav_btn(
        "btn-theme",
        if app.browser.dark_mode {
            "Light"
        } else {
            "Dark"
        },
        true,
    )
    .on_press(|a: &mut VixenApp| a.browser.toggle_theme());

    let inspect_btn = el()
        .key("btn-inspect")
        .h(30.0)
        .px(9.0)
        .center()
        .radius(7.0)
        .fill(rgba(if app.browser.inspector_open {
            pal.accent
        } else {
            pal.surface
        }))
        .border(1.0, rgba(pal.border))
        .child(
            text("Inspect")
                .font(TextStyle::new(12.0, 600.0))
                .color(rgba(if app.browser.inspector_open {
                    pal.bg
                } else {
                    pal.text
                })),
        )
        .on_press(|a: &mut VixenApp| a.browser.inspector_open = !a.browser.inspector_open);

    row()
        .key("toolbar")
        .w_full()
        .h(46.0)
        .px(12.0)
        .gap(8.0)
        .center_y()
        .fill(rgba(pal.bg))
        .child(back)
        .child(fwd)
        .child(reload)
        .child(omnibox)
        .child(find_btn)
        .child(js_btn)
        .child(theme_btn)
        .child(inspect_btn)
}

fn render_find_bar(app: &VixenApp, pal: Palette) -> El {
    let count = app
        .browser
        .active()
        .doc
        .find_matches(&app.browser.find_query)
        .len();
    let input = text_input(&app.find_edit, TextStyle::new(13.0, 400.0))
        .key("find-input")
        .label("Find in page")
        .placeholder("Find in page…", rgba(pal.muted))
        .color(rgba(pal.text))
        .w(260.0)
        .h(28.0)
        .px(8.0)
        .py(5.0)
        .radius(6.0)
        .fill(rgba(pal.bg))
        .border(1.0, rgba(pal.border))
        .on_edit(|a: &mut VixenApp| &mut a.find_edit)
        .on_submit(|a: &mut VixenApp, _| {
            a.browser.find_query = a.find_edit.text.clone();
        });

    let apply = el()
        .key("find-apply")
        .h(28.0)
        .px(10.0)
        .center()
        .radius(6.0)
        .fill(rgba(pal.bg))
        .border(1.0, rgba(pal.border))
        .child(
            text("Highlight")
                .font(TextStyle::new(12.0, 500.0))
                .color(rgba(pal.text)),
        )
        .on_press(|a: &mut VixenApp| a.browser.find_query = a.find_edit.text.clone());

    let clear = el()
        .key("find-clear")
        .h(28.0)
        .px(8.0)
        .center()
        .radius(6.0)
        .child(
            text("×")
                .font(TextStyle::new(14.0, 500.0))
                .color(rgba(pal.muted)),
        )
        .on_press(|a: &mut VixenApp| {
            a.browser.find_open = false;
            a.browser.find_query.clear();
            a.find_edit = TextEdit::new("");
        });

    row()
        .key("find-bar")
        .w_full()
        .h(38.0)
        .px(12.0)
        .gap(8.0)
        .center_y()
        .fill(rgba(pal.surface))
        .child(input)
        .child(apply)
        .child(
            text(format!("{count} match(es)"))
                .font(TextStyle::new(12.0, 400.0))
                .color(rgba(pal.muted)),
        )
        .child(spacer())
        .child(clear)
}

fn render_bookmarks_bar(app: &VixenApp, pal: Palette) -> El {
    let mut bar = row()
        .key("bookmarks-bar")
        .w_full()
        .h(30.0)
        .px(12.0)
        .gap(6.0)
        .center_y()
        .fill(rgba(pal.bg));

    for (idx, bm) in app.browser.bookmarks.iter().enumerate() {
        let url = bm.url.clone();
        bar = bar.child(
            el().key(format!("bm-{idx}"))
                .px(8.0)
                .py(3.0)
                .radius(5.0)
                .fill(rgba(pal.surface))
                .child(
                    text(bm.title.clone())
                        .font(TextStyle::new(11.5, 500.0))
                        .color(rgba(pal.muted)),
                )
                .on_press(move |a: &mut VixenApp| a.navigate(url.clone(), true)),
        );
    }

    let zoom_out = el()
        .key("zoom-out")
        .px(6.0)
        .child(
            text("A-")
                .font(TextStyle::new(11.5, 500.0))
                .color(rgba(pal.muted)),
        )
        .on_press(|a: &mut VixenApp| a.browser.adjust_zoom(-0.1));
    let zoom_reset = el()
        .key("zoom-reset")
        .px(4.0)
        .child(
            text(format!(
                "{}%",
                (app.browser.active().zoom * 100.0).round() as i32
            ))
            .font(TextStyle::new(11.5, 500.0))
            .color(rgba(pal.muted)),
        )
        .on_press(|a: &mut VixenApp| a.browser.reset_zoom());
    let zoom_in = el()
        .key("zoom-in")
        .px(6.0)
        .child(
            text("A+")
                .font(TextStyle::new(11.5, 500.0))
                .color(rgba(pal.muted)),
        )
        .on_press(|a: &mut VixenApp| a.browser.adjust_zoom(0.1));

    bar.child(spacer())
        .child(zoom_out)
        .child(zoom_reset)
        .child(zoom_in)
}

fn render_inspector(app: &VixenApp, pal: Palette) -> El {
    let m = &app.browser.active().metrics;
    let heading = TextStyle::new(11.5, 650.0);
    let mono = TextStyle::new(12.5, 400.0).mono();
    let mono_sm = TextStyle::new(11.0, 400.0).mono();

    let mut panel = col()
        .key("inspector")
        .w(310.0)
        .h_full()
        .padding(14.0)
        .gap(7.0)
        .fill(rgba(pal.surface))
        .border(1.0, rgba(pal.border))
        .scroll(ScrollSpec {
            stick_bottom: false,
        });

    panel = panel
        .child(
            text("PIPELINE & BLOOD CAPABILITIES")
                .font(heading)
                .color(rgba(pal.accent)),
        )
        .child(
            text(format!("DOM arena nodes: {}", m.dom_nodes))
                .font(mono)
                .color(rgba(pal.text)),
        )
        .child(
            text(format!("Display blocks:  {}", m.layout_blocks))
                .font(mono)
                .color(rgba(pal.text)),
        )
        .child(
            text(format!("Resolved links:  {}", m.links))
                .font(mono)
                .color(rgba(pal.text)),
        )
        .child(
            text(format!("Load time:       {} ms", m.load_ms))
                .font(mono)
                .color(rgba(pal.text)),
        )
        .child(hairline(rgba(pal.border)))
        .child(
            text("HANDLE JS VM (ZERO UNSAFE)")
                .font(heading)
                .color(rgba(pal.accent)),
        )
        .child(
            text(format!("Instructions:    {}", m.js_instructions))
                .font(mono)
                .color(rgba(pal.text)),
        )
        .child(
            text(format!("Live objects:    {}", m.js_live_objects))
                .font(mono)
                .color(rgba(pal.text)),
        )
        .child(
            text(format!("GC reclaimed:    {}", m.js_reclaimed_objects))
                .font(mono)
                .color(rgba(pal.text)),
        );

    if !m.js_logs.is_empty() {
        panel = panel.child(text("Console:").font(heading).color(rgba(pal.muted)));
        for (i, line) in m.js_logs.iter().enumerate() {
            panel = panel.child(
                text(format!("  [{i}] {line}"))
                    .font(mono_sm)
                    .color(rgba(pal.text))
                    .w_full(),
            );
        }
    }
    if !m.js_errors.is_empty() {
        for err in &m.js_errors {
            panel = panel.child(
                text(err.clone())
                    .font(mono_sm)
                    .color(rgba(pal.accent))
                    .w_full(),
            );
        }
    }

    panel = panel.child(hairline(rgba(pal.border))).child(
        text("CAPABILITY AUDIT LOG")
            .font(heading)
            .color(rgba(pal.accent)),
    );
    for ev in app.browser.policy.audit_log().iter().rev().take(10) {
        panel = panel.child(
            text(format!(
                "{:?} {} @ {}",
                ev.decision,
                ev.capability.as_str(),
                ev.origin
            ))
            .font(mono_sm)
            .color(rgba(pal.muted))
            .w_full(),
        );
    }

    panel
}

fn render_status_bar(app: &VixenApp, pal: Palette) -> El {
    let tab = app.browser.active();
    let status = if tab.loading {
        format!("Fetching {}…", tab.url)
    } else if let Some(err) = &tab.error {
        format!("Error: {err}")
    } else {
        format!(
            "{} · {} DOM nodes · {} blocks · {} links · zero unsafe",
            tab.url.origin(),
            tab.metrics.dom_nodes,
            tab.metrics.layout_blocks,
            tab.metrics.links,
        )
    };
    row()
        .key("status-bar")
        .w_full()
        .h(26.0)
        .px(12.0)
        .center_y()
        .fill(rgba(pal.surface))
        .child(
            text(status)
                .font(TextStyle::new(11.5, 400.0).mono())
                .color(rgba(pal.muted)),
        )
}

fn run_cli_dump(format: &str, target: &str) -> ExitCode {
    let mut browser = BrowserState::new(900.0, true);
    let net = HostNet;
    let fs = HostFs;
    let clock = HostClock;
    if let Err(e) = browser.navigate_blocking(target, &net, &fs, &clock) {
        eprintln!("vixen: {e}");
        return ExitCode::FAILURE;
    }
    let out = match format {
        "json" => browser.active().doc.dump_json(),
        _ => browser.active().doc.dump_text(),
    };
    print!("{out}");
    ExitCode::SUCCESS
}

fn run_cli_js(expr: &str) -> ExitCode {
    let mut vm = JsVm::new();
    match vm.eval(expr, None) {
        Ok(val) => {
            for line in &vm.console_logs {
                println!("{line}");
            }
            println!("{}", val.to_display_string(&vm.heap));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("vixen-js: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if let Some(first) = args.first().map(String::as_str) {
        match first {
            "-h" | "--help" => {
                println!("Vixen — minimal, zero-unsafe GPU reading browser (Rune -> Blood)\n");
                println!("USAGE:");
                println!("  vixen [url-or-file]                 Open native Rune desktop browser");
                println!("  vixen --dump [text|json] <target>   Headless layout dump");
                println!("  vixen --js <expression>             Run the handle-based JS VM");
                println!("  vixen --snap <out.png> [--scene S]  Headless Rune PNG screenshot");
                println!("\nSCENES for --snap: welcome, blood, script, inspect");
                return ExitCode::SUCCESS;
            }
            "--dump" => {
                let (fmt, target) = match args.get(1).map(String::as_str) {
                    Some("json") => (
                        "json",
                        args.get(2).map(String::as_str).unwrap_or("vixen://welcome"),
                    ),
                    Some("text") => (
                        "text",
                        args.get(2).map(String::as_str).unwrap_or("vixen://welcome"),
                    ),
                    Some(other) => ("text", other),
                    None => ("text", "vixen://welcome"),
                };
                return run_cli_dump(fmt, target);
            }
            "--js" => {
                let expr = args.get(1).map(String::as_str).unwrap_or("21 * 2");
                return run_cli_js(expr);
            }
            #[cfg(not(feature = "snap"))]
            "--snap" => {
                eprintln!(
                    "vixen: `--snap` requires the `snap` feature (run with `--features snap` or `mise run snap`)"
                );
                return ExitCode::FAILURE;
            }
            _ => {}
        }
    }

    let initial_url = args.first().filter(|a| !a.starts_with('-')).cloned();

    let mut spec = AppSpec::new("Vixen", (1180.0, 780.0), || unreachable!(), view);
    spec.scenes = &[
        ("welcome", |app: &mut VixenApp| {
            app.navigate("vixen://welcome".to_owned(), false);
        }),
        ("blood", |app: &mut VixenApp| {
            app.navigate("vixen://blood".to_owned(), false);
        }),
        ("script", |app: &mut VixenApp| {
            app.navigate("vixen://script-demo".to_owned(), false);
            app.browser.inspector_open = true;
        }),
        ("inspect", |app: &mut VixenApp| {
            app.browser.inspector_open = true;
        }),
    ];
    spec.setup = Some(|app: &mut VixenApp, waker| app.fetcher.set_waker(waker));
    spec.poll = Some(|app: &mut VixenApp, _, tx: &mut Tx| {
        let Some(outcome) = app.fetcher.take() else {
            return false;
        };
        match outcome.result {
            Ok(html) => {
                app.browser
                    .commit_page(outcome.url, html, outcome.push_history, outcome.load_ms)
            }
            Err(err) => app.browser.commit_error(outcome.url, &err),
        }
        app.sync_address_bar();
        tx.instant();
        true
    });

    App::new(spec)
        .init(move || VixenApp::new(initial_url.clone()))
        .run();

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn headless_rune_runtime_mounts_and_toggles_inspector() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(VixenApp::new(None), view, (1180.0, 780.0), env);
        rt.frame(0.0);
        assert!(!rt.state.browser.inspector_open);

        let (x, y) = rt.find("btn-inspect").expect("inspect button present");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.browser.inspector_open);
    }
}
