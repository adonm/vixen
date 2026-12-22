//! Explicit capability boundaries for Vixen.
//!
//! Every side effect in the browser (network, filesystem, clock, storage, permission prompts)
//! passes through a narrow trait defined here rather than globals or thread-locals.
//! When porting to Blood, each trait becomes a typed effect declared via `needs` and `fails`,
//! and production / private-browsing / deterministic-test modes become effect handlers.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

/// Parsed URL with explicit scheme, authority, path, query, and fragment.
/// Value type with zero external dependencies so it ports 1:1 into Blood.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Url {
    pub scheme: String,
    pub host: String,
    pub port: Option<u16>,
    pub path: String,
    pub query: Option<String>,
    pub fragment: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UrlError {
    Empty,
    MissingScheme,
    InvalidPort(String),
}

impl fmt::Display for UrlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "empty URL"),
            Self::MissingScheme => write!(f, "missing URL scheme"),
            Self::InvalidPort(p) => write!(f, "invalid port: {p}"),
        }
    }
}

impl std::error::Error for UrlError {}

impl Url {
    /// Parse an absolute URL (`http://`, `https://`, `file://`, `vixen://`, `about:`).
    pub fn parse(raw: &str) -> Result<Self, UrlError> {
        let s = raw.trim();
        if s.is_empty() {
            return Err(UrlError::Empty);
        }
        let Some(colon) = s.find(':') else {
            return Err(UrlError::MissingScheme);
        };
        let scheme = s[..colon].to_ascii_lowercase();
        let rest = &s[colon + 1..];

        let (rest, fragment) = match rest.find('#') {
            Some(i) => (&rest[..i], Some(rest[i + 1..].to_owned())),
            None => (rest, None),
        };
        let (rest, query) = match rest.find('?') {
            Some(i) => (&rest[..i], Some(rest[i + 1..].to_owned())),
            None => (rest, None),
        };

        if let Some(after_slashes) = rest.strip_prefix("//") {
            let (authority, path) = match after_slashes.find('/') {
                Some(i) => (&after_slashes[..i], after_slashes[i..].to_owned()),
                None => (after_slashes, "/".to_owned()),
            };
            let (host, port) = if scheme == "file" {
                (authority.to_owned(), None)
            } else if let Some(idx) = authority.rfind(':') {
                let maybe_port = &authority[idx + 1..];
                if !maybe_port.is_empty() && maybe_port.chars().all(|c| c.is_ascii_digit()) {
                    let p = maybe_port
                        .parse::<u16>()
                        .map_err(|_| UrlError::InvalidPort(maybe_port.to_owned()))?;
                    (authority[..idx].to_ascii_lowercase(), Some(p))
                } else {
                    (authority.to_ascii_lowercase(), None)
                }
            } else {
                (authority.to_ascii_lowercase(), None)
            };
            Ok(Self {
                scheme,
                host,
                port,
                path: if path.is_empty() {
                    "/".to_owned()
                } else {
                    path
                },
                query,
                fragment,
            })
        } else {
            Ok(Self {
                scheme,
                host: String::new(),
                port: None,
                path: rest.to_owned(),
                query,
                fragment,
            })
        }
    }

    /// Resolve a relative reference (`href` or `src`) against `self`.
    pub fn resolve(&self, reference: &str) -> Result<Self, UrlError> {
        let r = reference.trim();
        if r.is_empty() {
            return Ok(self.clone());
        }
        if let Some(frag) = r.strip_prefix('#') {
            let mut next = self.clone();
            next.fragment = Some(frag.to_owned());
            return Ok(next);
        }
        if let Some(proto_rel) = r.strip_prefix("//") {
            return Self::parse(&format!("{}:{proto_rel}", self.scheme));
        }
        if r.contains("://") || r.starts_with("vixen:") || r.starts_with("about:") {
            return Self::parse(r);
        }

        let (r_no_frag, fragment) = match r.find('#') {
            Some(i) => (&r[..i], Some(r[i + 1..].to_owned())),
            None => (r, None),
        };
        let (r_path, query) = match r_no_frag.find('?') {
            Some(i) => (&r_no_frag[..i], Some(r_no_frag[i + 1..].to_owned())),
            None => (r_no_frag, None),
        };

        let merged = if r_path.starts_with('/') {
            normalize_path(r_path)
        } else if r_path.is_empty() {
            self.path.clone()
        } else {
            let base_dir = match self.path.rfind('/') {
                Some(i) => &self.path[..=i],
                None => "/",
            };
            normalize_path(&format!("{base_dir}{r_path}"))
        };

        Ok(Self {
            scheme: self.scheme.clone(),
            host: self.host.clone(),
            port: self.port,
            path: merged,
            query,
            fragment,
        })
    }

    /// Format without fragment (for cache/fetch comparison).
    pub fn without_fragment(&self) -> String {
        let mut out = String::new();
        out.push_str(&self.scheme);
        if self.scheme == "about" {
            out.push(':');
            out.push_str(&self.path);
        } else {
            out.push_str("://");
            out.push_str(&self.host);
            if let Some(p) = self.port {
                out.push(':');
                out.push_str(&p.to_string());
            }
            if self.scheme == "vixen" && self.path == "/" {
                // Keep clean `vixen://welcome` without a trailing slash.
            } else {
                if !self.path.starts_with('/') && !self.path.is_empty() {
                    out.push('/');
                }
                out.push_str(&self.path);
            }
        }
        if let Some(q) = &self.query {
            out.push('?');
            out.push_str(q);
        }
        out
    }

    /// Security origin tuple (`scheme://host[:port]`).
    pub fn origin(&self) -> String {
        match self.port {
            Some(p) => format!("{}://{}:{}", self.scheme, self.host, p),
            None => format!("{}://{}", self.scheme, self.host),
        }
    }

    /// Return local filesystem path if `file://`.
    pub fn to_file_path(&self) -> Option<&str> {
        (self.scheme == "file").then_some(self.path.as_str())
    }
}

impl fmt::Display for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.without_fragment())?;
        if let Some(frag) = &self.fragment {
            f.write_str("#")?;
            f.write_str(frag)?;
        }
        Ok(())
    }
}

fn normalize_path(raw: &str) -> String {
    let mut stack: Vec<&str> = Vec::new();
    let trailing_slash = raw.ends_with('/') && raw.len() > 1;
    for seg in raw.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            other => stack.push(other),
        }
    }
    let mut out = String::from("/");
    out.push_str(&stack.join("/"));
    if trailing_slash && !out.ends_with('/') {
        out.push('/');
    }
    out
}

/// Pure response value returned by the `Net` capability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse {
    pub final_url: Url,
    pub status: u16,
    pub content_type: String,
    pub body: String,
}

/// Typed failure for `Net` / `Fs` capabilities (Blood `fails CapError`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CapError {
    Denied {
        capability: &'static str,
        origin: String,
    },
    Network(String),
    Filesystem(String),
    UnsupportedScheme(String),
    InvalidUrl(String),
}

impl fmt::Display for CapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Denied { capability, origin } => {
                write!(f, "capability `{capability}` denied for origin `{origin}`")
            }
            Self::Network(msg) => write!(f, "network error: {msg}"),
            Self::Filesystem(msg) => write!(f, "filesystem error: {msg}"),
            Self::UnsupportedScheme(s) => write!(f, "unsupported scheme: {s}"),
            Self::InvalidUrl(u) => write!(f, "invalid URL: {u}"),
        }
    }
}

impl std::error::Error for CapError {}

/// Network capability (`needs Net`).
pub trait NetCap {
    fn get(&self, url: &Url) -> Result<HttpResponse, CapError>;
}

/// Read-only filesystem capability (`needs Fs`).
pub trait FsCap {
    fn read_to_string(&self, path: &str) -> Result<String, CapError>;
}

/// Monotonic / wall clock capability (`needs Clock`).
pub trait ClockCap {
    fn now_ms(&self) -> u64;
}

/// Key-value storage capability (`needs Storage`), scoped by origin.
pub trait StorageCap {
    fn get_item(&self, origin: &str, key: &str) -> Option<String>;
    fn set_item(&mut self, origin: &str, key: &str, value: String) -> Result<(), CapError>;
    fn remove_item(&mut self, origin: &str, key: &str);
}

/// Capability kinds gated by site permissions (models Blood effect handlers).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SiteCapability {
    Network,
    Scripting,
    LocalStorage,
    Clipboard,
    LocalFile,
}

impl SiteCapability {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Network => "Net",
            Self::Scripting => "Script",
            Self::LocalStorage => "Storage",
            Self::Clipboard => "Clipboard",
            Self::LocalFile => "Fs",
        }
    }
}

/// Decision returned by a permission handler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny,
}

/// Recorded capability check for inspection/audit in the browser UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityEvent {
    pub origin: String,
    pub capability: SiteCapability,
    pub decision: Decision,
    pub timestamp_ms: u64,
}

/// Policy handler mapping `(origin, SiteCapability) -> Decision`.
#[derive(Clone, Debug, Default)]
pub struct PermissionPolicy {
    overrides: BTreeMap<(String, SiteCapability), Decision>,
    pub default_scripting: bool,
    audit_log: Vec<CapabilityEvent>,
}

impl PermissionPolicy {
    pub fn reading_default() -> Self {
        Self {
            overrides: BTreeMap::new(),
            default_scripting: true,
            audit_log: Vec::new(),
        }
    }

    pub fn set(&mut self, origin: impl Into<String>, cap: SiteCapability, decision: Decision) {
        self.overrides.insert((origin.into(), cap), decision);
    }

    pub fn check(&mut self, origin: &str, cap: SiteCapability, now_ms: u64) -> Decision {
        let decision = self
            .overrides
            .get(&(origin.to_owned(), cap))
            .copied()
            .unwrap_or(match cap {
                SiteCapability::Network
                | SiteCapability::LocalStorage
                | SiteCapability::LocalFile => Decision::Allow,
                SiteCapability::Scripting => {
                    if self.default_scripting {
                        Decision::Allow
                    } else {
                        Decision::Deny
                    }
                }
                SiteCapability::Clipboard => Decision::Deny,
            });
        self.audit_log.push(CapabilityEvent {
            origin: origin.to_owned(),
            capability: cap,
            decision,
            timestamp_ms: now_ms,
        });
        if self.audit_log.len() > 64 {
            let drain = self.audit_log.len() - 64;
            self.audit_log.drain(..drain);
        }
        decision
    }

    pub fn audit_log(&self) -> &[CapabilityEvent] {
        &self.audit_log
    }
}

/// Deterministic in-memory capability bundle for offline tests & fuzzing.
#[derive(Clone, Debug, Default)]
pub struct MemoryCaps {
    pub pages: BTreeMap<String, HttpResponse>,
    pub files: BTreeMap<String, String>,
    pub storage: BTreeMap<(String, String), String>,
    pub now_ms: u64,
}

impl MemoryCaps {
    pub fn insert_html(&mut self, url: &str, html: impl Into<String>) {
        let parsed = Url::parse(url).expect("valid test URL");
        self.pages.insert(
            parsed.without_fragment(),
            HttpResponse {
                final_url: parsed,
                status: 200,
                content_type: "text/html; charset=utf-8".to_owned(),
                body: html.into(),
            },
        );
    }
}

impl NetCap for MemoryCaps {
    fn get(&self, url: &Url) -> Result<HttpResponse, CapError> {
        self.pages
            .get(&url.without_fragment())
            .cloned()
            .ok_or_else(|| CapError::Network(format!("404 not found in MemoryCaps: {url}")))
    }
}

impl FsCap for MemoryCaps {
    fn read_to_string(&self, path: &str) -> Result<String, CapError> {
        self.files
            .get(path)
            .cloned()
            .ok_or_else(|| CapError::Filesystem(format!("missing file in MemoryCaps: {path}")))
    }
}

impl ClockCap for MemoryCaps {
    fn now_ms(&self) -> u64 {
        self.now_ms
    }
}

impl StorageCap for MemoryCaps {
    fn get_item(&self, origin: &str, key: &str) -> Option<String> {
        self.storage
            .get(&(origin.to_owned(), key.to_owned()))
            .cloned()
    }

    fn set_item(&mut self, origin: &str, key: &str, value: String) -> Result<(), CapError> {
        self.storage
            .insert((origin.to_owned(), key.to_owned()), value);
        Ok(())
    }

    fn remove_item(&mut self, origin: &str, key: &str) {
        self.storage.remove(&(origin.to_owned(), key.to_owned()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_and_fragment_urls() {
        let base = Url::parse("https://en.wikipedia.org/wiki/Rust_(programming_language)").unwrap();
        assert_eq!(
            base.resolve("/wiki/Memory_safety#History")
                .unwrap()
                .to_string(),
            "https://en.wikipedia.org/wiki/Memory_safety#History"
        );
        assert_eq!(
            base.resolve("#Design").unwrap().to_string(),
            "https://en.wikipedia.org/wiki/Rust_(programming_language)#Design"
        );
        assert_eq!(
            base.resolve("../docs/./guide.html").unwrap().to_string(),
            "https://en.wikipedia.org/docs/guide.html"
        );
    }

    #[test]
    fn permission_policy_audits_and_respects_overrides() {
        let mut policy = PermissionPolicy::reading_default();
        assert_eq!(
            policy.check("https://example.com", SiteCapability::Clipboard, 10),
            Decision::Deny
        );
        policy.set(
            "https://example.com",
            SiteCapability::Clipboard,
            Decision::Allow,
        );
        assert_eq!(
            policy.check("https://example.com", SiteCapability::Clipboard, 20),
            Decision::Allow
        );
        assert_eq!(policy.audit_log().len(), 2);
    }
}
