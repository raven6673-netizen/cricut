//! Bake the current git commit (and branch) into the binary so the running app can ask GitHub
//! whether newer commits exist on the default branch (the update pill). If git isn't available the
//! values are empty and the update check simply does nothing.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    let git = |args: &[&str]| -> String {
        Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let sha = git(&["rev-parse", "HEAD"]);
    let branch = git(&["rev-parse", "--abbrev-ref", "HEAD"]);
    println!("cargo:rustc-env=MATCRAFT_GIT_SHA={sha}");
    println!("cargo:rustc-env=MATCRAFT_GIT_BRANCH={branch}");
    println!("cargo:rerun-if-changed=build.rs");
    // Rebuild when the checked-out commit changes so the baked SHA stays current. The repo root's
    // .git sits two levels above this crate (cricut/.git, crate is cricut/matcraft/app).
    //
    // Watching `.git/HEAD` alone is not enough: on a normal branch HEAD only holds
    // `ref: refs/heads/<branch>`, whose contents do NOT change when new commits land on that branch
    // (a merge or pull moves the ref it points to, not HEAD itself). So a rebuild after a merge
    // would reuse the stale baked SHA and the app would keep reporting its old commit. Watch HEAD,
    // the loose ref it resolves to, and packed-refs (where the ref may live instead of a loose file).
    let git_dir = PathBuf::from("../../.git");
    let head_path = git_dir.join("HEAD");
    println!("cargo:rerun-if-changed={}", head_path.display());
    println!("cargo:rerun-if-changed={}", git_dir.join("packed-refs").display());
    if let Ok(head) = std::fs::read_to_string(&head_path) {
        if let Some(r) = head.strip_prefix("ref:").map(str::trim) {
            let ref_path = git_dir.join(r);
            // Only watch it when it exists as a loose ref; otherwise it is packed (covered above)
            // and emitting a missing path would force a rebuild on every invocation.
            if ref_path.exists() {
                println!("cargo:rerun-if-changed={}", ref_path.display());
            }
        }
    }
}
