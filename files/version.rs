//! Static build info for Eventide H3000 Mkii.

pub const BUILD_VERSION: &str  = "v4.6.7";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "336a25ce084e";
pub const BUILD_TIMESTAMP: u64 = 1738060712;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Eventide H3000 Mkii", BUILD_VERSION, BUILD_CHANNEL)
}
