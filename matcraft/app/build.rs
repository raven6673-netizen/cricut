//! Bake the current git commit (and branch) into the binary so the running app can ask GitHub
//! whether newer commits exist on the default branch (the update pill). If git isn't available the
//! values are empty and the update check simply does nothing.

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
    // Rebuild when the checked-out commit changes so the baked SHA stays current. The repo root's
    // .git sits two levels above this crate (cricut/.git, crate is cricut/matcraft/app).
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=build.rs");
}
