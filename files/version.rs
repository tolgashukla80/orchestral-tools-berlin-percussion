//! Static build info for Orchestral Tools Berlin Percussion.

pub const BUILD_VERSION: &str  = "v2.8.24";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "a9d0546a9d45";
pub const BUILD_TIMESTAMP: u64 = 1764130964;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Orchestral Tools Berlin Percussion", BUILD_VERSION, BUILD_CHANNEL)
}
