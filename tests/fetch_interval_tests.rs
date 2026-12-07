//! The background `git fetch` is throttled per repository.
#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod common;

use serde_json::Value;
use slick::git::{fetch_is_due, fetch_status_ttl};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tempfile::TempDir;

#[test]
fn test_fetch_is_due_without_a_usable_stamp() {
    assert!(fetch_is_due(None, 1_000, 60));
    assert!(fetch_is_due(Some(""), 1_000, 60));
    assert!(fetch_is_due(Some("not-a-number"), 1_000, 60));
}

#[test]
fn test_fetch_is_due_respects_the_interval_boundary() {
    assert!(!fetch_is_due(Some("1000"), 1_000, 60));
    assert!(!fetch_is_due(Some("1000\n"), 1_059, 60));
    assert!(fetch_is_due(Some("1000"), 1_060, 60));
}

#[test]
fn test_fetch_is_due_when_interval_is_zero() {
    assert!(fetch_is_due(Some("1000"), 1_000, 0));
}

#[test]
fn test_fetch_is_due_when_stamp_is_in_the_future() {
    assert!(fetch_is_due(Some("2000"), 1_000, 60));
}

#[test]
fn test_fetch_status_outlives_the_fetch_interval() {
    assert_eq!(fetch_status_ttl(0), 300);
    assert_eq!(fetch_status_ttl(60), 300);
    assert_eq!(fetch_status_ttl(240), 300);
    assert_eq!(fetch_status_ttl(600), 660);
    assert_eq!(fetch_status_ttl(u64::MAX), u64::MAX);
}

struct Fixture {
    _dir: TempDir,
    root: PathBuf,
    work: PathBuf,
    cache: PathBuf,
    bin: PathBuf,
    log: PathBuf,
}

/// Writes a fake `git` that records every invocation, then runs `tail`.
fn write_fake_git(fixture: &Fixture, tail: &str) {
    let fake_git = fixture.bin.join("git");
    fs::write(
        &fake_git,
        format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\n{tail}\n",
            fixture.log.display()
        ),
    )
    .expect("write fake git");
    fs::set_permissions(&fake_git, fs::Permissions::from_mode(0o755)).expect("chmod fake git");
}

/// A repository plus a fake, always-succeeding `git` on PATH.
fn fixture() -> Fixture {
    let dir = TempDir::new().expect("tempdir");
    let root = dir.path().to_path_buf();
    let fixture = Fixture {
        work: root.join("work"),
        cache: root.join("cache"),
        bin: root.join("bin"),
        log: root.join("git.log"),
        root,
        _dir: dir,
    };
    fs::create_dir_all(&fixture.work).expect("work dir");
    fs::create_dir_all(&fixture.bin).expect("bin dir");
    git2::Repository::init(&fixture.work).expect("init repo");
    // A coverage run makes every `slick` process drop a profile file in its
    // working directory; keep those out of the repository's status.
    fs::write(fixture.work.join(".git/info/exclude"), "*.profraw\n").expect("write exclude");
    write_fake_git(&fixture, "exit 0");
    fixture
}

/// Runs `slick precmd` in `dir` and returns every emitted JSON phase.
fn run_precmd_in(fixture: &Fixture, dir: &Path, envs: &[(&str, &str)]) -> Vec<Value> {
    let path = format!(
        "{}:{}",
        fixture.bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut command = common::slick_command();
    command
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0");
    command
        .arg("precmd")
        .current_dir(dir)
        .env("PATH", path)
        .env("SLICK_TEST_AUTH_CACHE_DIR", &fixture.cache)
        // Generous so a short inherited timeout cannot kill the fake git early.
        .env("SLICK_PROMPT_GIT_FETCH_TIMEOUT", "60")
        .env_remove("SLICK_PROMPT_GIT_FETCH")
        .env_remove("SLICK_PROMPT_GIT_FETCH_INTERVAL");
    for (key, value) in envs {
        command.env(key, value);
    }
    let output = command.output().expect("slick precmd should run");
    assert!(output.status.success(), "slick precmd should succeed");

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            serde_json::from_str(line).unwrap_or_else(|error| panic!("bad JSON {line}: {error}"))
        })
        .collect()
}

fn run_precmd(fixture: &Fixture, envs: &[(&str, &str)]) -> Vec<Value> {
    run_precmd_in(fixture, &fixture.work, envs)
}

fn fetch_count(log: &Path) -> usize {
    fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .filter(|line| line.contains("fetch"))
        .count()
}

/// The `fetch_*` stamp files slick wrote into the fixture's cache.
fn stamp_files(fixture: &Fixture) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(fixture.cache.join("slick")) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("fetch_"))
        })
        .collect()
}

fn only_stamp(fixture: &Fixture) -> PathBuf {
    let stamps = stamp_files(fixture);
    assert_eq!(stamps.len(), 1, "expected one stamp, got {stamps:?}");
    stamps[0].clone()
}

#[test]
fn test_fetch_respects_configured_ssh_transport() {
    let fixture = fixture();
    let repo = git2::Repository::open(&fixture.work).unwrap();
    repo.remote("origin", "ssh://127.0.0.1:1/repo").unwrap();
    let transport = fixture.bin.join("ssh-transport");
    fs::write(
        &transport,
        "#!/bin/sh\nprintf '%s' \"$TRANSPORT_SOURCE\" > \"$TRANSPORT_LOG\"\nexit 1\n",
    )
    .unwrap();
    fs::set_permissions(&transport, fs::Permissions::from_mode(0o755)).unwrap();
    repo.config()
        .unwrap()
        .set_str("core.sshCommand", transport.to_str().unwrap())
        .unwrap();
    for source in ["config", "environment"] {
        let mut command = common::slick_command();
        command
            .arg("precmd")
            .current_dir(&fixture.work)
            .env_remove("GIT_SSH_COMMAND")
            .env_remove("GIT_SSH")
            .env("SLICK_PROMPT_GIT_FETCH_INTERVAL", "0")
            .env("SLICK_TEST_AUTH_CACHE_DIR", &fixture.cache)
            .env("TRANSPORT_SOURCE", source)
            .env("TRANSPORT_LOG", &fixture.log);
        if source == "environment" {
            repo.config().unwrap().remove("core.sshCommand").unwrap();
            command.env("GIT_SSH_COMMAND", &transport);
        }
        assert!(command.output().unwrap().status.success());
        assert_eq!(fs::read_to_string(&fixture.log).unwrap_or_default(), source);
    }
}

#[test]
fn test_concurrent_fetch_claim_is_skipped() {
    let fixture = fixture();
    run_precmd(&fixture, &[]);
    let stamp = fs::File::create(only_stamp(&fixture)).unwrap();
    stamp.lock().unwrap(); // Another shell is recording its claim.
    run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 1);
    drop(stamp);
    run_precmd(&fixture, &[]);
    assert_eq!(
        fetch_count(&fixture.log),
        2,
        "empty stamp recovers after the owner exits"
    );
}

#[test]
fn test_second_prompt_within_the_interval_does_not_fetch() {
    let fixture = fixture();

    run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 1, "first prompt fetches");

    run_precmd(&fixture, &[]);
    run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 1, "default interval throttles");
}

#[test]
fn test_interval_zero_fetches_on_every_prompt() {
    let fixture = fixture();

    for _ in 0..3 {
        run_precmd(&fixture, &[("SLICK_PROMPT_GIT_FETCH_INTERVAL", "0")]);
    }
    assert_eq!(fetch_count(&fixture.log), 3);
}

#[test]
fn test_stale_stamp_fetches_again_and_is_renewed() {
    let fixture = fixture();

    run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 1);

    let stamp = only_stamp(&fixture);
    fs::write(&stamp, "1").expect("age stamp");

    run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 2, "stale stamp fetches again");
    assert_ne!(fs::read_to_string(&stamp).unwrap().trim(), "1");

    run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 2, "renewed stamp throttles");
}

#[test]
fn test_corrupt_or_future_stamp_cannot_silence_fetching() {
    let fixture = fixture();
    run_precmd(&fixture, &[]);
    let stamp = only_stamp(&fixture);

    for (index, garbage) in ["", "garbage", "-5", "99999999999999999999"]
        .into_iter()
        .enumerate()
    {
        fs::write(&stamp, garbage).expect("corrupt stamp");
        run_precmd(&fixture, &[]);
        assert_eq!(
            fetch_count(&fixture.log),
            index + 2,
            "stamp {garbage:?} must not block fetching"
        );
        let renewed = fs::read_to_string(&stamp).unwrap();
        assert!(
            renewed.trim().parse::<u64>().is_ok_and(|value| value > 1),
            "stamp should be rewritten, got {renewed:?}"
        );
    }

    // A stamp far in the future (clock moved back) is also treated as due.
    fs::write(&stamp, (u64::MAX / 2).to_string()).expect("future stamp");
    run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 6);
}

#[test]
fn test_invalid_interval_falls_back_to_the_default() {
    for value in ["abc", "-1", "1.5", ""] {
        let fixture = fixture();
        let envs = [("SLICK_PROMPT_GIT_FETCH_INTERVAL", value)];

        run_precmd(&fixture, &envs);
        run_precmd(&fixture, &envs);
        assert_eq!(
            fetch_count(&fixture.log),
            1,
            "interval {value:?} should behave like the 60s default"
        );
    }
}

#[test]
fn test_custom_interval_is_honoured() {
    let fixture = fixture();
    let envs = [("SLICK_PROMPT_GIT_FETCH_INTERVAL", "3600")];

    run_precmd(&fixture, &envs);
    let stamp = only_stamp(&fixture);
    let started: u64 = fs::read_to_string(&stamp).unwrap().trim().parse().unwrap();

    // 61 seconds old: due under the default, still fresh under one hour.
    fs::write(&stamp, (started - 61).to_string()).expect("age stamp");
    run_precmd(&fixture, &envs);
    assert_eq!(fetch_count(&fixture.log), 1, "one-hour interval throttles");

    run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 2, "default interval is due");
}

#[test]
fn test_fetch_disabled_never_fetches_or_stamps() {
    for value in ["0", "false", "no", "off"] {
        let fixture = fixture();

        run_precmd(&fixture, &[("SLICK_PROMPT_GIT_FETCH", value)]);
        assert_eq!(fetch_count(&fixture.log), 0, "GIT_FETCH={value}");
        assert_eq!(stamp_files(&fixture).len(), 0, "GIT_FETCH={value}");
    }
}

#[test]
fn test_disabled_fetch_does_not_consume_the_slot() {
    let fixture = fixture();

    run_precmd(&fixture, &[("SLICK_PROMPT_GIT_FETCH", "0")]);
    run_precmd(&fixture, &[]);
    assert_eq!(
        fetch_count(&fixture.log),
        1,
        "re-enabling fetch must fetch at once"
    );
}

#[test]
fn test_subdirectories_share_the_repository_stamp() {
    let fixture = fixture();
    let nested = fixture.work.join("a").join("b");
    fs::create_dir_all(&nested).expect("nested dir");

    run_precmd(&fixture, &[]);
    run_precmd_in(&fixture, &nested, &[]);

    assert_eq!(fetch_count(&fixture.log), 1, "same repo, one fetch");
    assert_eq!(stamp_files(&fixture).len(), 1);
}

#[test]
fn test_colliding_repository_names_have_separate_fetch_caches() {
    let fixture = fixture();
    // These sibling names collided with the previous cache key.
    let first = fixture.root.join("Aa");
    let second = fixture.root.join("BB");
    git2::Repository::init(&first).unwrap();
    git2::Repository::init(&second).unwrap();

    write_fake_git(
        &fixture,
        "echo 'Permission denied (publickey).' >&2\nexit 128",
    );
    let failed = run_precmd_in(&fixture, &first, &[]);
    assert_eq!(failed.last().unwrap()["auth_failed"], true);

    write_fake_git(&fixture, "exit 0");
    let healthy = run_precmd_in(&fixture, &second, &[]);
    assert!(healthy.iter().all(|phase| phase["auth_failed"] == false));
    assert_eq!(fetch_count(&fixture.log), 2);
}

#[test]
fn test_each_repository_is_throttled_independently() {
    let fixture = fixture();
    let second = fixture.root.join("second");
    fs::create_dir_all(&second).expect("second dir");
    git2::Repository::init(&second).expect("init second repo");

    run_precmd(&fixture, &[]);
    run_precmd_in(&fixture, &second, &[]);
    assert_eq!(
        fetch_count(&fixture.log),
        2,
        "entering another repo fetches"
    );
    assert_eq!(stamp_files(&fixture).len(), 2);

    run_precmd(&fixture, &[]);
    run_precmd_in(&fixture, &second, &[]);
    assert_eq!(fetch_count(&fixture.log), 2, "both are now throttled");
}

#[test]
fn test_outside_a_repository_nothing_is_fetched_or_stamped() {
    let fixture = fixture();
    let plain = fixture.root.join("plain");
    fs::create_dir_all(&plain).expect("plain dir");

    let phases = run_precmd_in(&fixture, &plain, &[]);

    assert_eq!(phases.len(), 1, "one empty payload outside a repo");
    assert_eq!(phases[0]["branch"], "");
    assert_eq!(fetch_count(&fixture.log), 0);
    assert_eq!(stamp_files(&fixture).len(), 0);
}

/// A throttled prompt must still report branch and working-tree status.
#[test]
fn test_throttled_prompt_still_reports_local_git_state() {
    let fixture = fixture();
    fs::write(fixture.work.join("new.txt"), "x\n").expect("untracked file");

    let fetched = run_precmd(&fixture, &[]);
    let throttled = run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 1);

    for phases in [&fetched, &throttled] {
        let last = phases.last().expect("at least one phase");
        assert_ne!(last["branch"], "", "branch is reported");
        assert_eq!(last["status"], "?? 1", "status is reported");
    }
    assert_eq!(
        fetched.last(),
        throttled.last(),
        "throttling must not change the payload when nothing moved"
    );
}

/// The auth warning comes from the cached outcome, so it must survive the
/// prompts that skip their fetch.
#[test]
fn test_auth_failure_marker_survives_throttled_prompts() {
    let fixture = fixture();
    write_fake_git(
        &fixture,
        "echo 'Permission denied (publickey).' >&2\nexit 128",
    );

    run_precmd(&fixture, &[]);
    let throttled = run_precmd(&fixture, &[]);

    assert_eq!(fetch_count(&fixture.log), 1);
    assert_eq!(throttled[0]["auth_failed"], true, "{throttled:?}");
    assert_eq!(throttled[0]["fetch_failed"], false);
}

#[test]
fn test_offline_marker_survives_throttled_prompts() {
    let fixture = fixture();
    write_fake_git(
        &fixture,
        "echo 'Could not resolve hostname example.invalid' >&2\nexit 128",
    );

    run_precmd(&fixture, &[]);
    let throttled = run_precmd(&fixture, &[]);

    assert_eq!(fetch_count(&fixture.log), 1);
    assert_eq!(throttled[0]["fetch_failed"], true, "{throttled:?}");
    assert_eq!(throttled[0]["auth_failed"], false);
}

/// A failing fetch is retried once the interval passes, and a later success
/// clears the warning.
#[test]
fn test_failed_fetch_is_retried_after_the_interval_and_clears() {
    let fixture = fixture();
    write_fake_git(
        &fixture,
        "echo 'Permission denied (publickey).' >&2\nexit 128",
    );
    run_precmd(&fixture, &[]);

    write_fake_git(&fixture, "exit 0");
    fs::write(only_stamp(&fixture), "1").expect("age stamp");
    run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 2, "retried after the interval");

    let after = run_precmd(&fixture, &[]);
    assert_eq!(fetch_count(&fixture.log), 2);
    assert_eq!(after[0]["auth_failed"], false, "{after:?}");
}

fn real_git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=slick test"])
        .args(["-c", "user.email=test@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(["-c", "init.defaultBranch=main"])
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .unwrap_or_else(|error| panic!("failed to run git {args:?}: {error}"));
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn real_git_is_available() -> bool {
    Command::new("git")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn remote_of(phase: &Value) -> Vec<String> {
    phase["remote"]
        .as_array()
        .expect("remote should be an array")
        .iter()
        .map(|entry| entry.as_str().unwrap_or_default().to_string())
        .collect()
}

/// End to end against a real remote: a throttled prompt does not see new
/// upstream commits, the next due fetch does, and commits fetched by hand
/// show up at once because ahead/behind is always read from disk.
#[test]
fn test_throttle_against_a_real_remote() {
    if !real_git_is_available() {
        return;
    }

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let work = root.join("work");
    let other = root.join("other");
    let cache = root.join("cache");

    real_git(root, &["init", "--quiet", "--bare", "remote.git"]);
    real_git(root, &["init", "--quiet", "work"]);
    fs::write(work.join("a.txt"), "a\n").unwrap();
    real_git(&work, &["add", "a.txt"]);
    real_git(&work, &["commit", "--quiet", "-m", "initial"]);
    real_git(&work, &["remote", "add", "origin", "../remote.git"]);
    real_git(
        &work,
        &["push", "--quiet", "-u", "origin", "HEAD:refs/heads/main"],
    );
    real_git(root, &["clone", "--quiet", "remote.git", "other"]);

    let push_upstream_commit = |message: &str| {
        fs::write(other.join("a.txt"), format!("{message}\n")).unwrap();
        real_git(&other, &["commit", "--quiet", "-am", message]);
        real_git(&other, &["push", "--quiet"]);
    };
    let precmd = |interval: &str| -> Vec<String> {
        let output = common::slick_command()
            .env("SLICK_PROMPT_AGENT", "0")
            .env("SLICK_PROMPT_PLAIN", "0")
            .arg("precmd")
            .current_dir(&work)
            .env("SLICK_PROMPT_GIT_REMOTE_AHEAD", "A")
            .env("SLICK_PROMPT_GIT_REMOTE_BEHIND", "B")
            .env("SLICK_PROMPT_GIT_FETCH", "1")
            .env("SLICK_PROMPT_GIT_FETCH_TIMEOUT", "60")
            .env("SLICK_PROMPT_GIT_FETCH_INTERVAL", interval)
            .env("SLICK_TEST_AUTH_CACHE_DIR", &cache)
            .output()
            .expect("slick precmd should run");
        assert!(output.status.success());
        let last = String::from_utf8_lossy(&output.stdout)
            .lines()
            .rfind(|line| !line.trim().is_empty())
            .map(str::to_owned)
            .expect("at least one phase");
        remote_of(&serde_json::from_str(&last).expect("valid JSON"))
    };

    // First prompt fetches and is up to date.
    assert_eq!(precmd("3600"), Vec::<String>::new());

    // Upstream moves; a throttled prompt must not notice.
    push_upstream_commit("remote-1");
    assert_eq!(
        precmd("3600"),
        Vec::<String>::new(),
        "throttled prompt stays stale"
    );

    // A manual fetch is picked up without slick fetching again.
    real_git(&work, &["fetch", "--quiet"]);
    assert_eq!(precmd("3600"), vec!["B1".to_string()]);

    // Once due again (interval 0), slick's own fetch finds the next commit.
    push_upstream_commit("remote-2");
    assert_eq!(precmd("0"), vec!["B2".to_string()]);
}
