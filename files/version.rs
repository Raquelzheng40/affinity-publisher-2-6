//! Static build info for Affinity Publisher 2 6.

pub const BUILD_VERSION: &str  = "v3.3.3";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "86fdb75b5fea";
pub const BUILD_TIMESTAMP: u64 = 1723696136;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Affinity Publisher 2 6", BUILD_VERSION, BUILD_CHANNEL)
}
