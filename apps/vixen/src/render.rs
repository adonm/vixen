//! Translates a pure [`vixen_layout::DisplayDoc`] into a retained Rune GPU element tree.
//!
//! Uses Rune's native `rich()` spans + `Link`/`on_link` for flowing inline formatting
//! (bold, italic, inline `<code>` pills, underlined clickable links, and find-in-page highlights)
//! with zero HTML/CSS/JS logic in the host layer.

#![forbid(unsafe_code)]

use rune::tok::TextStyle;
use rune::{Color, El, Link, PointerButton, Span, Tx, col, el, hairline, rich, row, text};
use vixen_layout::{BlockId, BlockKind, DisplayDoc, TextRun};
use vixen_style::{FontWeight, Palette, Rgba};

pub fn rgba(c: Rgba) -> Color {
    Color::srgba_u8(c.r, c.g, c.b, c.a)
}

pub fn font_style(size: f32, bold: bool, mono: bool, italic: bool, line_height: f32) -> TextStyle {
    let mut ts = TextStyle::new(size, if bold { 650.0 } else { 400.0 });
    if mono {
        ts = ts.mono();
    }
    if italic {
        ts = ts.italic();
    }
    if line_height > 0.0 {
        ts = ts.lh(size * line_height);
    }
    ts
}

/// Callback invoked when the user activates an inline link (`new_tab == true` on middle-click).
pub type NavigateCallback<S> = fn(&mut S, String, bool);

/// Render a complete [`DisplayDoc`] into a Rune column element.
pub fn render_document<S: 'static>(
    doc: &DisplayDoc,
    palette: Palette,
    zoom: f32,
    find_query: &str,
    on_navigate: NavigateCallback<S>,
) -> El {
    let mut page = col().w_full().max_w(860.0).gap(4.0);
    for &bid in &doc.root_blocks {
        page = page.child(render_block(
            doc,
            bid,
            palette,
            zoom,
            find_query,
            on_navigate,
        ));
    }
    page
}

fn render_block<S: 'static>(
    doc: &DisplayDoc,
    bid: BlockId,
    palette: Palette,
    zoom: f32,
    find_query: &str,
    on_navigate: NavigateCallback<S>,
) -> El {
    let b = doc.block(bid);
    let st = b.style;
    let key = format!("blk-{}", bid.0);

    match &b.kind {
        BlockKind::Rule => el()
            .key(key)
            .w_full()
            .py(10.0)
            .child(hairline(rgba(st.border_color.unwrap_or(palette.border)))),

        BlockKind::CodeBlock { text: code } => {
            let ts = font_style(
                (st.font_size * zoom).clamp(10.0, 28.0),
                false,
                true,
                false,
                st.line_height,
            );
            let spans = find_highlight_spans(code, find_query, palette);
            let code_el = if spans.is_empty() {
                text(code.clone()).font(ts).color(rgba(st.color)).w_full()
            } else {
                rich(code.clone(), spans)
                    .font(ts)
                    .color(rgba(st.color))
                    .w_full()
            };
            let box_el = col()
                .key(key)
                .w_full()
                .padding(st.padding.top.max(12.0))
                .radius(st.border_radius.max(8.0))
                .fill(rgba(st.background.unwrap_or(palette.code_bg)))
                .border(1.0, rgba(st.border_color.unwrap_or(palette.border)))
                .child(code_el);
            wrap_margin(box_el, st.margin.top, st.margin.bottom)
        }

        BlockKind::Paragraph {
            text: body,
            runs,
            links,
            list_marker,
        } => {
            let scaled = (st.font_size * zoom).clamp(11.0, 48.0);
            let ts = font_style(
                scaled,
                st.font_weight == FontWeight::Bold,
                st.monospace,
                st.italic,
                st.line_height,
            );

            let mut spans = build_spans(runs, scaled);
            spans.extend(find_highlight_spans(body, find_query, palette));

            let mut para = if spans.is_empty() {
                text(body.clone()).font(ts).color(rgba(st.color))
            } else {
                rich(body.clone(), spans).font(ts).color(rgba(st.color))
            };

            if !links.is_empty() {
                for l in links {
                    para = para.link(Link::new(l.start..l.end, &l.href).href(&l.href));
                }
                para = para.on_link(move |s: &mut S, href: &str, tx: &mut Tx| {
                    let new_tab = tx.button() == PointerButton::Middle;
                    on_navigate(s, href.to_owned(), new_tab);
                });
            }

            let mut inner = if let Some(marker) = list_marker {
                row()
                    .w_full()
                    .gap(8.0)
                    .child(text(marker.clone()).font(ts).color(rgba(palette.accent)))
                    .child(para.grow(1.0).shrink())
            } else {
                para.w_full()
            };

            if let Some(bg) = st.background {
                inner = col()
                    .w_full()
                    .pt(st.padding.top.max(6.0))
                    .pr(st.padding.right.max(8.0))
                    .pb(st.padding.bottom.max(6.0))
                    .pl(st.padding.left.max(8.0))
                    .radius(st.border_radius.max(4.0))
                    .fill(rgba(bg))
                    .child(inner);
            }

            wrap_margin(inner.key(key), st.margin.top, st.margin.bottom)
        }

        BlockKind::FlexRow { children } => {
            let mut r = row().key(key).w_full().gap(st.gap.max(10.0));
            if let Some(bg) = st.background {
                r = r.fill(rgba(bg));
            }
            if st.border_width > 0.0
                && let Some(bc) = st.border_color
            {
                r = r.border(st.border_width, rgba(bc));
            }
            if st.padding.top > 0.0 || st.padding.left > 0.0 {
                r = r
                    .pt(st.padding.top)
                    .pr(st.padding.right)
                    .pb(st.padding.bottom)
                    .pl(st.padding.left);
            }
            for &child_id in children {
                let cell = col().grow(1.0).shrink().child(render_block(
                    doc,
                    child_id,
                    palette,
                    zoom,
                    find_query,
                    on_navigate,
                ));
                r = r.child(cell);
            }
            wrap_margin(r, st.margin.top, st.margin.bottom)
        }

        BlockKind::Container { children } => {
            let mut c = col().key(key).w_full().gap(4.0);
            if let Some(bg) = st.background {
                c = c.fill(rgba(bg));
            }
            if st.border_radius > 0.0 {
                c = c.radius(st.border_radius);
            }
            if st.border_width > 0.0
                && let Some(bc) = st.border_color
            {
                c = c.border(st.border_width, rgba(bc));
            } else if st.border_left_width > 0.0
                && let Some(bc) = st.border_color
            {
                c = c.border(1.0, rgba(bc));
            }
            if st.padding.top > 0.0
                || st.padding.right > 0.0
                || st.padding.bottom > 0.0
                || st.padding.left > 0.0
            {
                c = c
                    .pt(st.padding.top)
                    .pr(st.padding.right)
                    .pb(st.padding.bottom)
                    .pl(st.padding.left);
            }
            for &child_id in children {
                c = c.child(render_block(
                    doc,
                    child_id,
                    palette,
                    zoom,
                    find_query,
                    on_navigate,
                ));
            }
            wrap_margin(c, st.margin.top, st.margin.bottom)
        }
    }
}

fn build_spans(runs: &[TextRun], base_size: f32) -> Vec<Span> {
    let mut out = Vec::with_capacity(runs.len());
    for r in runs {
        if r.start >= r.end {
            continue;
        }
        let mut sp = Span::new(r.start, r.end).color(rgba(r.color));
        if r.bold {
            sp = sp.bold();
        }
        if r.italic {
            sp = sp.italic();
        }
        if r.monospace {
            sp = sp.mono().size((base_size * 0.9).max(11.5));
        }
        if let Some(bg) = r.background {
            sp.bg = Some(rgba(bg));
            sp.bg_pad = 3.0;
        }
        if r.underline {
            sp.underline = Some(rgba(r.color));
        }
        out.push(sp);
    }
    out
}

fn find_highlight_spans(text: &str, query: &str, palette: Palette) -> Vec<Span> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let lower = text.to_ascii_lowercase();
    if lower.len() != text.len() {
        return Vec::new();
    }
    let mut spans = Vec::new();
    let mut offset = 0usize;
    while let Some(pos) = lower[offset..].find(&q) {
        let start = offset + pos;
        let end = start + q.len();
        let mut sp = Span::new(start, end).color(rgba(palette.bg)).bold();
        sp.bg = Some(rgba(palette.accent));
        sp.bg_pad = 2.0;
        spans.push(sp);
        offset = end;
    }
    spans
}

fn wrap_margin(inner: El, top: f32, bottom: f32) -> El {
    if top <= 0.0 && bottom <= 0.0 {
        inner
    } else {
        col().w_full().pt(top).pb(bottom).child(inner)
    }
}
