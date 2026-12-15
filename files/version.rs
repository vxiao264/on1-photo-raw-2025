//! Static build info for On1 Photo Raw 2025.

pub const BUILD_VERSION: &str  = "v3.1.22";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "d23316224714";
pub const BUILD_TIMESTAMP: u64 = 1788420001;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "On1 Photo Raw 2025", BUILD_VERSION, BUILD_CHANNEL)
}
