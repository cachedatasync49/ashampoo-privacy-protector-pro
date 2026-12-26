//! Static build info for Ashampoo Privacy Protector Pro.

pub const BUILD_VERSION: &str  = "v1.7.18";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "74a76c8f80ee";
pub const BUILD_TIMESTAMP: u64 = 1773743861;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ashampoo Privacy Protector Pro", BUILD_VERSION, BUILD_CHANNEL)
}
