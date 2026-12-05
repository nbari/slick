//! Release hygiene: the changelog, the manifest and the documented settings agree.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::{fs, path::Path, process::Command};

fn read(relative: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative))
        .unwrap_or_else(|error| panic!("cannot read {relative}: {error}"))
}

#[test]
fn test_changelog_top_entry_matches_the_crate_version() {
    // Notes for the next release collect under `## Unreleased`; `just bump`
    // turns that heading into the new version. Below it, or at the top when
    // there is nothing pending, sits the entry for the current version.
    let changelog = read("CHANGELOG.md");
    let heading = changelog
        .lines()
        .filter(|line| line.starts_with("## "))
        .find(|line| *line != "## Unreleased")
        .expect("CHANGELOG.md has a release heading");
    let version = heading
        .trim_start_matches("## ")
        .split_whitespace()
        .next()
        .unwrap_or_default();

    assert_eq!(
        version,
        env!("CARGO_PKG_VERSION"),
        "newest released CHANGELOG entry ({heading}) must match Cargo.toml"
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

fn changelog_script(directory: &Path, args: &[&str]) -> std::process::Output {
    Command::new("bash")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/scripts/changelog.sh"))
        .args(args)
        .current_dir(directory)
        .output()
        .expect("changelog.sh should run")
}

fn changelog_repo(contents: &str) -> tempfile::TempDir {
    let directory = tempfile::tempdir().expect("temporary directory");
    let status = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(directory.path())
        .status()
        .expect("git init should run");
    assert!(status.success());
    fs::write(directory.path().join("CHANGELOG.md"), contents).expect("write changelog");
    directory
}

/// `just bump` relies on this to keep the changelog and the manifest in step.
#[test]
fn test_bump_dates_the_unreleased_section() {
    let repo = changelog_repo(
        "## Unreleased\n\n### Added\n- New thing.\n\n## 1.2.3 (2026-01-01)\n\n- Old.\n",
    );
    assert!(
        changelog_script(repo.path(), &["release", "1.3.0"])
            .status
            .success()
    );

    let changelog = fs::read_to_string(repo.path().join("CHANGELOG.md")).expect("read changelog");
    assert!(!changelog.contains("Unreleased"), "{changelog}");
    assert!(changelog.starts_with("## 1.3.0 ("), "{changelog}");
    assert!(
        changelog.contains("- New thing.\n\n## 1.2.3 (2026-01-01)"),
        "{changelog}"
    );

    let notes = changelog_script(repo.path(), &["notes", "1.3.0"]);
    assert!(notes.status.success());
    assert_eq!(
        String::from_utf8_lossy(&notes.stdout),
        "### Added\n- New thing.\n"
    );
}

#[test]
fn test_bump_without_pending_notes_records_the_dependency_refresh() {
    let repo = changelog_repo("## 1.2.3 (2026-01-01)\n\n- Old.\n");
    assert!(
        changelog_script(repo.path(), &["release", "1.2.4"])
            .status
            .success()
    );

    let changelog = fs::read_to_string(repo.path().join("CHANGELOG.md")).expect("read changelog");
    assert!(changelog.starts_with("## 1.2.4 ("), "{changelog}");
    assert!(
        changelog.contains("- Updated dependencies.\n\n## 1.2.3 (2026-01-01)"),
        "{changelog}"
    );
}

#[test]
fn test_changelog_script_refuses_duplicates_and_missing_notes() {
    let repo = changelog_repo("## Unreleased\n\n- Pending.\n\n## 1.2.3 (2026-01-01)\n\n- Old.\n");
    // The version already has a section.
    assert!(
        !changelog_script(repo.path(), &["release", "1.2.3"])
            .status
            .success()
    );
    // A release without notes is refused, as is anything but X.Y.Z.
    assert!(
        !changelog_script(repo.path(), &["notes", "9.9.9"])
            .status
            .success()
    );
    assert!(
        !changelog_script(repo.path(), &["notes", "1.2"])
            .status
            .success()
    );

    let unchanged = fs::read_to_string(repo.path().join("CHANGELOG.md")).expect("read changelog");
    assert!(unchanged.starts_with("## Unreleased"), "{unchanged}");
}

/// The release workflow refuses a file set that differs from this list, so it
/// must stay in step with the build matrix.
#[test]
fn test_release_workflow_expects_exactly_the_built_targets() {
    let release = read(".github/workflows/release.yml");
    let build = read(".github/workflows/build.yml");
    for target in ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"] {
        assert!(
            release.contains(&format!("target: {target}")),
            "release matrix lacks {target}"
        );
        assert!(
            build.contains(&format!("target: {target}")),
            "CI matrix lacks {target}"
        );
    }
    assert!(
        release.contains("for target in x86_64-unknown-linux-musl aarch64-unknown-linux-musl; do")
    );
    assert!(build.contains("name: CI OK"));
    assert!(read(".justfile").contains("import '.justfiles/release.just'"));
}
