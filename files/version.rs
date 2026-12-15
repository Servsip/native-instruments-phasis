//! Static build info for Native Instruments Phasis.

pub const BUILD_VERSION: &str  = "v4.8.18";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "a34ee4cef4bc";
pub const BUILD_TIMESTAMP: u64 = 1752398466;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Native Instruments Phasis", BUILD_VERSION, BUILD_CHANNEL)
}
