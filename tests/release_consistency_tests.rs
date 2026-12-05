//! Release hygiene: the changelog, the manifest and the documented settings agree.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::{fs, path::Path, process::Command};

fn read(relative: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative))
        .unwrap_or_else(|error| panic!("cannot read {relative}: {error}"))
}

#[test]
fn test_changelog_top_entry_matches_the_crate_version() {
    let changelog = read("CHANGELOG.md");
    let heading = changelog
        .lines()
        .find(|line| line.starts_with("## "))
        .expect("CHANGELOG.md has a release heading");
    let version = heading
        .trim_start_matches("## ")
        .split_whitespace()
        .next()
        .unwrap_or_default();

    assert_eq!(
        version,
        env!("CARGO_PKG_VERSION"),
        "top CHANGELOG entry ({heading}) must match Cargo.toml"
    );
}

#[test]
fn test_binary_reports_the_crate_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_slick"))
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .arg("--version")
        .output()
        .expect("slick --version should run");

    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("slick {}", env!("CARGO_PKG_VERSION"))
    );
}

/// Every place that lists the settings must mention the fetch settings.
#[test]
fn test_fetch_settings_are_documented_everywhere() {
    let help = Command::new(env!("CARGO_BIN_EXE_slick"))
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .args(["prompt", "--help"])
        .output()
        .expect("slick prompt --help should run");
    let help = String::from_utf8_lossy(&help.stdout).into_owned();

    for (name, text) in [
        ("slick prompt --help", help),
        ("README.md", read("README.md")),
        ("envrc", read("envrc")),
    ] {
        for setting in [
            "SLICK_PROMPT_GIT_FETCH=",
            "SLICK_PROMPT_GIT_FETCH_INTERVAL=60",
            "SLICK_PROMPT_GIT_FETCH_TIMEOUT=5",
        ] {
            assert!(text.contains(setting), "{name} does not mention {setting}");
        }
    }
}

#[test]
fn test_fetch_interval_default_is_sixty_seconds() {
    assert_eq!(slick::git::DEFAULT_FETCH_INTERVAL_SECS, 60);
}
