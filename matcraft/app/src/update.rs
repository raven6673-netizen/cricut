//! "Update available" check for the header pill.
//!
//! The binary is built with the git commit it came from baked in (see `build.rs`). On a background
//! thread we ask GitHub how far the repo's default branch (`main`) is *ahead* of that commit; when it
//! is ahead by one or more commits, the header shows a pill the user can click to open the GitHub
//! compare page. No user data is sent — just a public, unauthenticated API request with a generic
//! User-Agent. A failed check (offline, rate-limited, unknown commit) simply shows no pill.

use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

/// `owner/repo` the update check runs against.
const REPO: &str = "raven6673-netizen/cricut";
/// The branch treated as the source of releases/updates.
const BRANCH: &str = "main";
/// How often to re-check while the app is open.
const RECHECK_EVERY: Duration = Duration::from_secs(30 * 60);

/// The commit this binary was built from, baked in by `build.rs` (empty if git was unavailable).
pub fn build_sha() -> &'static str {
    option_env!("MATCRAFT_GIT_SHA").unwrap_or("")
}

/// The branch this binary was built from (for display only).
pub fn build_branch() -> &'static str {
    option_env!("MATCRAFT_GIT_BRANCH").unwrap_or("")
}

/// What a successful check found.
#[derive(Clone)]
pub struct UpdateInfo {
    /// How many commits `main` is ahead of this build (0 means up to date).
    pub ahead_by: u32,
    /// The GitHub compare page to open.
    pub url: String,
}

/// Runs the periodic check and holds the latest result for the UI.
pub struct UpdateCheck {
    rx: Receiver<UpdateInfo>,
    tx: Sender<UpdateInfo>,
    next: Instant,
    info: Option<UpdateInfo>,
}

impl UpdateCheck {
    /// Start the first check immediately (unless there's no baked commit to compare against).
    pub fn start() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let me = Self { rx, tx, next: Instant::now() + RECHECK_EVERY, info: None };
        me.spawn();
        me
    }

    fn spawn(&self) {
        if build_sha().is_empty() {
            return;
        }
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            if let Some(info) = fetch() {
                let _ = tx.send(info);
            }
        });
    }

    /// Call each frame: drain any finished check and start a new one when it's time.
    pub fn poll(&mut self) {
        while let Ok(info) = self.rx.try_recv() {
            self.info = Some(info);
        }
        if Instant::now() >= self.next {
            self.next = Instant::now() + RECHECK_EVERY;
            self.spawn();
        }
    }

    /// The pending update, if `main` is ahead of this build.
    pub fn available(&self) -> Option<&UpdateInfo> {
        self.info.as_ref().filter(|i| i.ahead_by > 0)
    }
}

/// Ask GitHub how far `main` is ahead of the baked commit. `compare/{base}...{head}` reports
/// `ahead_by` = commits in `head` (main) that aren't in `base` (this build).
fn fetch() -> Option<UpdateInfo> {
    let sha = build_sha();
    if sha.is_empty() {
        return None;
    }
    let api = format!("https://api.github.com/repos/{REPO}/compare/{sha}...{BRANCH}");
    let resp = ureq::get(&api)
        .set("User-Agent", "MatCraft-UpdateCheck")
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(10))
        .call()
        .ok()?;
    let v: serde_json::Value = resp.into_json().ok()?;
    let ahead_by = v.get("ahead_by").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
    let url = v
        .get("html_url")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("https://github.com/{REPO}/compare/{sha}...{BRANCH}"));
    Some(UpdateInfo { ahead_by, url })
}
