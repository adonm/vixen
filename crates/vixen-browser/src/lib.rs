//! Pure browser state machine for Vixen.
//!
//! Owns tabs (`TabId(u32)`), navigation history, bookmarks, find-in-page, zoom, reading theme,
//! capability audit log, built-in `vixen://` pages, and the complete staged page pipeline:
//!
//! `Bytes -> DomArena -> JsVm (handle heap) -> StyleTree -> DisplayDoc`
//!
//! Zero GUI dependencies, `#![forbid(unsafe_code)]`, 100% testable with [`vixen_cap::MemoryCaps`].

#![forbid(unsafe_code)]

use vixen_cap::{
    CapError, ClockCap, Decision, FsCap, HttpResponse, NetCap, PermissionPolicy, SiteCapability,
    Url,
};
use vixen_dom::parse_html;
use vixen_js::{JsReport, JsVm};
use vixen_layout::{DisplayDoc, build_display_doc};
use vixen_style::{Palette, resolve_styles};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabId(pub u32);

#[derive(Clone, Debug)]
pub struct PageMetrics {
    pub dom_nodes: usize,
    pub layout_blocks: usize,
    pub links: usize,
    pub js_instructions: usize,
    pub js_live_objects: usize,
    pub js_reclaimed_objects: usize,
    pub js_logs: Vec<String>,
    pub js_errors: Vec<String>,
    pub load_ms: u64,
}

#[derive(Clone, Debug)]
pub struct TabState {
    pub id: TabId,
    pub url: Url,
    pub title: String,
    pub raw_html: String,
    pub doc: DisplayDoc,
    pub metrics: PageMetrics,
    pub history: Vec<Url>,
    pub history_index: usize,
    pub loading: bool,
    pub error: Option<String>,
    pub zoom: f32,
}

impl TabState {
    pub fn can_back(&self) -> bool {
        self.history_index > 0
    }

    pub fn can_forward(&self) -> bool {
        self.history_index + 1 < self.history.len()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

/// Pure browser session state (flat Vec of tabs, explicit policy, zero globals).
#[derive(Clone, Debug)]
pub struct BrowserState {
    pub tabs: Vec<TabState>,
    pub active_tab: usize,
    pub next_tab_id: u32,
    pub dark_mode: bool,
    pub viewport_width: f32,
    pub bookmarks: Vec<Bookmark>,
    pub policy: PermissionPolicy,
    pub find_query: String,
    pub find_open: bool,
    pub inspector_open: bool,
}

impl Default for BrowserState {
    fn default() -> Self {
        Self::new(860.0, true)
    }
}

impl BrowserState {
    pub fn new(viewport_width: f32, dark_mode: bool) -> Self {
        let mut policy = PermissionPolicy::reading_default();
        let welcome_url = Url::parse("vixen://welcome").unwrap();
        let welcome_html = builtin_page(&welcome_url).unwrap();
        let (doc, metrics) = run_pipeline(
            &welcome_url,
            &welcome_html,
            viewport_width,
            dark_mode,
            &mut policy,
            0,
        );
        let tab = TabState {
            id: TabId(1),
            title: doc.title.clone(),
            url: welcome_url.clone(),
            raw_html: welcome_html,
            doc,
            metrics,
            history: vec![welcome_url],
            history_index: 0,
            loading: false,
            error: None,
            zoom: 1.0,
        };
        Self {
            tabs: vec![tab],
            active_tab: 0,
            next_tab_id: 2,
            dark_mode,
            viewport_width,
            bookmarks: default_bookmarks(),
            policy,
            find_query: String::new(),
            find_open: false,
            inspector_open: false,
        }
    }

    pub fn palette(&self) -> Palette {
        if self.dark_mode {
            Palette::DARK
        } else {
            Palette::LIGHT
        }
    }

    pub fn active(&self) -> &TabState {
        &self.tabs[self.active_tab]
    }

    pub fn active_mut(&mut self) -> &mut TabState {
        &mut self.tabs[self.active_tab]
    }

    pub fn new_tab(&mut self) -> TabId {
        let id = TabId(self.next_tab_id);
        self.next_tab_id += 1;
        let url = Url::parse("vixen://welcome").unwrap();
        let html = builtin_page(&url).unwrap();
        let (doc, metrics) = run_pipeline(
            &url,
            &html,
            self.viewport_width,
            self.dark_mode,
            &mut self.policy,
            0,
        );
        self.tabs.push(TabState {
            id,
            title: doc.title.clone(),
            url: url.clone(),
            raw_html: html,
            doc,
            metrics,
            history: vec![url],
            history_index: 0,
            loading: false,
            error: None,
            zoom: 1.0,
        });
        self.active_tab = self.tabs.len() - 1;
        id
    }

    pub fn close_tab(&mut self, index: usize) {
        if self.tabs.len() <= 1 || index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
    }

    pub fn select_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active_tab = index;
        }
    }

    pub fn toggle_theme(&mut self) {
        self.dark_mode = !self.dark_mode;
        self.relayout_active();
    }

    pub fn toggle_scripting(&mut self) {
        self.policy.default_scripting = !self.policy.default_scripting;
        self.relayout_active();
    }

    pub fn adjust_zoom(&mut self, delta: f32) {
        let tab = self.active_mut();
        tab.zoom = (tab.zoom + delta).clamp(0.75, 1.75);
    }

    pub fn reset_zoom(&mut self) {
        self.active_mut().zoom = 1.0;
    }

    pub fn relayout_active(&mut self) {
        let idx = self.active_tab;
        let url = self.tabs[idx].url.clone();
        let html = self.tabs[idx].raw_html.clone();
        let (doc, metrics) = run_pipeline(
            &url,
            &html,
            self.viewport_width,
            self.dark_mode,
            &mut self.policy,
            self.tabs[idx].metrics.load_ms,
        );
        let tab = &mut self.tabs[idx];
        tab.title = doc.title.clone();
        tab.doc = doc;
        tab.metrics = metrics;
    }

    /// Commit a freshly fetched HTML payload into the active tab.
    pub fn commit_page(&mut self, url: Url, html: String, push_history: bool, load_ms: u64) {
        let (doc, metrics) = run_pipeline(
            &url,
            &html,
            self.viewport_width,
            self.dark_mode,
            &mut self.policy,
            load_ms,
        );
        let tab = &mut self.tabs[self.active_tab];
        tab.title = doc.title.clone();
        tab.url = url.clone();
        tab.raw_html = html;
        tab.doc = doc;
        tab.metrics = metrics;
        tab.loading = false;
        tab.error = None;

        if push_history {
            if tab.history_index + 1 < tab.history.len() {
                tab.history.truncate(tab.history_index + 1);
            }
            if tab.history.last() != Some(&url) {
                tab.history.push(url);
                tab.history_index = tab.history.len() - 1;
            }
        }
    }

    pub fn commit_error(&mut self, url: Url, err: &str) {
        let html = error_page_html(&url, err);
        self.commit_page(url, html, true, 0);
        self.tabs[self.active_tab].error = Some(err.to_owned());
    }

    /// Synchronous end-to-end navigation using explicit capabilities (used in CLI & tests).
    pub fn navigate_blocking(
        &mut self,
        input: &str,
        net: &dyn NetCap,
        fs: &dyn FsCap,
        clock: &dyn ClockCap,
    ) -> Result<(), CapError> {
        let url = resolve_omnibox(input)?;
        let start = clock.now_ms();
        let resp = fetch_with_caps(&url, &mut self.policy, net, fs, clock)?;
        let elapsed = clock.now_ms().saturating_sub(start);
        self.commit_page(resp.final_url, resp.body, true, elapsed);
        Ok(())
    }

    pub fn go_back_url(&mut self) -> Option<Url> {
        let tab = self.active_mut();
        if tab.history_index == 0 {
            return None;
        }
        tab.history_index -= 1;
        Some(tab.history[tab.history_index].clone())
    }

    pub fn go_forward_url(&mut self) -> Option<Url> {
        let tab = self.active_mut();
        if tab.history_index + 1 >= tab.history.len() {
            return None;
        }
        tab.history_index += 1;
        Some(tab.history[tab.history_index].clone())
    }
}

/// Resolve omnibox input into a `Url`:
/// - `vixen://...`, `http(s)://...`, `file://...` pass through
/// - existing local paths become `file://...`
/// - bare domains (`example.com`, `en.wikipedia.org/wiki/Rust`) gain `https://`
/// - other text queries DuckDuckGo HTML (reading-friendly)
pub fn resolve_omnibox(raw: &str) -> Result<Url, CapError> {
    let s = raw.trim();
    if s.is_empty() {
        return Url::parse("vixen://welcome").map_err(|e| CapError::InvalidUrl(e.to_string()));
    }
    if s.starts_with("vixen://")
        || s.starts_with("http://")
        || s.starts_with("https://")
        || s.starts_with("file://")
    {
        return Url::parse(s).map_err(|e| CapError::InvalidUrl(e.to_string()));
    }
    if s.starts_with('/') || s.starts_with("./") || s.starts_with("../") || s.ends_with(".html") {
        let path = std::path::Path::new(s);
        let abs = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(path)
        };
        return Url::parse(&format!("file://{}", abs.display()))
            .map_err(|e| CapError::InvalidUrl(e.to_string()));
    }
    if !s.contains(' ') && s.contains('.') {
        return Url::parse(&format!("https://{s}"))
            .map_err(|e| CapError::InvalidUrl(e.to_string()));
    }
    let encoded = s.replace(' ', "+");
    Url::parse(&format!("https://html.duckduckgo.com/html/?q={encoded}"))
        .map_err(|e| CapError::InvalidUrl(e.to_string()))
}

/// Fetch a URL through explicit `NetCap` / `FsCap` + `PermissionPolicy`.
pub fn fetch_with_caps(
    url: &Url,
    policy: &mut PermissionPolicy,
    net: &dyn NetCap,
    fs: &dyn FsCap,
    clock: &dyn ClockCap,
) -> Result<HttpResponse, CapError> {
    let now = clock.now_ms();
    match url.scheme.as_str() {
        "vixen" => {
            let body = builtin_page(url)
                .ok_or_else(|| CapError::InvalidUrl(format!("unknown internal page: {url}")))?;
            Ok(HttpResponse {
                final_url: url.clone(),
                status: 200,
                content_type: "text/html; charset=utf-8".to_owned(),
                body,
            })
        }
        "file" => {
            if policy.check(&url.origin(), SiteCapability::LocalFile, now) == Decision::Deny {
                return Err(CapError::Denied {
                    capability: "Fs",
                    origin: url.origin(),
                });
            }
            let path = url.to_file_path().unwrap_or(&url.path);
            let body = fs.read_to_string(path)?;
            Ok(HttpResponse {
                final_url: url.clone(),
                status: 200,
                content_type: "text/html; charset=utf-8".to_owned(),
                body,
            })
        }
        "http" | "https" => {
            if policy.check(&url.origin(), SiteCapability::Network, now) == Decision::Deny {
                return Err(CapError::Denied {
                    capability: "Net",
                    origin: url.origin(),
                });
            }
            net.get(url)
        }
        other => Err(CapError::UnsupportedScheme(other.to_owned())),
    }
}

/// Execute the full pure page pipeline: `HTML -> DomArena -> JsVm -> StyleTree -> DisplayDoc`.
pub fn run_pipeline(
    url: &Url,
    html: &str,
    viewport_width: f32,
    dark_mode: bool,
    policy: &mut PermissionPolicy,
    load_ms: u64,
) -> (DisplayDoc, PageMetrics) {
    let mut dom = parse_html(html);

    let js_report = if !dom.inline_scripts().is_empty()
        && policy.check(&url.origin(), SiteCapability::Scripting, load_ms) == Decision::Allow
    {
        let mut vm = JsVm::new();
        vm.run_document_scripts(&mut dom)
    } else {
        JsReport::default()
    };

    let palette = if dark_mode {
        Palette::DARK
    } else {
        Palette::LIGHT
    };
    let styles = resolve_styles(&dom, &[], palette);
    let doc = build_display_doc(&dom, &styles, url, viewport_width);

    let metrics = PageMetrics {
        dom_nodes: doc.dom_nodes,
        layout_blocks: doc.blocks.len(),
        links: doc.links.len(),
        js_instructions: js_report.instructions,
        js_live_objects: js_report.gc_stats.live_objects,
        js_reclaimed_objects: js_report.gc_stats.reclaimed_objects,
        js_logs: js_report.console_logs,
        js_errors: js_report.errors,
        load_ms,
    };

    (doc, metrics)
}

pub fn default_bookmarks() -> Vec<Bookmark> {
    vec![
        Bookmark {
            title: "Welcome".into(),
            url: "vixen://welcome".into(),
        },
        Bookmark {
            title: "Blood Port".into(),
            url: "vixen://blood".into(),
        },
        Bookmark {
            title: "JS Demo".into(),
            url: "vixen://script-demo".into(),
        },
        Bookmark {
            title: "Rust (Wikipedia)".into(),
            url: "https://en.wikipedia.org/wiki/Rust_(programming_language)".into(),
        },
        Bookmark {
            title: "Blood Lang".into(),
            url: "https://blood-lang.org".into(),
        },
    ]
}

/// Built-in `vixen://` pages rendered through Vixen's own HTML + CSS + JS pipeline.
pub fn builtin_page(url: &Url) -> Option<String> {
    if url.scheme != "vixen" {
        return None;
    }
    let html = match url.host.as_str() {
        "welcome" | "" => WELCOME_HTML,
        "blood" => BLOOD_PORT_HTML,
        "script-demo" => SCRIPT_DEMO_HTML,
        "about" => ABOUT_HTML,
        _ => return None,
    };
    Some(html.to_owned())
}

fn error_page_html(url: &Url, err: &str) -> String {
    format!(
        r#"<!doctype html>
<html>
<head><title>Load Error — Vixen</title></head>
<body>
  <h1>Unable to load page</h1>
  <p><strong>URL:</strong> <code>{url}</code></p>
  <blockquote>{err}</blockquote>
  <p>Try returning to <a href="vixen://welcome">vixen://welcome</a> or inspecting capabilities in the sidebar.</p>
</body>
</html>"#
    )
}

const WELCOME_HTML: &str = r#"<!doctype html>
<html>
<head>
  <title>Vixen — Blood-Ready Browser Prototype</title>
  <style>
    .lead { font-size: 18px; }
    .cards { display: flex; flex-direction: row; gap: 12px; margin-bottom: 16px; }
    .card { padding: 12px; border: 1px solid #39445a; border-radius: 8px; }
  </style>
</head>
<body>
  <h1 id="top">Vixen</h1>
  <p class="lead">A minimal, zero-<code>unsafe</code>, GPU-rendered reading browser built on <strong>Rune</strong>—architected from day one to port cleanly into <strong>Blood</strong>.</p>

  <div class="cards">
    <div class="card">
      <h3>Flat Arena DOM</h3>
      <p>Every node is a <code>NodeId(u32)</code> inside a flat vector. Zero <code>Rc</code> cycles, ready for Blood value semantics and <code>needs Arena</code>.</p>
    </div>
    <div class="card">
      <h3>Handle-Based JS VM</h3>
      <p>Nova-inspired 32-bit object handles with a zero-<code>unsafe</code> mark-and-sweep GC. See <a href="vixen://script-demo">vixen://script-demo</a>.</p>
    </div>
    <div class="card">
      <h3>Typed Capabilities</h3>
      <p>Network, filesystem, storage, clock, and scripting flow through explicit traits—mapping 1:1 to Blood <code>needs</code>/<code>fails</code>.</p>
    </div>
  </div>

  <h2>Explore Built-in Pages</h2>
  <ul>
    <li><a href="vixen://blood">Blood Port Blueprint</a> — exact crate-by-crate translation map from Rust to Blood.</li>
    <li><a href="vixen://script-demo">Live Zero-Unsafe JS Demo</a> — executes inline JS on the handle heap and mutates the arena DOM.</li>
    <li><a href="vixen://about">About &amp; Pipeline Spec</a> — invariants, layout stages, and CLI tooling.</li>
    <li><a href="https://en.wikipedia.org/wiki/Rust_(programming_language)">Wikipedia: Rust</a> — test live HTTPS reading-web rendering.</li>
  </ul>

  <blockquote>
    Pipeline: <code>Bytes → DomArena → JsVm (u32 handles) → StyleTree → DisplayDoc → Rune GPU</code>
  </blockquote>

  <h2>CLI &amp; Headless Modes</h2>
  <pre>vixen [url-or-file]                 # Open native Rune GPU browser
vixen --dump text corpus/article.html  # Deterministic layout text dump
vixen --dump json corpus/article.html  # Machine-readable layout JSON
vixen --js "let x = 21; x * 2"         # Run the handle-based JS VM
vixen --snap vixen.png                 # Headless Rune PNG render</pre>
</body>
</html>"#;

const BLOOD_PORT_HTML: &str = r#"<!doctype html>
<html>
<head><title>Blood Port Target — Vixen</title></head>
<body>
  <h1>Porting Vixen to Blood</h1>
  <p>Every engine crate in Vixen enforces <code>#![forbid(unsafe_code)]</code>, avoids cyclic pointers, and passes effects explicitly so porting to <strong>Blood</strong> is mechanical.</p>

  <h2>1:1 Mapping</h2>
  <table>
    <tr><th>Vixen Rust Crate</th><th>Blood Target</th><th>Key Invariant</th></tr>
    <tr><td><code>vixen-cap</code></td><td><code>needs Net, Fs, Clock, Storage</code></td><td>Permissions become effect handlers</td></tr>
    <tr><td><code>vixen-dom</code></td><td><code>DomArena</code> + <code>needs Arena</code></td><td>Flat <code>Vec&lt;Node&gt;</code>, <code>NodeId(u32)</code></td></tr>
    <tr><td><code>vixen-style</code></td><td>Pure cascade functions</td><td>Parallel <code>StyleTree</code> indexed by <code>NodeId</code></td></tr>
    <tr><td><code>vixen-layout</code></td><td>Pure staged layout</td><td>Value-in / value-out <code>DisplayDoc</code></td></tr>
    <tr><td><code>vixen-js</code></td><td>Handle-based JS VM</td><td>Zero raw pointers; index mark-sweep GC</td></tr>
  </table>

  <h2>Port Order</h2>
  <ol>
    <li><strong>Phase 1:</strong> Port <code>vixen-cap</code>, <code>vixen-dom</code>, <code>vixen-style</code>, and <code>vixen-layout</code> to pure Blood (definition-addressed WPT caching).</li>
    <li><strong>Phase 2:</strong> Port <code>vixen-js</code> handle heap + bytecode VM into Blood with capability-gated DOM bindings.</li>
    <li><strong>Phase 3:</strong> Replace the thin Rune shell with a Blood GPU command emitter targeting Metal / Vulkan / DX12.</li>
  </ol>

  <p><a href="vixen://welcome">← Back to Welcome</a></p>
</body>
</html>"#;

const SCRIPT_DEMO_HTML: &str = r#"<!doctype html>
<html>
<head><title>JS Demo (Pending) — Vixen</title></head>
<body>
  <h1>Nova-Style Zero-Unsafe JS VM</h1>
  <p>The inline script below ran inside <code>vixen-js</code> using 32-bit handle tables and a zero-<code>unsafe</code> mark-and-sweep GC:</p>
  <blockquote id="js-output">Script disabled or did not execute.</blockquote>
  <p>Open the <strong>Inspect</strong> panel in the toolbar to view instruction counts, live/reclaimed GC object handles, and <code>console.log</code> output.</p>
  <pre>function fib(n) {
  if (n &lt;= 1) return n;
  return fib(n - 1) + fib(n - 2);
}
let temp = { discarded: true };
temp = null; // reclaimed by safe index GC
let el = document.getElementById("js-output");
el.textContent = "Computed fib(12) = " + fib(12) + " with zero unsafe!";</pre>
  <p><a href="vixen://welcome">← Back to Welcome</a> · <a href="vixen://blood">Blood Port Target →</a></p>
  <script>
    function fib(n) {
      if (n <= 1) return n;
      return fib(n - 1) + fib(n - 2);
    }
    let temp = { discarded: true };
    temp = null;
    let out = document.getElementById("js-output");
    let ans = fib(12);
    out.textContent = "Live DOM mutation succeeded: fib(12) = " + ans + " (zero unsafe, handle-indexed GC).";
    document.title = "JS Demo (fib(12)=" + ans + ") — Vixen";
    console.log("vixen-js executed fib(12) =", ans);
  </script>
</body>
</html>"#;

const ABOUT_HTML: &str = r#"<!doctype html>
<html>
<head><title>About Vixen</title></head>
<body>
  <h1>About Vixen</h1>
  <p>Vixen is an independent, reading-first browser prototype built on Anomaly's <strong>Rune</strong> GPU UI framework, structured as a direct stepping stone to a full <strong>Blood</strong> implementation.</p>
  <h2>Architectural Invariants</h2>
  <ul>
    <li><strong>Zero <code>unsafe</code></strong> across the entire workspace.</li>
    <li><strong>Zero pointer cycles:</strong> flat arenas + <code>u32</code> handles for DOM, layout, and JS objects.</li>
    <li><strong>Explicit capabilities:</strong> no hidden global network or filesystem calls inside engine crates.</li>
    <li><strong>Smallest binary footprint:</strong> size-tuned release profile, no Chromium/Qt/Skia bloat.</li>
  </ul>
  <p><a href="vixen://welcome">← Back to Welcome</a></p>
</body>
</html>"#;

#[cfg(test)]
mod tests {
    use super::*;
    use vixen_cap::MemoryCaps;

    #[test]
    fn navigates_memory_caps_and_runs_inline_script() {
        let mut caps = MemoryCaps::default();
        caps.insert_html(
            "https://example.org/hello",
            r#"<html><head><title>Hi</title></head><body>
                <p id="msg">Old</p>
                <script>document.getElementById("msg").textContent = "New";</script>
            </body></html>"#,
        );
        let mut state = BrowserState::default();
        state
            .navigate_blocking("https://example.org/hello", &caps, &caps, &caps)
            .unwrap();
        assert_eq!(state.active().title, "Hi");
        assert!(state.active().doc.dump_text().contains("New"));
        assert!(state.active().metrics.js_instructions > 0);
    }

    #[test]
    fn builtin_script_demo_mutates_dom() {
        let caps = MemoryCaps::default();
        let mut state = BrowserState::default();
        state
            .navigate_blocking("vixen://script-demo", &caps, &caps, &caps)
            .unwrap();
        assert!(state.active().title.contains("fib(12)=144"));
        assert_eq!(state.active().metrics.js_reclaimed_objects, 1);
    }
}
