//! Pure CSS parser, selector matcher, and parallel `ComputedStyle` cascade.
//!
//! Stores computed styles in a flat `Vec<ComputedStyle>` indexed by `NodeId::index()`
//! (Structure-of-Arrays / data-oriented design that ports cleanly to Blood value semantics).

#![forbid(unsafe_code)]

use vixen_dom::{DomArena, NodeId, NodeKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const TRANSPARENT: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Display {
    Block,
    Inline,
    Flex,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlexDirection {
    Row,
    Column,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontWeight {
    Normal,
    Bold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Edges {
    pub const fn all(v: f32) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }

    pub const fn xy(x: f32, y: f32) -> Self {
        Self {
            top: y,
            right: x,
            bottom: y,
            left: x,
        }
    }
}

/// Theme palette fed into the UA stylesheet cascade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub bg: Rgba,
    pub surface: Rgba,
    pub code_bg: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub link: Rgba,
    pub accent: Rgba,
    pub border: Rgba,
}

impl Palette {
    pub const DARK: Self = Self {
        bg: Rgba::rgb(17, 19, 24),
        surface: Rgba::rgb(25, 29, 38),
        code_bg: Rgba::rgb(22, 26, 35),
        text: Rgba::rgb(232, 236, 244),
        muted: Rgba::rgb(148, 159, 179),
        link: Rgba::rgb(122, 178, 255),
        accent: Rgba::rgb(245, 130, 72),
        border: Rgba::rgb(46, 54, 70),
    };

    pub const LIGHT: Self = Self {
        bg: Rgba::rgb(250, 250, 248),
        surface: Rgba::rgb(241, 242, 238),
        code_bg: Rgba::rgb(236, 238, 242),
        text: Rgba::rgb(26, 29, 36),
        muted: Rgba::rgb(100, 108, 124),
        link: Rgba::rgb(24, 96, 214),
        accent: Rgba::rgb(222, 92, 38),
        border: Rgba::rgb(214, 218, 226),
    };
}

/// Flat value-type computed style for a single `NodeId`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedStyle {
    pub display: Display,
    pub flex_direction: FlexDirection,
    pub color: Rgba,
    pub background: Option<Rgba>,
    pub border_color: Option<Rgba>,
    pub border_width: f32,
    pub border_left_width: f32,
    pub border_radius: f32,
    pub font_size: f32,
    pub line_height: f32,
    pub font_weight: FontWeight,
    pub italic: bool,
    pub underline: bool,
    pub monospace: bool,
    pub preserve_ws: bool,
    pub text_align: TextAlign,
    pub margin: Edges,
    pub padding: Edges,
    pub gap: f32,
    pub width: Option<f32>,
    pub max_width: Option<f32>,
}

impl ComputedStyle {
    pub fn root_default(palette: Palette) -> Self {
        Self {
            display: Display::Block,
            flex_direction: FlexDirection::Column,
            color: palette.text,
            background: None,
            border_color: None,
            border_width: 0.0,
            border_left_width: 0.0,
            border_radius: 0.0,
            font_size: 16.0,
            line_height: 1.55,
            font_weight: FontWeight::Normal,
            italic: false,
            underline: false,
            monospace: false,
            preserve_ws: false,
            text_align: TextAlign::Left,
            margin: Edges::default(),
            padding: Edges::default(),
            gap: 0.0,
            width: None,
            max_width: None,
        }
    }

    pub fn inherit_from(parent: Self) -> Self {
        Self {
            display: Display::Inline,
            flex_direction: FlexDirection::Row,
            color: parent.color,
            background: None,
            border_color: None,
            border_width: 0.0,
            border_left_width: 0.0,
            border_radius: 0.0,
            font_size: parent.font_size,
            line_height: parent.line_height,
            font_weight: parent.font_weight,
            italic: parent.italic,
            underline: parent.underline,
            monospace: parent.monospace,
            preserve_ws: parent.preserve_ws,
            text_align: parent.text_align,
            margin: Edges::default(),
            padding: Edges::default(),
            gap: 0.0,
            width: None,
            max_width: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub property: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SimpleSelector {
    tag: Option<String>,
    id: Option<String>,
    classes: Vec<String>,
    attr: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Combinator {
    Descendant,
    Child,
}

type Specificity = (u16, u16, u16);

#[derive(Clone, Debug, PartialEq, Eq)]
struct ComplexSelector {
    parts: Vec<(Option<Combinator>, SimpleSelector)>,
    specificity: Specificity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    selectors: Vec<ComplexSelector>,
    declarations: Vec<Declaration>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,
}

/// Parallel `ComputedStyle` array indexed by `NodeId::index()`.
#[derive(Clone, Debug)]
pub struct StyleTree {
    styles: Vec<ComputedStyle>,
}

impl StyleTree {
    #[inline]
    pub fn get(&self, id: NodeId) -> ComputedStyle {
        self.styles[id.index()]
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.styles.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.styles.is_empty()
    }
}

/// Parse a CSS stylesheet string into structured rules.
pub fn parse_stylesheet(css: &str) -> Stylesheet {
    let cleaned = strip_css_comments(css);
    let mut rules = Vec::new();
    let bytes = cleaned.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        // Skip at-rules (`@import`, `@charset`, `@media`, `@keyframes`) cleanly.
        if bytes[i] == b'@' {
            let start = i;
            while i < bytes.len() && bytes[i] != b'{' && bytes[i] != b';' {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b';' {
                i += 1;
                continue;
            }
            let header = cleaned[start..i].to_ascii_lowercase();
            if i < bytes.len() && bytes[i] == b'{' {
                let block_start = i + 1;
                let mut depth = 1usize;
                i += 1;
                while i < bytes.len() && depth > 0 {
                    if bytes[i] == b'{' {
                        depth += 1;
                    } else if bytes[i] == b'}' {
                        depth -= 1;
                    }
                    i += 1;
                }
                // Unwrap `@media screen` / generic `@media` blocks if not print/dark mismatch.
                if header.starts_with("@media") && !header.contains("print") && block_start < i {
                    let inner = &cleaned[block_start..i.saturating_sub(1)];
                    rules.extend(parse_stylesheet(inner).rules);
                }
            }
            continue;
        }

        let sel_start = i;
        while i < bytes.len() && bytes[i] != b'{' {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let sel_text = cleaned[sel_start..i].trim();
        i += 1; // skip '{'
        let decl_start = i;
        while i < bytes.len() && bytes[i] != b'}' {
            i += 1;
        }
        let decl_text = &cleaned[decl_start..i];
        if i < bytes.len() {
            i += 1; // skip '}'
        }

        let selectors: Vec<ComplexSelector> = sel_text
            .split(',')
            .filter_map(parse_complex_selector)
            .collect();
        let declarations = parse_declarations(decl_text);
        if !selectors.is_empty() && !declarations.is_empty() {
            rules.push(Rule {
                selectors,
                declarations,
            });
        }
    }

    Stylesheet { rules }
}

pub fn parse_declarations(input: &str) -> Vec<Declaration> {
    let mut out = Vec::new();
    for part in input.split(';') {
        let Some((prop, val)) = part.split_once(':') else {
            continue;
        };
        let property = prop.trim().to_ascii_lowercase();
        let value = val.trim().trim_end_matches("!important").trim().to_owned();
        if !property.is_empty() && !value.is_empty() {
            out.push(Declaration { property, value });
        }
    }
    out
}

/// Compute styles for every node in `dom` using the UA defaults + author stylesheets + inline styles.
pub fn resolve_styles(dom: &DomArena, extra_sheets: &[Stylesheet], palette: Palette) -> StyleTree {
    let mut author_sheets: Vec<Stylesheet> = dom
        .inline_stylesheets()
        .iter()
        .map(|s| parse_stylesheet(s))
        .collect();
    author_sheets.extend(extra_sheets.iter().cloned());

    let mut styles = vec![ComputedStyle::root_default(palette); dom.len()];
    let mut stack = vec![NodeId::ROOT];

    while let Some(id) = stack.pop() {
        let parent_style = dom
            .node(id)
            .parent
            .map(|p| styles[p.index()])
            .unwrap_or_else(|| ComputedStyle::root_default(palette));

        let computed = match &dom.node(id).kind {
            NodeKind::Document => ComputedStyle::root_default(palette),
            NodeKind::Text(_) => ComputedStyle::inherit_from(parent_style),
            NodeKind::Element(el) => {
                let mut st = ComputedStyle::inherit_from(parent_style);
                apply_ua_defaults(&el.tag, &mut st, palette);

                let mut matched: Vec<(Specificity, usize, &[Declaration])> = Vec::new();
                let mut order = 0usize;
                for sheet in &author_sheets {
                    for rule in &sheet.rules {
                        for sel in &rule.selectors {
                            if selector_matches(dom, id, sel) {
                                matched.push((sel.specificity, order, &rule.declarations));
                            }
                            order += 1;
                        }
                    }
                }
                matched.sort_by_key(|&(spec, ord, _)| (spec, ord));
                for (_, _, decls) in matched {
                    for d in decls {
                        apply_declaration(d, &mut st, parent_style.font_size);
                    }
                }
                if let Some(inline) = el.attr("style") {
                    for d in parse_declarations(inline) {
                        apply_declaration(&d, &mut st, parent_style.font_size);
                    }
                }
                st
            }
        };

        styles[id.index()] = computed;
        let mut kids: Vec<NodeId> = dom.children(id).collect();
        kids.reverse();
        stack.extend(kids);
    }

    StyleTree { styles }
}

fn apply_ua_defaults(tag: &str, st: &mut ComputedStyle, palette: Palette) {
    match tag {
        "head" | "script" | "style" | "noscript" | "template" | "meta" | "link" | "title" => {
            st.display = Display::None;
        }
        "html" | "body" | "main" | "article" | "section" | "div" | "header" | "footer" | "nav"
        | "aside" | "figure" | "figcaption" | "form" | "dl" => {
            st.display = Display::Block;
        }
        "h1" => {
            st.display = Display::Block;
            st.font_size = 30.0;
            st.font_weight = FontWeight::Bold;
            st.line_height = 1.25;
            st.margin = Edges {
                top: 6.0,
                right: 0.0,
                bottom: 14.0,
                left: 0.0,
            };
        }
        "h2" => {
            st.display = Display::Block;
            st.font_size = 23.0;
            st.font_weight = FontWeight::Bold;
            st.line_height = 1.3;
            st.margin = Edges {
                top: 22.0,
                right: 0.0,
                bottom: 10.0,
                left: 0.0,
            };
        }
        "h3" => {
            st.display = Display::Block;
            st.font_size = 19.0;
            st.font_weight = FontWeight::Bold;
            st.line_height = 1.35;
            st.margin = Edges {
                top: 18.0,
                right: 0.0,
                bottom: 8.0,
                left: 0.0,
            };
        }
        "h4" | "h5" | "h6" => {
            st.display = Display::Block;
            st.font_size = 16.5;
            st.font_weight = FontWeight::Bold;
            st.margin = Edges {
                top: 14.0,
                right: 0.0,
                bottom: 6.0,
                left: 0.0,
            };
        }
        "p" => {
            st.display = Display::Block;
            st.margin = Edges {
                top: 0.0,
                right: 0.0,
                bottom: 12.0,
                left: 0.0,
            };
        }
        "ul" | "ol" => {
            st.display = Display::Block;
            st.margin = Edges {
                top: 4.0,
                right: 0.0,
                bottom: 12.0,
                left: 0.0,
            };
            st.padding = Edges {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: 20.0,
            };
        }
        "li" => {
            st.display = Display::Block;
            st.margin = Edges {
                top: 2.0,
                right: 0.0,
                bottom: 4.0,
                left: 0.0,
            };
        }
        "blockquote" => {
            st.display = Display::Block;
            st.color = palette.muted;
            st.background = Some(palette.surface);
            st.border_color = Some(palette.accent);
            st.border_left_width = 3.0;
            st.border_radius = 6.0;
            st.margin = Edges {
                top: 8.0,
                right: 0.0,
                bottom: 14.0,
                left: 0.0,
            };
            st.padding = Edges {
                top: 10.0,
                right: 14.0,
                bottom: 10.0,
                left: 14.0,
            };
        }
        "pre" => {
            st.display = Display::Block;
            st.monospace = true;
            st.preserve_ws = true;
            st.font_size = 13.5;
            st.line_height = 1.45;
            st.background = Some(palette.code_bg);
            st.border_color = Some(palette.border);
            st.border_width = 1.0;
            st.border_radius = 8.0;
            st.margin = Edges {
                top: 8.0,
                right: 0.0,
                bottom: 14.0,
                left: 0.0,
            };
            st.padding = Edges::all(12.0);
        }
        "code" | "kbd" | "samp" | "tt" => {
            st.monospace = true;
            st.font_size = (st.font_size * 0.9).max(12.5);
            if !st.preserve_ws {
                st.background = Some(palette.code_bg);
            }
        }
        "a" => {
            st.color = palette.link;
            st.underline = true;
        }
        "strong" | "b" | "dt" => {
            st.font_weight = FontWeight::Bold;
        }
        "em" | "i" | "cite" => {
            st.italic = true;
        }
        "hr" => {
            st.display = Display::Block;
            st.border_color = Some(palette.border);
            st.border_width = 1.0;
            st.margin = Edges::xy(0.0, 14.0);
        }
        "table" => {
            st.display = Display::Block;
            st.border_color = Some(palette.border);
            st.border_width = 1.0;
            st.border_radius = 8.0;
            st.margin = Edges {
                top: 8.0,
                right: 0.0,
                bottom: 16.0,
                left: 0.0,
            };
        }
        "thead" | "tbody" | "tfoot" => {
            st.display = Display::Block;
        }
        "tr" => {
            st.display = Display::Flex;
            st.flex_direction = FlexDirection::Row;
            st.border_color = Some(palette.border);
        }
        "th" => {
            st.display = Display::Block;
            st.font_weight = FontWeight::Bold;
            st.background = Some(palette.surface);
            st.padding = Edges::xy(10.0, 7.0);
        }
        "td" => {
            st.display = Display::Block;
            st.padding = Edges::xy(10.0, 7.0);
        }
        "dd" => {
            st.display = Display::Block;
            st.padding = Edges {
                top: 0.0,
                right: 0.0,
                bottom: 6.0,
                left: 16.0,
            };
        }
        _ => {}
    }
}

fn apply_declaration(decl: &Declaration, st: &mut ComputedStyle, parent_font: f32) {
    let val = decl.value.as_str();
    match decl.property.as_str() {
        "display" => match val.to_ascii_lowercase().as_str() {
            "none" => st.display = Display::None,
            "block" | "list-item" | "table" => st.display = Display::Block,
            "flex" | "inline-flex" | "grid" => st.display = Display::Flex,
            "inline" | "inline-block" => st.display = Display::Inline,
            _ => {}
        },
        "flex-direction" => match val.to_ascii_lowercase().as_str() {
            "row" | "row-reverse" => st.flex_direction = FlexDirection::Row,
            "column" | "column-reverse" => st.flex_direction = FlexDirection::Column,
            _ => {}
        },
        "color" => {
            if let Some(c) = parse_color(val) {
                st.color = c;
            }
        }
        "background" | "background-color" => {
            if val.eq_ignore_ascii_case("transparent") || val.eq_ignore_ascii_case("none") {
                st.background = None;
            } else if let Some(c) = val.split_ascii_whitespace().find_map(parse_color) {
                st.background = Some(c);
            }
        }
        "border-color" => {
            if let Some(c) = parse_color(val) {
                st.border_color = Some(c);
            }
        }
        "border" => {
            for tok in val.split_ascii_whitespace() {
                if let Some(px) = parse_length(tok, parent_font) {
                    st.border_width = px;
                } else if let Some(c) = parse_color(tok) {
                    st.border_color = Some(c);
                }
            }
        }
        "border-left" => {
            for tok in val.split_ascii_whitespace() {
                if let Some(px) = parse_length(tok, parent_font) {
                    st.border_left_width = px;
                } else if let Some(c) = parse_color(tok) {
                    st.border_color = Some(c);
                }
            }
        }
        "border-radius" => {
            if let Some(px) = parse_length(val, parent_font) {
                st.border_radius = px;
            }
        }
        "font-size" => {
            if let Some(px) = parse_length(val, parent_font) {
                st.font_size = px.clamp(10.0, 56.0);
            }
        }
        "font-weight" => {
            let lw = val.to_ascii_lowercase();
            st.font_weight =
                if lw == "bold" || lw == "bolder" || lw.parse::<u16>().is_ok_and(|n| n >= 600) {
                    FontWeight::Bold
                } else {
                    FontWeight::Normal
                };
        }
        "font-style" => {
            st.italic = val.eq_ignore_ascii_case("italic") || val.eq_ignore_ascii_case("oblique");
        }
        "font-family" => {
            if val.to_ascii_lowercase().contains("mono") {
                st.monospace = true;
            }
        }
        "text-decoration" => {
            let lw = val.to_ascii_lowercase();
            if lw.contains("none") {
                st.underline = false;
            } else if lw.contains("underline") {
                st.underline = true;
            }
        }
        "text-align" => match val.to_ascii_lowercase().as_str() {
            "center" => st.text_align = TextAlign::Center,
            "right" => st.text_align = TextAlign::Right,
            _ => st.text_align = TextAlign::Left,
        },
        "line-height" => {
            if let Ok(mult) = val.parse::<f32>() {
                st.line_height = mult.clamp(1.0, 3.0);
            }
        }
        "gap" => {
            if let Some(px) = parse_length(val, parent_font) {
                st.gap = px;
            }
        }
        "width" => {
            st.width = parse_length(val, parent_font);
        }
        "max-width" => {
            st.max_width = parse_length(val, parent_font);
        }
        "padding" => {
            if let Some(e) = parse_edges(val, parent_font) {
                st.padding = e;
            }
        }
        "padding-top" => {
            if let Some(v) = parse_length(val, parent_font) {
                st.padding.top = v;
            }
        }
        "padding-right" => {
            if let Some(v) = parse_length(val, parent_font) {
                st.padding.right = v;
            }
        }
        "padding-bottom" => {
            if let Some(v) = parse_length(val, parent_font) {
                st.padding.bottom = v;
            }
        }
        "padding-left" => {
            if let Some(v) = parse_length(val, parent_font) {
                st.padding.left = v;
            }
        }
        "margin" => {
            if let Some(e) = parse_edges(val, parent_font) {
                st.margin = e;
            }
        }
        "margin-top" => {
            if let Some(v) = parse_length(val, parent_font) {
                st.margin.top = v;
            }
        }
        "margin-right" => {
            if let Some(v) = parse_length(val, parent_font) {
                st.margin.right = v;
            }
        }
        "margin-bottom" => {
            if let Some(v) = parse_length(val, parent_font) {
                st.margin.bottom = v;
            }
        }
        "margin-left" => {
            if let Some(v) = parse_length(val, parent_font) {
                st.margin.left = v;
            }
        }
        _ => {}
    }
}

fn parse_edges(val: &str, parent_font: f32) -> Option<Edges> {
    let nums: Vec<f32> = val
        .split_ascii_whitespace()
        .filter_map(|t| parse_length(t, parent_font))
        .collect();
    match nums.as_slice() {
        [a] => Some(Edges::all(*a)),
        [y, x] => Some(Edges::xy(*x, *y)),
        [t, x, b] => Some(Edges {
            top: *t,
            right: *x,
            bottom: *b,
            left: *x,
        }),
        [t, r, b, l, ..] => Some(Edges {
            top: *t,
            right: *r,
            bottom: *b,
            left: *l,
        }),
        _ => None,
    }
}

fn parse_length(raw: &str, parent_font: f32) -> Option<f32> {
    let s = raw.trim().to_ascii_lowercase();
    if s == "0" {
        return Some(0.0);
    }
    if let Some(v) = s.strip_suffix("px") {
        return v.parse::<f32>().ok();
    }
    if let Some(v) = s.strip_suffix("rem") {
        return v.parse::<f32>().ok().map(|n| n * 16.0);
    }
    if let Some(v) = s.strip_suffix("em") {
        return v.parse::<f32>().ok().map(|n| n * parent_font);
    }
    if let Some(v) = s.strip_suffix("pt") {
        return v.parse::<f32>().ok().map(|n| n * 1.333);
    }
    None
}

pub fn parse_color(raw: &str) -> Option<Rgba> {
    let s = raw.trim().to_ascii_lowercase();
    if let Some(hex) = s.strip_prefix('#') {
        let bytes = hex.as_bytes();
        return match bytes.len() {
            3 => {
                let r = hex_digit(bytes[0])? * 17;
                let g = hex_digit(bytes[1])? * 17;
                let b = hex_digit(bytes[2])? * 17;
                Some(Rgba::rgb(r, g, b))
            }
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Rgba::rgb(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Rgba::new(r, g, b, a))
            }
            _ => None,
        };
    }
    if let Some(inner) = s
        .strip_prefix("rgb(")
        .or_else(|| s.strip_prefix("rgba("))
        .and_then(|x| x.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner.split([',', '/']).map(str::trim).collect();
        if parts.len() >= 3 {
            let r = parts[0].parse::<u8>().ok()?;
            let g = parts[1].parse::<u8>().ok()?;
            let b = parts[2].parse::<u8>().ok()?;
            let a = parts
                .get(3)
                .and_then(|v| v.parse::<f32>().ok())
                .map(|f| (f.clamp(0.0, 1.0) * 255.0) as u8)
                .unwrap_or(255);
            return Some(Rgba::new(r, g, b, a));
        }
    }
    let named = match s.as_str() {
        "black" => Rgba::rgb(0, 0, 0),
        "white" => Rgba::rgb(255, 255, 255),
        "red" => Rgba::rgb(220, 56, 56),
        "green" => Rgba::rgb(46, 160, 67),
        "blue" => Rgba::rgb(56, 139, 253),
        "orange" => Rgba::rgb(245, 130, 72),
        "yellow" => Rgba::rgb(240, 200, 66),
        "purple" => Rgba::rgb(163, 113, 247),
        "gray" | "grey" => Rgba::rgb(138, 148, 166),
        "silver" => Rgba::rgb(192, 198, 210),
        "navy" => Rgba::rgb(20, 42, 92),
        "teal" => Rgba::rgb(42, 161, 152),
        _ => return None,
    };
    Some(named)
}

fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(10 + (b - b'a')),
        _ => None,
    }
}

fn strip_css_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = &rest[start + 2..];
        if let Some(end) = rest.find("*/") {
            rest = &rest[end + 2..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn parse_complex_selector(raw: &str) -> Option<ComplexSelector> {
    let mut parts = Vec::new();
    let mut pending_comb: Option<Combinator> = None;

    for token in raw.split_ascii_whitespace() {
        if token == ">" {
            pending_comb = Some(Combinator::Child);
            continue;
        }
        if token == "+" || token == "~" {
            return None;
        }
        let simple = parse_simple_selector(token)?;
        let comb = if parts.is_empty() {
            None
        } else {
            Some(pending_comb.take().unwrap_or(Combinator::Descendant))
        };
        parts.push((comb, simple));
    }

    if parts.is_empty() {
        return None;
    }

    let mut ids = 0u16;
    let mut classes = 0u16;
    let mut tags = 0u16;
    for (_, s) in &parts {
        if s.id.is_some() {
            ids += 1;
        }
        classes += s.classes.len() as u16 + u16::from(s.attr.is_some());
        if s.tag.is_some() {
            tags += 1;
        }
    }
    Some(ComplexSelector {
        parts,
        specificity: (ids, classes, tags),
    })
}

fn parse_simple_selector(token: &str) -> Option<SimpleSelector> {
    // Strip pseudo-classes like `:hover` / `:first-child` cleanly without matching them erroneously.
    let base = token.split(':').next().unwrap_or("");
    if base.is_empty() {
        return None;
    }
    if base == "*" {
        return Some(SimpleSelector {
            tag: None,
            id: None,
            classes: Vec::new(),
            attr: None,
        });
    }

    let mut tag = None;
    let mut id = None;
    let mut classes = Vec::new();
    let mut attr = None;

    let bytes = base.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'#' => {
                i += 1;
                let s = i;
                while i < bytes.len() && !matches!(bytes[i], b'.' | b'#' | b'[') {
                    i += 1;
                }
                id = Some(base[s..i].to_owned());
            }
            b'.' => {
                i += 1;
                let s = i;
                while i < bytes.len() && !matches!(bytes[i], b'.' | b'#' | b'[') {
                    i += 1;
                }
                if s < i {
                    classes.push(base[s..i].to_owned());
                }
            }
            b'[' => {
                i += 1;
                let s = i;
                while i < bytes.len() && bytes[i] != b']' && bytes[i] != b'=' {
                    i += 1;
                }
                attr = Some(base[s..i].to_ascii_lowercase());
                while i < bytes.len() && bytes[i] != b']' {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
            }
            _ => {
                let s = i;
                while i < bytes.len() && !matches!(bytes[i], b'.' | b'#' | b'[') {
                    i += 1;
                }
                tag = Some(base[s..i].to_ascii_lowercase());
            }
        }
    }

    Some(SimpleSelector {
        tag,
        id,
        classes,
        attr,
    })
}

fn simple_matches(dom: &DomArena, id: NodeId, sel: &SimpleSelector) -> bool {
    let Some(el) = dom.node(id).as_element() else {
        return false;
    };
    if let Some(tag) = &sel.tag
        && !el.tag.eq_ignore_ascii_case(tag)
    {
        return false;
    }
    if let Some(wanted_id) = &sel.id
        && el.id() != Some(wanted_id.as_str())
    {
        return false;
    }
    for cls in &sel.classes {
        if !el.has_class(cls) {
            return false;
        }
    }
    if let Some(attr) = &sel.attr
        && el.attr(attr).is_none()
    {
        return false;
    }
    true
}

fn selector_matches(dom: &DomArena, id: NodeId, sel: &ComplexSelector) -> bool {
    let mut idx = sel.parts.len() - 1;
    if !simple_matches(dom, id, &sel.parts[idx].1) {
        return false;
    }
    let mut cur = id;
    while idx > 0 {
        let comb = sel.parts[idx].0.unwrap_or(Combinator::Descendant);
        idx -= 1;
        let target = &sel.parts[idx].1;
        match comb {
            Combinator::Child => {
                let Some(parent) = dom.node(cur).parent else {
                    return false;
                };
                if !simple_matches(dom, parent, target) {
                    return false;
                }
                cur = parent;
            }
            Combinator::Descendant => {
                let mut found = None;
                let mut anc = dom.node(cur).parent;
                while let Some(a) = anc {
                    if simple_matches(dom, a, target) {
                        found = Some(a);
                        break;
                    }
                    anc = dom.node(a).parent;
                }
                let Some(matched_anc) = found else {
                    return false;
                };
                cur = matched_anc;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use vixen_dom::parse_html;

    #[test]
    fn cascades_specificity_and_inline_styles() {
        let dom = parse_html(
            r#"<style>
                p { color: #111111; font-size: 15px; }
                .lead { color: #2255ff; }
                #hero p.lead { color: #ff6600; }
            </style>
            <div id="hero"><p class="lead">Hello</p><p style="display: none">Hidden</p></div>"#,
        );
        let tree = resolve_styles(&dom, &[], Palette::DARK);
        let p_lead = dom.query_selector("p.lead").unwrap();
        assert_eq!(tree.get(p_lead).color, Rgba::rgb(0xff, 0x66, 0x00));
        assert_eq!(tree.get(p_lead).font_size, 15.0);
    }
}
