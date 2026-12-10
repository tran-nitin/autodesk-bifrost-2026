//! Static build info for Autodesk Bifrost 2026.

pub const BUILD_VERSION: &str  = "v2.7.16";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "918910cbd7ca";
pub const BUILD_TIMESTAMP: u64 = 1735517184;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Autodesk Bifrost 2026", BUILD_VERSION, BUILD_CHANNEL)
}
