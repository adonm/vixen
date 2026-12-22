//! Flat arena DOM (`NodeId(u32)`) and HTML5-aware parser.
//!
//! Designed specifically for Blood's value semantics and lexical ownership:
//! - Zero `Rc`, zero `RefCell`, zero cyclic pointers, `#![forbid(unsafe_code)]`.
//! - Every node lives in `DomArena::nodes: Vec<Node>` addressed by a 32-bit `NodeId`.
//! - Tree traversal and mutation operate on pure integer indices.

#![forbid(unsafe_code)]

use std::fmt;

/// Compact 32-bit handle into [`DomArena`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub u32);

impl NodeId {
    pub const ROOT: Self = Self(0);

    #[inline]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

impl fmt::Debug for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeId({})", self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attr {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementData {
    pub tag: String,
    pub attrs: Vec<Attr>,
}

impl ElementData {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(name))
            .map(|a| a.value.as_str())
    }

    pub fn id(&self) -> Option<&str> {
        self.attr("id")
    }

    pub fn has_class(&self, class_name: &str) -> bool {
        self.attr("class")
            .is_some_and(|classes| classes.split_ascii_whitespace().any(|c| c == class_name))
    }

    pub fn set_attr(&mut self, name: &str, value: String) {
        if let Some(existing) = self
            .attrs
            .iter_mut()
            .find(|a| a.name.eq_ignore_ascii_case(name))
        {
            existing.value = value;
        } else {
            self.attrs.push(Attr {
                name: name.to_ascii_lowercase(),
                value,
            });
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Document,
    Element(ElementData),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub first_child: Option<NodeId>,
    pub last_child: Option<NodeId>,
    pub prev_sibling: Option<NodeId>,
    pub next_sibling: Option<NodeId>,
    pub kind: NodeKind,
}

impl Node {
    pub fn as_element(&self) -> Option<&ElementData> {
        match &self.kind {
            NodeKind::Element(e) => Some(e),
            _ => None,
        }
    }

    pub fn as_element_mut(&mut self) -> Option<&mut ElementData> {
        match &mut self.kind {
            NodeKind::Element(e) => Some(e),
            _ => None,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::Text(t) => Some(t.as_str()),
            _ => None,
        }
    }
}

/// Flat, arena-backed DOM tree (value type, no pointer cycles).
#[derive(Clone, Debug)]
pub struct DomArena {
    nodes: Vec<Node>,
}

impl Default for DomArena {
    fn default() -> Self {
        Self::new()
    }
}

impl DomArena {
    pub fn new() -> Self {
        Self {
            nodes: vec![Node {
                id: NodeId::ROOT,
                parent: None,
                first_child: None,
                last_child: None,
                prev_sibling: None,
                next_sibling: None,
                kind: NodeKind::Document,
            }],
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.nodes.len() <= 1
    }

    #[inline]
    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id.index()]
    }

    #[inline]
    pub fn node_mut(&mut self, id: NodeId) -> &mut Node {
        &mut self.nodes[id.index()]
    }

    pub fn iter_ids(&self) -> impl Iterator<Item = NodeId> {
        (0..self.nodes.len() as u32).map(NodeId)
    }

    pub fn alloc(&mut self, kind: NodeKind) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(Node {
            id,
            parent: None,
            first_child: None,
            last_child: None,
            prev_sibling: None,
            next_sibling: None,
            kind,
        });
        id
    }

    pub fn append_child(&mut self, parent: NodeId, child: NodeId) {
        let prev_last = self.nodes[parent.index()].last_child;
        self.nodes[child.index()].parent = Some(parent);
        self.nodes[child.index()].prev_sibling = prev_last;
        self.nodes[child.index()].next_sibling = None;
        if let Some(last) = prev_last {
            self.nodes[last.index()].next_sibling = Some(child);
        } else {
            self.nodes[parent.index()].first_child = Some(child);
        }
        self.nodes[parent.index()].last_child = Some(child);
    }

    pub fn children(&self, parent: NodeId) -> ChildIter<'_> {
        ChildIter {
            arena: self,
            next: self.nodes[parent.index()].first_child,
        }
    }

    /// Collect all descendant text into a single string.
    pub fn text_content(&self, root: NodeId) -> String {
        let mut out = String::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            match &self.node(id).kind {
                NodeKind::Text(t) => out.push_str(t),
                NodeKind::Document | NodeKind::Element(_) => {
                    let mut kids: Vec<NodeId> = self.children(id).collect();
                    kids.reverse();
                    stack.extend(kids);
                }
            }
        }
        out
    }

    /// Replace all children of `target` with a single text node.
    pub fn set_text_content(&mut self, target: NodeId, text: String) {
        self.nodes[target.index()].first_child = None;
        self.nodes[target.index()].last_child = None;
        if !text.is_empty() {
            let tid = self.alloc(NodeKind::Text(text));
            self.append_child(target, tid);
        }
    }

    /// Return `<title>` text if present.
    pub fn title(&self) -> Option<String> {
        self.find_first_tag("title")
            .map(|id| collapse_ws(&self.text_content(id)))
    }

    /// Return `<base href="...">` if present.
    pub fn base_href(&self) -> Option<String> {
        self.find_first_tag("base")
            .and_then(|id| self.node(id).as_element()?.attr("href").map(str::to_owned))
    }

    /// Return all inline `<style>` stylesheet contents in document order.
    pub fn inline_stylesheets(&self) -> Vec<String> {
        let mut sheets = Vec::new();
        for id in self.iter_ids() {
            if let Some(el) = self.node(id).as_element()
                && el.tag == "style"
            {
                sheets.push(self.text_content(id));
            }
        }
        sheets
    }

    /// Return all inline `<script>` blocks (ignoring external or non-JS script types).
    pub fn inline_scripts(&self) -> Vec<String> {
        let mut scripts = Vec::new();
        for id in self.iter_ids() {
            if let Some(el) = self.node(id).as_element()
                && el.tag == "script"
                && el.attr("src").is_none()
            {
                let ty = el.attr("type").unwrap_or("").trim();
                let is_js = ty.is_empty()
                    || ty.eq_ignore_ascii_case("text/javascript")
                    || ty.eq_ignore_ascii_case("application/javascript")
                    || ty.eq_ignore_ascii_case("module");
                if is_js {
                    let body = self.text_content(id);
                    if !body.trim().is_empty() {
                        scripts.push(body);
                    }
                }
            }
        }
        scripts
    }

    pub fn find_first_tag(&self, tag: &str) -> Option<NodeId> {
        for id in self.iter_ids() {
            if let Some(el) = self.node(id).as_element()
                && el.tag.eq_ignore_ascii_case(tag)
            {
                return Some(id);
            }
        }
        None
    }

    pub fn get_element_by_id(&self, wanted: &str) -> Option<NodeId> {
        for id in self.iter_ids() {
            if let Some(el) = self.node(id).as_element()
                && el.id() == Some(wanted)
            {
                return Some(id);
            }
        }
        None
    }

    /// Minimal CSS selector lookup (`#id`, `.class`, `tag`, `tag.class`).
    pub fn query_selector(&self, selector: &str) -> Option<NodeId> {
        let sel = selector.trim();
        if let Some(id_name) = sel.strip_prefix('#') {
            return self.get_element_by_id(id_name);
        }
        if let Some(class_name) = sel.strip_prefix('.') {
            for id in self.iter_ids() {
                if self
                    .node(id)
                    .as_element()
                    .is_some_and(|e| e.has_class(class_name))
                {
                    return Some(id);
                }
            }
            return None;
        }
        if let Some((tag, class_name)) = sel.split_once('.') {
            for id in self.iter_ids() {
                if self
                    .node(id)
                    .as_element()
                    .is_some_and(|e| e.tag.eq_ignore_ascii_case(tag) && e.has_class(class_name))
                {
                    return Some(id);
                }
            }
            return None;
        }
        self.find_first_tag(sel)
    }

    /// Return `<body>` node if present, otherwise `NodeId::ROOT`.
    pub fn body_or_root(&self) -> NodeId {
        self.find_first_tag("body").unwrap_or(NodeId::ROOT)
    }
}

#[derive(Debug)]
pub struct ChildIter<'a> {
    arena: &'a DomArena,
    next: Option<NodeId>,
}

impl Iterator for ChildIter<'_> {
    type Item = NodeId;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.next?;
        self.next = self.arena.node(current).next_sibling;
        Some(current)
    }
}

/// Parse HTML text into a flat [`DomArena`].
pub fn parse_html(input: &str) -> DomArena {
    let mut arena = DomArena::new();
    let mut open_stack: Vec<NodeId> = vec![NodeId::ROOT];
    let bytes = input.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        // Check if we are inside a raw-text tag (`script`, `style`, `title`, `textarea`, `noscript`).
        if let Some(raw_tag) = current_raw_text_tag(&arena, &open_stack) {
            let close_needle = format!("</{raw_tag}");
            if let Some(rel) = find_ascii_case_insensitive(&input[i..], &close_needle) {
                let raw_chunk = &input[i..i + rel];
                if !raw_chunk.is_empty() {
                    let content = if raw_tag == "title" || raw_tag == "textarea" {
                        decode_entities(raw_chunk)
                    } else {
                        raw_chunk.to_owned()
                    };
                    let tid = arena.alloc(NodeKind::Text(content));
                    arena.append_child(*open_stack.last().unwrap(), tid);
                }
                i += rel + close_needle.len();
                while i < bytes.len() && bytes[i] != b'>' {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
                open_stack.pop();
                continue;
            } else {
                let rest = &input[i..];
                if !rest.is_empty() {
                    let tid = arena.alloc(NodeKind::Text(rest.to_owned()));
                    arena.append_child(*open_stack.last().unwrap(), tid);
                }
                break;
            }
        }

        if bytes[i] == b'<' {
            // Comment `<!-- ... -->`
            if input[i..].starts_with("<!--") {
                if let Some(end) = input[i + 4..].find("-->") {
                    i += 4 + end + 3;
                } else {
                    break;
                }
                continue;
            }
            // Doctype / declaration `<!...>` or processing instruction `<?...>`
            if input[i..].starts_with("<!") || input[i..].starts_with("<?") {
                if let Some(end) = input[i..].find('>') {
                    i += end + 1;
                } else {
                    break;
                }
                continue;
            }
            // Closing tag `</tag>`
            if input[i..].starts_with("</") {
                i += 2;
                let start = i;
                while i < bytes.len() && is_tag_name_byte(bytes[i]) {
                    i += 1;
                }
                let tag = input[start..i].to_ascii_lowercase();
                while i < bytes.len() && bytes[i] != b'>' {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
                if !tag.is_empty() {
                    pop_matching(&arena, &mut open_stack, &tag);
                }
                continue;
            }
            // Opening tag `<tag attr="val" ...>`
            if i + 1 < bytes.len() && bytes[i + 1].is_ascii_alphabetic() {
                let (tag, attrs, self_closing, next_i) = parse_start_tag(input, i + 1);
                i = next_i;

                close_implicit_parents(&arena, &mut open_stack, &tag);

                let parent = *open_stack.last().unwrap_or(&NodeId::ROOT);
                let node_id = arena.alloc(NodeKind::Element(ElementData {
                    tag: tag.clone(),
                    attrs,
                }));
                arena.append_child(parent, node_id);
                if !self_closing && !is_void_element(&tag) {
                    open_stack.push(node_id);
                }
                continue;
            }
            // Bare `<` treated as literal text
            let parent = *open_stack.last().unwrap_or(&NodeId::ROOT);
            append_text(&mut arena, parent, "<");
            i += 1;
        } else {
            let start = i;
            while i < bytes.len() && bytes[i] != b'<' {
                i += 1;
            }
            let decoded = decode_entities(&input[start..i]);
            if !decoded.is_empty() {
                let parent = *open_stack.last().unwrap_or(&NodeId::ROOT);
                append_text(&mut arena, parent, &decoded);
            }
        }
    }

    arena
}

fn append_text(arena: &mut DomArena, parent: NodeId, text: &str) {
    if let Some(last) = arena.node(parent).last_child
        && let NodeKind::Text(existing) = &mut arena.node_mut(last).kind
    {
        existing.push_str(text);
        return;
    }
    let tid = arena.alloc(NodeKind::Text(text.to_owned()));
    arena.append_child(parent, tid);
}

fn current_raw_text_tag<'a>(arena: &'a DomArena, open_stack: &[NodeId]) -> Option<&'a str> {
    let top = *open_stack.last()?;
    let tag = arena.node(top).as_element()?.tag.as_str();
    match tag {
        "script" | "style" | "title" | "textarea" | "noscript" => Some(tag),
        _ => None,
    }
}

fn parse_start_tag(input: &str, mut i: usize) -> (String, Vec<Attr>, bool, usize) {
    let bytes = input.as_bytes();
    let tag_start = i;
    while i < bytes.len() && is_tag_name_byte(bytes[i]) {
        i += 1;
    }
    let tag = input[tag_start..i].to_ascii_lowercase();
    let mut attrs = Vec::new();
    let mut self_closing = false;

    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i] == b'>' {
            i += 1;
            break;
        }
        if bytes[i] == b'/' {
            self_closing = true;
            i += 1;
            if i < bytes.len() && bytes[i] == b'>' {
                i += 1;
                break;
            }
            continue;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'>'
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let name = input[name_start..i].to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let value = if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let v_start = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                let raw_val = &input[v_start..i];
                if i < bytes.len() {
                    i += 1;
                }
                decode_entities(raw_val)
            } else {
                let v_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                    i += 1;
                }
                decode_entities(&input[v_start..i])
            }
        } else {
            String::new()
        };
        if !name.is_empty() {
            attrs.push(Attr { name, value });
        }
    }

    (tag, attrs, self_closing, i)
}

fn pop_matching(arena: &DomArena, open_stack: &mut Vec<NodeId>, closing: &str) {
    if let Some(pos) = open_stack.iter().rposition(|&id| {
        arena
            .node(id)
            .as_element()
            .is_some_and(|e| e.tag == closing)
    }) && pos > 0
    {
        open_stack.truncate(pos);
    }
}

fn close_implicit_parents(arena: &DomArena, open_stack: &mut Vec<NodeId>, incoming: &str) {
    let Some(&top) = open_stack.last() else {
        return;
    };
    let Some(top_tag) = arena.node(top).as_element().map(|e| e.tag.as_str()) else {
        return;
    };

    let should_close = match top_tag {
        "p" => matches!(
            incoming,
            "p" | "div"
                | "h1"
                | "h2"
                | "h3"
                | "h4"
                | "h5"
                | "h6"
                | "ul"
                | "ol"
                | "li"
                | "pre"
                | "blockquote"
                | "table"
                | "hr"
                | "section"
                | "article"
                | "header"
                | "footer"
                | "nav"
                | "main"
        ),
        "li" => incoming == "li",
        "dt" | "dd" => matches!(incoming, "dt" | "dd"),
        "td" | "th" => matches!(incoming, "td" | "th" | "tr"),
        "tr" => incoming == "tr",
        "head" => incoming == "body",
        _ => false,
    };

    if should_close && open_stack.len() > 1 {
        open_stack.pop();
    }
}

fn is_tag_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b':' || b == b'_'
}

fn is_void_element(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || n.len() > h.len() {
        return None;
    }
    for i in 0..=h.len() - n.len() {
        if h[i..i + n.len()].eq_ignore_ascii_case(n) {
            return Some(i);
        }
    }
    None
}

/// Decode common HTML character references (`&amp;`, `&#123;`, `&#x1F98A;`, etc.).
pub fn decode_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_owned();
    }
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        if let Some(semi) = rest[1..].find(';').filter(|&n| n <= 12) {
            let entity = &rest[1..1 + semi];
            if let Some(decoded) = decode_single_entity(entity) {
                out.push_str(&decoded);
                rest = &rest[2 + semi..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

fn decode_single_entity(entity: &str) -> Option<String> {
    if let Some(hex) = entity
        .strip_prefix("#x")
        .or_else(|| entity.strip_prefix("#X"))
    {
        let code = u32::from_str_radix(hex, 16).ok()?;
        return char::from_u32(code).map(|c| c.to_string());
    }
    if let Some(dec) = entity.strip_prefix('#') {
        let code = dec.parse::<u32>().ok()?;
        return char::from_u32(code).map(|c| c.to_string());
    }
    let s = match entity {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => "\u{00A0}",
        "mdash" => "\u{2014}",
        "ndash" => "\u{2013}",
        "hellip" => "\u{2026}",
        "copy" => "\u{00A9}",
        "reg" => "\u{00AE}",
        "trade" => "\u{2122}",
        "rarr" => "\u{2192}",
        "larr" => "\u{2190}",
        "times" => "\u{00D7}",
        "middot" => "\u{00B7}",
        "bull" => "\u{2022}",
        "lsquo" => "\u{2018}",
        "rsquo" => "\u{2019}",
        "ldquo" => "\u{201C}",
        "rdquo" => "\u{201D}",
        _ => return None,
    };
    Some(s.to_owned())
}

pub fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_ws = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !prev_ws && !out.is_empty() {
                out.push(' ');
            }
            prev_ws = true;
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_arena_dom_with_entities_and_implicit_closes() {
        let html = r#"<!doctype html>
        <html>
          <head><title>Vixen &amp; Blood &#x2192; Test</title><style>p { color: red; }</style></head>
          <body>
            <h1 id="top" class="hero title">Hello</h1>
            <p>First <a href="/next">link</a>
            <p>Second &mdash; clean</p>
            <ul><li>One<li>Two</ul>
            <script>let x = 1 < 2;</script>
          </body>
        </html>"#;

        let dom = parse_html(html);
        assert_eq!(dom.title().as_deref(), Some("Vixen & Blood → Test"));
        assert_eq!(dom.inline_stylesheets(), vec!["p { color: red; }"]);
        assert_eq!(dom.inline_scripts(), vec!["let x = 1 < 2;"]);
        let h1 = dom.get_element_by_id("top").unwrap();
        assert_eq!(dom.text_content(h1), "Hello");
        assert!(dom.node(h1).as_element().unwrap().has_class("hero"));
    }
}
