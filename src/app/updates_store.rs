//! Store-channel replacement for the GitHub release checker.
//!
//! Microsoft Store owns package updates, so this channel compiles no release
//! endpoint and no networking code at all.

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)] // The shared outcome handling never receives a value here.
pub(crate) enum UpdateCheckOutcome {
    UpToDate {
        latest_version: String,
    },
    Available {
        latest_version: String,
        release_url: String,
    },
    Failed {
        reason: String,
    },
}

pub(crate) fn request_latest_release_check(_current_version: &str) -> bool {
    false
}

pub(crate) fn cancel_latest_release_check() {}

pub(crate) fn poll_latest_release_check() -> Option<UpdateCheckOutcome> {
    None
}
