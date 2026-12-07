// src/git.rs
use crate::get_env; // Assuming get_env is in lib.rs or another common module
use git2::{DiffOptions, Error, ErrorCode, Repository, Status, StatusOptions, StatusShow};
use serde::{Deserialize, Serialize};
use std::{
    env,
    fmt::Write as _,
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

/// Returns the current Unix timestamp (seconds since `UNIX_EPOCH`).
///
/// Returns 0 if the system time is somehow before `UNIX_EPOCH` (an extremely rare occurrence).
#[must_use]
pub fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Constants representing various Git actions or states.
/// These are used to provide short, descriptive labels for the current Git operation.
pub const ACTION_REBASE: &str = "rebase";
pub const ACTION_AM: &str = "am";
pub const ACTION_AM_REBASE: &str = "am/rebase";
pub const ACTION_REBASE_I: &str = "rebase-i";
pub const ACTION_REBASE_M: &str = "rebase-m";
pub const ACTION_MERGE: &str = "merge";
pub const ACTION_BISECT: &str = "bisect";
pub const ACTION_CHERRY_SEQ: &str = "cherry-seq";
pub const ACTION_CHERRY: &str = "cherry";
pub const ACTION_CHERRY_OR_REVERT: &str = "cherry-or-revert";
pub const NO_BRANCH: &str = "(no branch)";

#[derive(Default)]
struct StatusCounts {
    conflicted: u32,
    added_modified: u32,
    modified_modified: u32,
    modified: u32,
    deleted: u32,
    renamed: u32,
    typechanged: u32,
    added: u32,
    untracked: u32,
    ignored: u32,
    fallback: u32,
}

impl StatusCounts {
    const fn increment(&mut self, status: Status) {
        if status.contains(Status::CONFLICTED) {
            self.conflicted += 1;
        } else if status.contains(Status::INDEX_RENAMED) || status.contains(Status::WT_RENAMED) {
            self.renamed += 1;
        } else if status.contains(Status::INDEX_NEW) && status.contains(Status::WT_MODIFIED) {
            self.added_modified += 1;
        } else if status.contains(Status::INDEX_MODIFIED) && status.contains(Status::WT_MODIFIED) {
            self.modified_modified += 1;
        } else if status.contains(Status::INDEX_MODIFIED) || status.contains(Status::WT_MODIFIED) {
            self.modified += 1;
        } else if status.contains(Status::INDEX_DELETED) || status.contains(Status::WT_DELETED) {
            self.deleted += 1;
        } else if status.contains(Status::INDEX_TYPECHANGE)
            || status.contains(Status::WT_TYPECHANGE)
        {
            self.typechanged += 1;
        } else if status.contains(Status::INDEX_NEW) {
            self.added += 1;
        } else if status.contains(Status::WT_NEW) {
            self.untracked += 1;
        } else if status.contains(Status::IGNORED) {
            self.ignored += 1;
        } else {
            self.fallback += 1;
        }
    }
}

/// Represents the collected Git information for rendering the prompt.
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct Prompt {
    /// The current Git action (e.g., "rebase", "merge", "am/rebase").
    pub action: String,
    /// The current branch name, or "HEAD" for a detached checkout.
    pub branch: String,
    /// Abbreviated commit ID when HEAD points directly to a commit.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detached_commit: String,
    /// Information about remote tracking branches (e.g., "⇡1", "⇣2").
    pub remote: Vec<String>,
    /// True if there are staged changes.
    pub staged: bool,
    /// A summary of the repository's status (e.g., "M 1", "?? 2").
    pub status: String,
    /// The Git user name from the repository configuration.
    pub u_name: String,
    /// True if the last `git fetch` resulted in an authentication failure.
    pub auth_failed: bool,
    /// True if the last `git fetch` failed to reach the remote (network/DNS/host error).
    #[serde(default)]
    pub fetch_failed: bool,
    /// Number of stash entries.
    #[serde(default)]
    pub stash: usize,
    /// Registered linked worktrees, excluding the main checkout.
    #[serde(default)]
    pub linked_worktrees: usize,
}

/// Outcome of the most recent `git fetch`, as persisted in the cache file.
#[derive(Debug, Default, Eq, PartialEq, Clone, Copy)]
pub enum FetchStatus {
    /// The remote was reachable and authentication succeeded.
    #[default]
    Ok,
    /// The remote rejected our credentials.
    AuthFailed,
    /// The remote could not be reached at all (DNS, network, host or generic failure).
    Unreachable,
}

impl FetchStatus {
    /// The value persisted in the cache file for this status.
    #[must_use]
    pub const fn as_cache_value(self) -> &'static str {
        match self {
            Self::Ok => "0",
            Self::AuthFailed => "1",
            Self::Unreachable => "2",
        }
    }

    /// Parses a status previously written by [`Self::as_cache_value`].
    ///
    /// Unknown values are treated as [`Self::Ok`] so a corrupt cache never
    /// surfaces a phantom error in the prompt.
    #[must_use]
    pub fn from_cache_value(value: &str) -> Self {
        match value.trim() {
            "1" => Self::AuthFailed,
            "2" => Self::Unreachable,
            _ => Self::Ok,
        }
    }
}

/// Builds a `Prompt` struct containing fast/synchronous local Git information.
///
/// This function gathers information that does not require slow operations like network access
/// or extensive filesystem traversal (e.g., `git status`).
///
/// The collected information includes:
/// - Current branch name (`branch`)
/// - Git user name (`u_name`)
/// - Cached authentication status (`auth_failed`)
/// - Remote ahead/behind status (`remote`) based on local graph traversal
/// - Current Git action (`action`)
/// - Presence of staged changes (`staged`)
///
/// # Arguments
///
/// * `repo` - A reference to the `git2::Repository` object.
///
/// # Returns
///
/// A `Prompt` struct populated with available fast Git information.
#[must_use]
pub fn build_prompt_fast(repo: &Repository) -> Prompt {
    // get branch (instant - just reading HEAD)
    let mut detached_commit = String::new();
    let branch = match repo.head() {
        // A symbolic HEAD resolves to its branch ref, even for a branch named HEAD.
        Ok(head) if head.name_bytes() == b"HEAD" => {
            if let Some(oid) = head.target() {
                detached_commit = repo
                    .find_object(oid, None)
                    .and_then(|object| object.short_id())
                    .and_then(|short| short.as_str().map(str::to_owned))
                    .unwrap_or_else(|_| oid.to_string());
            }
            "HEAD".to_owned()
        }
        Ok(head) => head
            .shorthand()
            .map_or_else(|_| NO_BRANCH.to_owned(), str::to_owned),
        Err(error) if error.code() == ErrorCode::UnbornBranch => repo
            .find_reference("HEAD")
            .ok()
            .and_then(|head| {
                head.symbolic_target()
                    .ok()
                    .flatten()
                    .and_then(|target| target.strip_prefix("refs/heads/"))
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| NO_BRANCH.to_owned()),
        Err(_) => NO_BRANCH.to_owned(),
    };
    let mut prompt = Prompt {
        branch,
        detached_commit,
        linked_worktrees: linked_worktree_count(repo),
        ..Prompt::default()
    };

    // get user.name (fast - just reading git config)
    if let Ok(config) = repo.config() {
        prompt.u_name = config
            .get_string("user.name")
            .unwrap_or_else(|_| String::new());
    }

    // Check for cached fetch status (synchronous, fast - just reads cache file)
    let fetch_status = read_fetch_status(repo);
    prompt.auth_failed = fetch_status == FetchStatus::AuthFailed;
    prompt.fetch_failed = fetch_status == FetchStatus::Unreachable;

    // git remote ahead/behind (fast - local graph traversal)
    prompt.remote = remote_markers(repo);

    // git action (instant - file existence checks)
    if let Some(action) = get_action(repo) {
        prompt.action = action;
    }

    // git staged (fast - index diff)
    if let Ok(staged) = is_staged(repo) {
        prompt.staged = staged;
    }

    // git stash (fast - one reflog read, linear in the number of stashes)
    prompt.stash = stash_count(repo);

    prompt
}

/// Count registrations in the shared Git directory so offline or locked
/// checkouts are included. libgit2's worktree list can include stray files.
fn linked_worktree_count(repo: &Repository) -> usize {
    let Ok(entries) = fs::read_dir(repo.commondir().join("worktrees")) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            let path = entry.path();
            ["gitdir", "HEAD", "commondir"]
                .iter()
                .all(|name| path.join(name).is_file())
        })
        .count()
}

/// Builds the ahead/behind markers (e.g. `["⇣2", "⇡1"]`) for the current branch.
///
/// The counts come from a local graph traversal, so they only reflect the remote
/// refs currently on disk. Call this again after a `git fetch` to pick up newly
/// fetched commits.
///
/// # Arguments
///
/// * `repo` - A reference to the `git2::Repository` object.
///
/// # Returns
///
/// A vector with a behind marker and/or an ahead marker, empty when in sync.
#[must_use]
pub fn remote_markers(repo: &Repository) -> Vec<String> {
    let (ahead, behind) = is_ahead_behind_remote(repo);
    let mut markers = Vec::with_capacity(2);

    if behind > 0 {
        let mut s = String::with_capacity(8);
        // Writing to String never fails - ignore result
        let _ = write!(s, "{}{}", get_env("SLICK_PROMPT_GIT_REMOTE_BEHIND"), behind);
        markers.push(s);
    }
    if ahead > 0 {
        let mut s = String::with_capacity(8);
        // Writing to String never fails - ignore result
        let _ = write!(s, "{}{}", get_env("SLICK_PROMPT_GIT_REMOTE_AHEAD"), ahead);
        markers.push(s);
    }

    markers
}

/// Returns a string summarizing the git status of the repository.
///
/// # Errors
///
/// This function will return a `git2::Error` if it fails to get the repository statuses.
pub fn get_status(repo: &Repository) -> Result<String, Error> {
    // Pre-allocate with estimated capacity for common status types
    let mut status: Vec<String> = Vec::with_capacity(8);
    let mut status_opt = StatusOptions::new();
    status_opt
        .show(StatusShow::IndexAndWorkdir)
        .include_untracked(true)
        .recurse_untracked_dirs(true)
        .include_unmodified(false)
        .renames_head_to_index(true)
        .renames_index_to_workdir(true)
        .no_refresh(false); // Keep false to get real-time status

    let statuses = repo.statuses(Some(&mut status_opt))?;
    if !statuses.is_empty() {
        let mut counts = StatusCounts::default();
        for entry in statuses.iter() {
            counts.increment(entry.status());
        }

        for (label, count) in [
            ("UU", counts.conflicted),
            ("AM", counts.added_modified),
            ("MM", counts.modified_modified),
            ("M", counts.modified),
            ("D", counts.deleted),
            ("R", counts.renamed),
            ("T", counts.typechanged),
            ("A", counts.added),
            ("??", counts.untracked),
            ("!", counts.ignored),
            ("X", counts.fallback),
        ] {
            if count > 0 {
                status.push(format!("{label} {count}"));
            }
        }
    }
    Ok(status.join(" "))
}

/// Generates the path for the Git authentication cache file for a given repository.
///
/// The cache path is determined based on the repository's working directory,
/// hashed to create a unique filename within the system's cache directory
/// ( `XDG_CACHE_HOME` or ~/.cache/slick).
///
/// # Arguments
///
/// * `repo` - A reference to the `git2::Repository` object.
///
/// # Returns
///
/// An `Option<PathBuf>` containing the full path to the cache file if it can be determined,
/// otherwise `None`.
fn cache_file_path(repo: &Repository, prefix: &str) -> Option<PathBuf> {
    // Use workdir (repo root) instead of .git path for a stable cache key;
    // canonicalize to get an absolute path and resolve symlinks.
    let repo_path = repo.workdir()?.canonicalize().ok()?;

    let cache_dir = env::var("SLICK_TEST_AUTH_CACHE_DIR")
        .or_else(|_| env::var("XDG_CACHE_HOME"))
        .or_else(|_| env::var("HOME").map(|h| format!("{h}/.cache")))
        .ok()?;

    let hash = git2::Oid::hash_object(
        git2::ObjectType::Blob,
        repo_path.as_os_str().as_encoded_bytes(),
    )
    .ok()?;

    let cache_path = PathBuf::from(cache_dir).join("slick");
    Some(cache_path.join(format!("{prefix}_{hash}")))
}

/// Path of the per-repository cache holding the last fetch outcome.
#[must_use]
pub fn get_auth_cache_path(repo: &Repository) -> Option<PathBuf> {
    cache_file_path(repo, "auth")
}

/// Path of the per-repository stamp recording when the last background
/// `git fetch` was started. Shared by every shell, so they throttle together.
#[must_use]
pub fn get_fetch_stamp_path(repo: &Repository) -> Option<PathBuf> {
    cache_file_path(repo, "fetch")
}

pub const DEFAULT_FETCH_INTERVAL_SECS: u64 = 60;
const FETCH_STATUS_MIN_TTL_SECS: u64 = 300;
const FETCH_STATUS_GRACE_SECS: u64 = 60;

/// Minimum seconds between background fetches of one repository (`0` = every prompt).
#[must_use]
pub fn fetch_interval_secs() -> u64 {
    get_env("SLICK_PROMPT_GIT_FETCH_INTERVAL")
        .parse::<u64>()
        .unwrap_or(DEFAULT_FETCH_INTERVAL_SECS)
}

/// How long a cached fetch outcome (auth failure, unreachable) stays valid.
///
/// Five minutes, stretched for long fetch intervals so the warning does not
/// vanish while the next fetch is still being held back.
#[must_use]
pub const fn fetch_status_ttl(interval_secs: u64) -> u64 {
    let padded = interval_secs.saturating_add(FETCH_STATUS_GRACE_SECS);
    if padded > FETCH_STATUS_MIN_TTL_SECS {
        padded
    } else {
        FETCH_STATUS_MIN_TTL_SECS
    }
}

/// Whether a background fetch should start now.
///
/// `interval_secs == 0` means "on every prompt". A missing or unreadable stamp,
/// or one from the future (clock moved back), counts as due so a broken cache
/// can never silence fetching for good.
#[must_use]
pub fn fetch_is_due(stamp: Option<&str>, now: u64, interval_secs: u64) -> bool {
    if interval_secs == 0 {
        return true;
    }
    match stamp.and_then(|value| value.trim().parse::<u64>().ok()) {
        Some(started) if started <= now => now - started >= interval_secs,
        _ => true,
    }
}

/// Reads the cached Git fetch status for a given repository.
///
/// The cache file stores a timestamp and a status (see [`FetchStatus::as_cache_value`]).
/// The cache is considered valid for 5 minutes.
///
/// # Arguments
///
/// * `repo` - A reference to the `git2::Repository` object.
///
/// # Returns
///
/// The cached [`FetchStatus`], or [`FetchStatus::Ok`] when there is no fresh cache entry.
#[must_use]
pub fn read_fetch_status(repo: &Repository) -> FetchStatus {
    if let Some(cache_path) = get_auth_cache_path(repo)
        && let Ok(content) = fs::read_to_string(&cache_path)
        && let Some((ts_str, status)) = content.split_once(':')
        && let Ok(cached_time) = ts_str.parse::<u64>()
    {
        let now = unix_timestamp();

        if now.saturating_sub(cached_time) < fetch_status_ttl(fetch_interval_secs()) {
            return FetchStatus::from_cache_value(status);
        }
    }
    FetchStatus::Ok
}

/// Reads the cached Git authentication status for a given repository.
///
/// # Arguments
///
/// * `repo` - A reference to the `git2::Repository` object.
///
/// # Returns
///
/// `true` if authentication previously failed and the cache is still fresh, `false` otherwise.
#[must_use]
pub fn read_auth_status(repo: &Repository) -> bool {
    read_fetch_status(repo) == FetchStatus::AuthFailed
}

/// Determines the current Git action (e.g., rebase, merge, cherry-pick) by checking
/// for the presence of specific files in the `.git` directory.
///
/// This is a fast operation as it only involves filesystem checks.
///
/// # Arguments
///
/// * `repo` - A reference to the `git2::Repository` object.
///
/// # Returns
///
/// An `Option<String>` containing the name of the current Git action if one is detected,
/// otherwise `None`.
#[must_use]
pub fn get_action(repo: &Repository) -> Option<String> {
    let gitdir = repo.path();

    for tmp in &[
        gitdir.join("rebase-apply"),
        gitdir.join("rebase"),
        gitdir.join("..").join(".dotest"),
    ] {
        if tmp.join("rebasing").exists() {
            return Some(ACTION_REBASE.to_string());
        }
        if tmp.join("applying").exists() {
            return Some(ACTION_AM.to_string());
        }
        if tmp.exists() {
            return Some(ACTION_AM_REBASE.to_string());
        }
    }

    for tmp in &[
        gitdir.join("rebase-merge").join("interactive"),
        gitdir.join(".dotest-merge").join("interactive"),
    ] {
        if tmp.exists() {
            return Some(ACTION_REBASE_I.to_string());
        }
    }

    for tmp in &[gitdir.join("rebase-merge"), gitdir.join(".dotest-merge")] {
        if tmp.exists() {
            return Some(ACTION_REBASE_M.to_string());
        }
    }

    if gitdir.join("MERGE_HEAD").exists() {
        return Some(ACTION_MERGE.to_string());
    }

    if gitdir.join("BISECT_LOG").exists() {
        return Some(ACTION_BISECT.to_string());
    }

    if gitdir.join("CHERRY_PICK_HEAD").exists() {
        if gitdir.join("sequencer").exists() {
            return Some(ACTION_CHERRY_SEQ.to_string());
        }
        return Some(ACTION_CHERRY.to_string());
    }

    if gitdir.join("sequencer").exists() {
        return Some(ACTION_CHERRY_OR_REVERT.to_string());
    }

    None
}

/// Determines how many commits the current HEAD is ahead or behind its upstream remote.
///
/// This is a fast operation as it involves local graph traversal.
///
/// # Arguments
///
/// * `repo` - A reference to the `git2::Repository` object.
///
/// # Returns
///
/// A tuple `(ahead, behind)` where:
/// - `ahead` is the number of commits HEAD is ahead of the upstream.
/// - `behind` is the number of commits HEAD is behind the upstream.
///
/// Returns `(0, 0)` if no upstream is configured or in case of an error.
#[must_use]
pub fn is_ahead_behind_remote(repo: &Repository) -> (usize, usize) {
    if let Ok(head) = repo.revparse_single("HEAD") {
        let head = head.id();
        if let Ok((upstream, _)) = repo.revparse_ext("@{u}") {
            return match repo.graph_ahead_behind(head, upstream.id()) {
                Ok((commits_ahead, commits_behind)) => (commits_ahead, commits_behind),
                Err(_) => (0, 0),
            };
        }
    }
    (0, 0)
}

/// Number of stash entries: the length of the `refs/stash` reflog, which is
/// what `git stash list` prints. Zero when nothing is stashed.
#[must_use]
pub fn stash_count(repo: &Repository) -> usize {
    repo.reflog("refs/stash").map_or(0, |reflog| reflog.len())
}

/// Checks if there are any staged changes in the repository.
///
/// # Errors
///
/// This function will return a `git2::Error` if it fails to get the repository head or diff.
pub fn is_staged(repo: &Repository) -> Result<bool, Error> {
    let mut opts = DiffOptions::new();
    let tree = match repo.head() {
        Ok(head) => Some(head.peel_to_tree()?),
        Err(error) if error.code() == ErrorCode::UnbornBranch => None,
        Err(error) => return Err(error),
    };
    let diff = repo.diff_tree_to_index(tree.as_ref(), None, Some(&mut opts))?;
    // Only the presence of a staged change matters, so count deltas instead of
    // calling `stats()`, which loads and diffs blob contents to tally lines.
    Ok(diff.deltas().len() > 0)
}
