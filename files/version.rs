//! Static build info for Ansys Twin Builder 2024 R2.

pub const BUILD_VERSION: &str  = "v3.6.5";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "daa641370e44";
pub const BUILD_TIMESTAMP: u64 = 1769211070;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ansys Twin Builder 2024 R2", BUILD_VERSION, BUILD_CHANNEL)
}
