//! Static build info for Ik Multimedia Amplitube X Gear.

pub const BUILD_VERSION: &str  = "v2.5.1";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "0d917974d58c";
pub const BUILD_TIMESTAMP: u64 = 1793932801;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ik Multimedia Amplitube X Gear", BUILD_VERSION, BUILD_CHANNEL)
}
