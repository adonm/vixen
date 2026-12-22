//! Host OS capability implementations (`NetCap`, `FsCap`, `ClockCap`).
//!
//! This is the thin outer boundary that will map to Blood's runtime effect handlers
//! (`with Net.live, Fs.live, Clock.live`). Everything inside `crates/*` stays 100% pure
//! and capability-polymorphic.

#![forbid(unsafe_code)]

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use vixen_cap::{CapError, ClockCap, FsCap, HttpResponse, NetCap, Url};

/// Live HTTPS/HTTP capability backed by `ureq` (pure-Rust `rustls`, zero OpenSSL C deps).
#[derive(Clone, Debug, Default)]
pub struct HostNet;

impl NetCap for HostNet {
    fn get(&self, url: &Url) -> Result<HttpResponse, CapError> {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(15)))
            .max_redirects(5)
            .build();
        let agent: ureq::Agent = config.into();
        let url_str = url.without_fragment();
        let mut response = agent
            .get(&url_str)
            .header("User-Agent", "Vixen/0.1 (Rune; Blood-target)")
            .header(
                "Accept",
                "text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.5",
            )
            .call()
            .map_err(|e| CapError::Network(e.to_string()))?;

        let status = response.status().as_u16();
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("text/html; charset=utf-8")
            .to_owned();

        let body = response
            .body_mut()
            .with_config()
            .limit(4 * 1024 * 1024)
            .read_to_string()
            .map_err(|e| CapError::Network(format!("reading body: {e}")))?;

        Ok(HttpResponse {
            final_url: url.clone(),
            status,
            content_type,
            body,
        })
    }
}

/// Live local-file capability.
#[derive(Clone, Debug, Default)]
pub struct HostFs;

impl FsCap for HostFs {
    fn read_to_string(&self, path: &str) -> Result<String, CapError> {
        std::fs::read_to_string(path).map_err(|e| CapError::Filesystem(format!("{path}: {e}")))
    }
}

/// Live wall-clock capability.
#[derive(Clone, Debug, Default)]
pub struct HostClock;

impl ClockCap for HostClock {
    fn now_ms(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }
}
