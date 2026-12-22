//! Pure staged layout and `DisplayList` construction (`DomArena` + `StyleTree` -> `DisplayDoc`).
//!
//! Zero external dependencies, `#![forbid(unsafe_code)]`, flat `Vec<BlockNode>` indexed by
//! `BlockId(u32)` — maps cleanly to Blood's value semantics and `needs Arena`.

#![forbid(unsafe_code)]

use std::fmt;

use vixen_cap::Url;
use vixen_dom::{DomArena, NodeId, NodeKind, collapse_ws};
use vixen_style::{ComputedStyle, Display, FlexDirection, FontWeight, Rgba, StyleTree};

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(pub u32);

impl BlockId {
    #[inline]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

impl fmt::Debug for BlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BlockId({})", self.0)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    pub start: usize,
    pub end: usize,
    pub color: Rgba,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub monospace: bool,
    pub background: Option<Rgba>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineLink {
    pub start: usize,
    pub end: usize,
    pub href: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkSummary {
    pub index: usize,
    pub text: String,
    pub href: String,
    pub block: BlockId,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BlockKind {
    Paragraph {
        text: String,
        runs: Vec<TextRun>,
        links: Vec<InlineLink>,
        list_marker: Option<String>,
    },
    CodeBlock {
        text: String,
    },
    Rule,
    Container {
        children: Vec<BlockId>,
    },
    FlexRow {
        children: Vec<BlockId>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlockNode {
    pub id: BlockId,
    pub dom_id: NodeId,
    pub tag: String,
    pub element_id: Option<String>,
    pub style: ComputedStyle,
    pub rect: LayoutRect,
    pub kind: BlockKind,
}

/// Complete, pure, flat-arena layout output for a document at a given viewport width.
#[derive(Clone, Debug)]
pub struct DisplayDoc {
    pub url: Url,
    pub title: String,
    pub viewport_width: f32,
    pub content_height: f32,
    pub root_blocks: Vec<BlockId>,
    pub blocks: Vec<BlockNode>,
    pub links: Vec<LinkSummary>,
    pub anchors: Vec<(String, BlockId)>,
    pub dom_nodes: usize,
}

impl DisplayDoc {
    #[inline]
    pub fn block(&self, id: BlockId) -> &BlockNode {
        &self.blocks[id.index()]
    }

    /// Find the `y` scroll offset of a `#fragment` anchor if present.
    pub fn anchor_y(&self, fragment: &str) -> Option<f32> {
        self.anchors
            .iter()
            .find(|(name, _)| name == fragment)
            .map(|(_, bid)| self.block(*bid).rect.y)
    }

    /// Count case-insensitive occurrences of `needle` across visible text blocks.
    pub fn find_matches(&self, needle: &str) -> Vec<(BlockId, usize)> {
        let q = needle.trim().to_ascii_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for b in &self.blocks {
            let text = match &b.kind {
                BlockKind::Paragraph { text, .. } | BlockKind::CodeBlock { text } => text.as_str(),
                _ => continue,
            };
            let lower = text.to_ascii_lowercase();
            let mut offset = 0usize;
            while let Some(pos) = lower[offset..].find(&q) {
                out.push((b.id, offset + pos));
                offset += pos + q.len();
            }
        }
        out
    }

    /// Deterministic plain-text layout dump (`--dump text`).
    pub fn dump_text(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("# {}\n", self.title));
        out.push_str(&format!("URL: {}\n\n", self.url));
        for &bid in &self.root_blocks {
            self.dump_block_text(bid, 0, &mut out);
        }
        if !self.links.is_empty() {
            out.push_str("\nLinks:\n");
            for link in &self.links {
                out.push_str(&format!(
                    "  [{}] {} -> {}\n",
                    link.index, link.text, link.href
                ));
            }
        }
        out
    }

    fn dump_block_text(&self, bid: BlockId, depth: usize, out: &mut String) {
        let b = self.block(bid);
        let indent = "  ".repeat(depth);
        match &b.kind {
            BlockKind::Paragraph {
                text, list_marker, ..
            } => {
                if let Some(m) = list_marker {
                    out.push_str(&format!("{indent}{m} {text}\n"));
                } else if b.tag.starts_with('h') && b.tag.len() == 2 {
                    out.push_str(&format!("{indent}## {text}\n"));
                } else {
                    out.push_str(&format!("{indent}{text}\n"));
                }
            }
            BlockKind::CodeBlock { text } => {
                out.push_str(&format!("{indent}```\n"));
                for line in text.lines() {
                    out.push_str(&format!("{indent}{line}\n"));
                }
                out.push_str(&format!("{indent}```\n"));
            }
            BlockKind::Rule => out.push_str(&format!("{indent}---\n")),
            BlockKind::FlexRow { children } => {
                let cells: Vec<String> = children
                    .iter()
                    .map(|&c| self.collect_block_plain_text(c))
                    .collect();
                out.push_str(&format!("{indent}| {} |\n", cells.join(" | ")));
            }
            BlockKind::Container { children } => {
                for &c in children {
                    self.dump_block_text(c, depth + usize::from(b.tag == "blockquote"), out);
                }
            }
        }
    }

    fn collect_block_plain_text(&self, bid: BlockId) -> String {
        match &self.block(bid).kind {
            BlockKind::Paragraph { text, .. } | BlockKind::CodeBlock { text } => text.clone(),
            BlockKind::Rule => "---".to_owned(),
            BlockKind::Container { children } | BlockKind::FlexRow { children } => children
                .iter()
                .map(|&c| self.collect_block_plain_text(c))
                .collect::<Vec<_>>()
                .join(" "),
        }
    }

    /// Deterministic machine-readable JSON dump (`--dump json`, zero external serde dependency).
    pub fn dump_json(&self) -> String {
        let mut s = String::new();
        s.push_str("{\n");
        s.push_str(&format!(
            "  \"url\": {},\n",
            json_str(&self.url.to_string())
        ));
        s.push_str(&format!("  \"title\": {},\n", json_str(&self.title)));
        s.push_str(&format!(
            "  \"viewport_width\": {:.1},\n",
            self.viewport_width
        ));
        s.push_str(&format!(
            "  \"content_height\": {:.1},\n",
            self.content_height
        ));
        s.push_str(&format!("  \"dom_nodes\": {},\n", self.dom_nodes));
        s.push_str(&format!("  \"blocks\": {},\n", self.blocks.len()));
        s.push_str("  \"lines\": [\n");
        let text_blocks: Vec<&BlockNode> = self
            .blocks
            .iter()
            .filter(|b| {
                matches!(
                    b.kind,
                    BlockKind::Paragraph { .. } | BlockKind::CodeBlock { .. }
                )
            })
            .collect();
        for (i, b) in text_blocks.iter().enumerate() {
            let txt = match &b.kind {
                BlockKind::Paragraph { text, .. } | BlockKind::CodeBlock { text } => text.as_str(),
                _ => "",
            };
            let comma = if i + 1 < text_blocks.len() { "," } else { "" };
            s.push_str(&format!(
                "    {{\"tag\": {}, \"y\": {:.1}, \"height\": {:.1}, \"text\": {}}}{comma}\n",
                json_str(&b.tag),
                b.rect.y,
                b.rect.height,
                json_str(txt),
            ));
        }
        s.push_str("  ],\n");
        s.push_str("  \"links\": [\n");
        for (i, link) in self.links.iter().enumerate() {
            let comma = if i + 1 < self.links.len() { "," } else { "" };
            s.push_str(&format!(
                "    {{\"index\": {}, \"text\": {}, \"href\": {}}}{comma}\n",
                link.index,
                json_str(&link.text),
                json_str(&link.href),
            ));
        }
        s.push_str("  ]\n");
        s.push_str("}\n");
        s
    }
}

/// Pure function: build a flat [`DisplayDoc`] from `(DomArena, StyleTree, Url, viewport_width)`.
pub fn build_display_doc(
    dom: &DomArena,
    styles: &StyleTree,
    url: &Url,
    viewport_width: f32,
) -> DisplayDoc {
    let base_url = dom
        .base_href()
        .and_then(|href| url.resolve(&href).ok())
        .unwrap_or_else(|| url.clone());
    let title = dom
        .title()
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| url.to_string());

    let mut builder = LayoutBuilder {
        dom,
        styles,
        base_url,
        blocks: Vec::new(),
        links: Vec::new(),
        anchors: Vec::new(),
    };

    let body = dom.body_or_root();
    let root_blocks = builder.build_children(body, None);

    let mut doc = DisplayDoc {
        url: url.clone(),
        title,
        viewport_width,
        content_height: 0.0,
        root_blocks,
        blocks: builder.blocks,
        links: builder.links,
        anchors: builder.anchors,
        dom_nodes: dom.len(),
    };

    let mut y = 0.0f32;
    let roots = doc.root_blocks.clone();
    for bid in roots {
        y = solve_block_geometry(&mut doc.blocks, bid, 0.0, y, viewport_width);
    }
    doc.content_height = y;
    doc
}

struct LayoutBuilder<'a> {
    dom: &'a DomArena,
    styles: &'a StyleTree,
    base_url: Url,
    blocks: Vec<BlockNode>,
    links: Vec<LinkSummary>,
    anchors: Vec<(String, BlockId)>,
}

impl<'a> LayoutBuilder<'a> {
    fn alloc(&mut self, node: BlockNode) -> BlockId {
        let id = BlockId(self.blocks.len() as u32);
        let mut node = node;
        node.id = id;
        if let Some(el_id) = &node.element_id {
            self.anchors.push((el_id.clone(), id));
        }
        self.blocks.push(node);
        id
    }

    fn build_children(&mut self, parent: NodeId, list_kind: Option<ListKind>) -> Vec<BlockId> {
        let mut out = Vec::new();
        let mut pending_inline: Vec<NodeId> = Vec::new();
        let mut ordered_counter = 1usize;

        let children: Vec<NodeId> = self.dom.children(parent).collect();
        for child in children {
            let st = self.styles.get(child);
            if st.display == Display::None {
                continue;
            }
            let is_block = match &self.dom.node(child).kind {
                NodeKind::Element(_) => matches!(st.display, Display::Block | Display::Flex),
                NodeKind::Text(_) | NodeKind::Document => false,
            };

            if is_block {
                if !pending_inline.is_empty() {
                    if let Some(bid) = self.flush_inline(parent, &pending_inline, None) {
                        out.push(bid);
                    }
                    pending_inline.clear();
                }
                let marker = match (
                    list_kind,
                    self.dom.node(child).as_element().map(|e| e.tag.as_str()),
                ) {
                    (Some(ListKind::Unordered), Some("li")) => Some("•".to_owned()),
                    (Some(ListKind::Ordered), Some("li")) => {
                        let m = format!("{ordered_counter}.");
                        ordered_counter += 1;
                        Some(m)
                    }
                    _ => None,
                };
                out.extend(self.build_block(child, marker));
            } else {
                pending_inline.push(child);
            }
        }

        if !pending_inline.is_empty()
            && let Some(bid) = self.flush_inline(parent, &pending_inline, None)
        {
            out.push(bid);
        }

        out
    }

    fn build_block(&mut self, id: NodeId, list_marker: Option<String>) -> Vec<BlockId> {
        let st = self.styles.get(id);
        if st.display == Display::None {
            return Vec::new();
        }
        let Some(el) = self.dom.node(id).as_element() else {
            return Vec::new();
        };
        let tag = el.tag.clone();
        let element_id = el.id().map(str::to_owned);

        if tag == "hr" {
            let bid = self.alloc(BlockNode {
                id: BlockId(0),
                dom_id: id,
                tag,
                element_id,
                style: st,
                rect: LayoutRect::default(),
                kind: BlockKind::Rule,
            });
            return vec![bid];
        }

        if tag == "pre" || st.preserve_ws {
            let raw = self.dom.text_content(id);
            let trimmed = raw.trim_matches('\n').to_owned();
            if trimmed.is_empty() {
                return Vec::new();
            }
            let bid = self.alloc(BlockNode {
                id: BlockId(0),
                dom_id: id,
                tag,
                element_id,
                style: st,
                rect: LayoutRect::default(),
                kind: BlockKind::CodeBlock { text: trimmed },
            });
            return vec![bid];
        }

        // Row-oriented flex container (`display: flex; flex-direction: row` or `<tr>`).
        if st.display == Display::Flex && st.flex_direction == FlexDirection::Row {
            let children = self.build_children(id, None);
            if children.is_empty() {
                return Vec::new();
            }
            let bid = self.alloc(BlockNode {
                id: BlockId(0),
                dom_id: id,
                tag,
                element_id,
                style: st,
                rect: LayoutRect::default(),
                kind: BlockKind::FlexRow { children },
            });
            return vec![bid];
        }

        let has_block_child = self.dom.children(id).any(|c| {
            matches!(self.dom.node(c).kind, NodeKind::Element(_))
                && matches!(self.styles.get(c).display, Display::Block | Display::Flex)
        });

        let list_kind = match tag.as_str() {
            "ul" => Some(ListKind::Unordered),
            "ol" => Some(ListKind::Ordered),
            _ => None,
        };

        if has_block_child || list_kind.is_some() {
            let children = self.build_children(id, list_kind);
            if children.is_empty() {
                return Vec::new();
            }
            let needs_box = st.background.is_some()
                || st.border_width > 0.0
                || st.border_left_width > 0.0
                || st.padding.left > 0.0
                || st.padding.top > 0.0
                || st.margin.top > 0.0
                || st.margin.bottom > 0.0
                || element_id.is_some()
                || matches!(tag.as_str(), "blockquote" | "table" | "ul" | "ol");

            if needs_box {
                let bid = self.alloc(BlockNode {
                    id: BlockId(0),
                    dom_id: id,
                    tag,
                    element_id,
                    style: st,
                    rect: LayoutRect::default(),
                    kind: BlockKind::Container { children },
                });
                return vec![bid];
            }
            return children;
        }

        // Leaf paragraph/heading/list-item/cell containing inline nodes.
        let inline_nodes: Vec<NodeId> = self.dom.children(id).collect();
        if let Some(bid) =
            self.flush_inline_for_block(id, &tag, element_id, st, &inline_nodes, list_marker)
        {
            vec![bid]
        } else {
            Vec::new()
        }
    }

    fn flush_inline(
        &mut self,
        parent: NodeId,
        nodes: &[NodeId],
        list_marker: Option<String>,
    ) -> Option<BlockId> {
        let st = self.styles.get(parent);
        self.flush_inline_for_block(parent, "p", None, st, nodes, list_marker)
    }

    fn flush_inline_for_block(
        &mut self,
        dom_id: NodeId,
        tag: &str,
        element_id: Option<String>,
        style: ComputedStyle,
        nodes: &[NodeId],
        list_marker: Option<String>,
    ) -> Option<BlockId> {
        let mut text = String::new();
        let mut runs = Vec::new();
        let mut links = Vec::new();

        for &nid in nodes {
            self.collect_inline(nid, None, &mut text, &mut runs, &mut links);
        }

        // Trim leading/trailing whitespace while keeping run/link byte offsets valid.
        let leading = text.len() - text.trim_start().len();
        let trimmed = text.trim().to_owned();
        if trimmed.is_empty() {
            return None;
        }
        let max_len = trimmed.len();
        let adjusted_runs: Vec<TextRun> = runs
            .into_iter()
            .filter_map(|mut r| {
                r.start = r.start.saturating_sub(leading).min(max_len);
                r.end = r.end.saturating_sub(leading).min(max_len);
                (r.start < r.end).then_some(r)
            })
            .collect();
        let adjusted_links: Vec<InlineLink> = links
            .into_iter()
            .filter_map(|mut l| {
                l.start = l.start.saturating_sub(leading).min(max_len);
                l.end = l.end.saturating_sub(leading).min(max_len);
                (l.start < l.end).then_some(l)
            })
            .collect();

        let next_bid = BlockId(self.blocks.len() as u32);
        for l in &adjusted_links {
            let label = trimmed.get(l.start..l.end).unwrap_or("").trim().to_owned();
            if !label.is_empty() {
                let idx = self.links.len() + 1;
                self.links.push(LinkSummary {
                    index: idx,
                    text: label,
                    href: l.href.clone(),
                    block: next_bid,
                });
            }
        }

        let bid = self.alloc(BlockNode {
            id: BlockId(0),
            dom_id,
            tag: tag.to_owned(),
            element_id,
            style,
            rect: LayoutRect::default(),
            kind: BlockKind::Paragraph {
                text: trimmed,
                runs: adjusted_runs,
                links: adjusted_links,
                list_marker,
            },
        });
        Some(bid)
    }

    fn collect_inline(
        &self,
        id: NodeId,
        active_href: Option<&str>,
        out_text: &mut String,
        runs: &mut Vec<TextRun>,
        links: &mut Vec<InlineLink>,
    ) {
        let st = self.styles.get(id);
        if st.display == Display::None {
            return;
        }
        match &self.dom.node(id).kind {
            NodeKind::Text(raw) => {
                let collapsed =
                    collapse_inline_segment(raw, out_text.ends_with(' ') || out_text.is_empty());
                if collapsed.is_empty() {
                    return;
                }
                let start = out_text.len();
                out_text.push_str(&collapsed);
                let end = out_text.len();
                runs.push(TextRun {
                    start,
                    end,
                    color: st.color,
                    bold: st.font_weight == FontWeight::Bold,
                    italic: st.italic,
                    underline: st.underline,
                    monospace: st.monospace,
                    background: st.background,
                });
                if let Some(href) = active_href {
                    links.push(InlineLink {
                        start,
                        end,
                        href: href.to_owned(),
                    });
                }
            }
            NodeKind::Element(el) => {
                if el.tag == "br" {
                    out_text.push('\n');
                    return;
                }
                if el.tag == "img" {
                    if let Some(alt) = el.attr("alt").map(str::trim).filter(|a| !a.is_empty()) {
                        let start = out_text.len();
                        out_text.push_str(&format!("[image: {alt}]"));
                        let end = out_text.len();
                        runs.push(TextRun {
                            start,
                            end,
                            color: st.color,
                            bold: false,
                            italic: true,
                            underline: false,
                            monospace: false,
                            background: None,
                        });
                    }
                    return;
                }
                let resolved_href = if el.tag == "a" {
                    el.attr("href")
                        .and_then(|raw| self.base_url.resolve(raw).ok())
                        .map(|u| u.to_string())
                } else {
                    None
                };
                let next_href = resolved_href.as_deref().or(active_href);
                for child in self.dom.children(id) {
                    self.collect_inline(child, next_href, out_text, runs, links);
                }
            }
            NodeKind::Document => {}
        }
    }
}

#[derive(Clone, Copy)]
enum ListKind {
    Unordered,
    Ordered,
}

fn collapse_inline_segment(raw: &str, trim_leading_ws: bool) -> String {
    let had_leading = raw.chars().next().is_some_and(char::is_whitespace);
    let had_trailing = raw.chars().last().is_some_and(char::is_whitespace);
    let collapsed = collapse_ws(raw);
    if collapsed.is_empty() {
        return if !trim_leading_ws && (had_leading || had_trailing) {
            " ".to_owned()
        } else {
            String::new()
        };
    }
    let mut out = String::with_capacity(collapsed.len() + 2);
    if had_leading && !trim_leading_ws {
        out.push(' ');
    }
    out.push_str(&collapsed);
    if had_trailing {
        out.push(' ');
    }
    out
}

fn solve_block_geometry(
    blocks: &mut [BlockNode],
    bid: BlockId,
    x: f32,
    y: f32,
    avail_width: f32,
) -> f32 {
    let style = blocks[bid.index()].style;
    let margin = style.margin;
    let padding = style.padding;
    let mut box_w = (avail_width - margin.left - margin.right).max(40.0);
    if let Some(w) = style.width {
        box_w = box_w.min(w);
    }
    if let Some(mw) = style.max_width {
        box_w = box_w.min(mw);
    }
    let inner_w = (box_w - padding.left - padding.right).max(20.0);
    let box_x = x + margin.left;
    let box_y = y + margin.top;

    let kind_snapshot = blocks[bid.index()].kind.clone();
    let content_h = match kind_snapshot {
        BlockKind::Paragraph { text, .. } => {
            estimate_wrapped_height(&text, inner_w, style.font_size, style.line_height)
        }
        BlockKind::CodeBlock { text } => {
            let lines = text.lines().count().max(1) as f32;
            lines * style.font_size * style.line_height
        }
        BlockKind::Rule => 1.0,
        BlockKind::Container { children } => {
            let mut cy = box_y + padding.top;
            let cx = box_x + padding.left;
            for child in children {
                cy = solve_block_geometry(blocks, child, cx, cy, inner_w);
            }
            (cy - (box_y + padding.top)).max(0.0)
        }
        BlockKind::FlexRow { children } => {
            let count = children.len().max(1) as f32;
            let total_gap = style.gap * (count - 1.0);
            let cell_w = ((inner_w - total_gap) / count).max(40.0);
            let mut cx = box_x + padding.left;
            let cy = box_y + padding.top;
            let mut max_bottom = cy;
            for child in children {
                let bottom = solve_block_geometry(blocks, child, cx, cy, cell_w);
                max_bottom = max_bottom.max(bottom);
                cx += cell_w + style.gap;
            }
            (max_bottom - cy).max(0.0)
        }
    };

    let box_h = padding.top + content_h + padding.bottom;
    blocks[bid.index()].rect = LayoutRect {
        x: box_x,
        y: box_y,
        width: box_w,
        height: box_h,
    };
    box_y + box_h + margin.bottom
}

fn estimate_wrapped_height(text: &str, width: f32, font_size: f32, line_height: f32) -> f32 {
    let avg_char_w = (font_size * 0.54).max(4.0);
    let chars_per_line = (width / avg_char_w).floor().max(12.0) as usize;
    let mut lines = 0usize;
    for raw_line in text.split('\n') {
        let len = raw_line.chars().count();
        lines += len.div_ceil(chars_per_line).max(1);
    }
    lines.max(1) as f32 * font_size * line_height
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use vixen_dom::parse_html;
    use vixen_style::{Palette, resolve_styles};

    #[test]
    fn builds_display_doc_with_links_anchors_and_json_dump() {
        let html = r#"<html><head><title>Vixen Test</title></head><body>
            <h1 id="intro">Introduction</h1>
            <p>Read <a href="/docs/blood.html">Blood Port</a> now.</p>
            <div style="display: flex; flex-direction: row; gap: 12px;">
                <p>Col A</p>
                <p>Col B</p>
            </div>
        </body></html>"#;
        let url = Url::parse("https://example.org/index.html").unwrap();
        let dom = parse_html(html);
        let styles = resolve_styles(&dom, &[], Palette::DARK);
        let doc = build_display_doc(&dom, &styles, &url, 800.0);

        assert_eq!(doc.title, "Vixen Test");
        assert_eq!(doc.links.len(), 1);
        assert_eq!(doc.links[0].href, "https://example.org/docs/blood.html");
        assert!(doc.anchor_y("intro").is_some());
        assert!(doc.content_height > 40.0);
        let json = doc.dump_json();
        assert!(json.contains("\"title\": \"Vixen Test\""));
        assert!(json.contains("https://example.org/docs/blood.html"));
    }
}
