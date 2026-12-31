// build.rs

use std::{env, process::Command};

// Output of a command, or None if it fails, such as git in a source archive.
fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd)
        .args(args)
        .env("TZ", "UTC")
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?.trim().to_owned();
    (out.status.success() && !text.is_empty()).then_some(text)
}

fn main() {
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let commit_time = [
        "log",
        "-1",
        "--no-show-signature",
        "--format=%cd",
        "--date=format-local:%Y-%m-%dT%H:%M:%SZ",
    ];
    for (name, value) in [
        (
            "GIT_BRANCH",
            run("git", &["rev-parse", "--abbrev-ref", "HEAD"]),
        ),
        ("GIT_COMMIT", run("git", &["rev-parse", "HEAD"])),
        ("SOURCE_TIMESTAMP", run("git", &commit_time)),
        ("RUSTC_VERSION", run(&rustc, &["--version"])),
    ] {
        println!(
            "cargo::rustc-env={name}={}",
            value.as_deref().unwrap_or("unknown")
        );
    }

    // Rerun after commits and branch switches. Without git there is nothing to watch.
    if let Some(log) = run("git", &["rev-parse", "--git-path", "logs/HEAD"]) {
        println!("cargo::rerun-if-changed={log}");
    }
}
// EOF
