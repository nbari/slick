//! Tests for the `-V` and `--version` output.

#![allow(clippy::expect_used)]

use std::process::Command;

fn version_output(flag: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_slick"))
        .arg(flag)
        .output()
        .expect("Failed to execute slick");
    assert!(output.status.success(), "{flag} should succeed");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn test_short_version_flag_prints_the_crate_version() {
    assert_eq!(
        version_output("-V"),
        format!("slick {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn test_long_version_flag_prints_the_long_version() {
    assert_eq!(
        version_output("--version"),
        format!("slick {}\n", env!("SLICK_LONG_VERSION"))
    );
}

#[test]
fn test_long_version_starts_with_the_crate_version() {
    let long_version = env!("SLICK_LONG_VERSION");
    let version = env!("CARGO_PKG_VERSION");
    let commit = long_version
        .strip_prefix(version)
        .expect("long version should start with the crate version");
    assert!(
        commit.is_empty() || (commit.starts_with(" (") && commit.ends_with(')')),
        "{long_version:?}"
    );
}
