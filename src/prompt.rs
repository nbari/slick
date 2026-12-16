use crate::{
    context::{
        agent_symbol_for, collect_context_markers, get_agent_name, plain_mode_enabled,
        readable_remote_marker, readable_symbol, text_symbols_enabled, use_text_symbols,
        workspace_marker_active,
    },
    get_env, get_env_var,
};
use clap::ArgMatches;
use serde::{Deserialize, Serialize};
use std::{
    env,
    ffi::OsStr,
    fmt::Write as _,
    fs,
    path::{Component, Path, PathBuf},
};
use unicode_segmentation::UnicodeSegmentation as _;
use uzers::get_current_uid;

#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(default)]
struct Prompt {
    action: String,
    branch: String,
    detached_commit: String,
    remote: Vec<String>,
    staged: bool,
    status: String,
    u_name: String,
    auth_failed: bool,
    fetch_failed: bool,
    stash: usize,
    linked_worktrees: usize,
}

const INTERNAL_DOLLAR_PSVAR_ENV: &str = "_SLICK_PROMPT_PSVAR_DOLLAR";
const INTERNAL_BACKTICK_PSVAR_ENV: &str = "_SLICK_PROMPT_PSVAR_BACKTICK";
const INTERNAL_BACKSLASH_PSVAR_ENV: &str = "_SLICK_PROMPT_PSVAR_BACKSLASH";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PromptLiteralEncoding {
    Backslash,
    Psvar {
        dollar: usize,
        backtick: usize,
        backslash: usize,
    },
}

fn is_root() -> bool {
    get_current_uid() == 0
}

fn has_unknown_ssh_peer(connection: &str) -> bool {
    connection.split_ascii_whitespace().next() == Some("UNKNOWN")
}

fn should_show_ssh_host() -> bool {
    env::var("SSH_CONNECTION")
        .is_ok_and(|connection| !has_unknown_ssh_peer(&connection) && !workspace_marker_active())
}

fn append_identity_prefix(prompt: &mut String, is_root_user: bool, show_ssh_host: bool) {
    if show_ssh_host {
        if is_root_user {
            let _ = write!(
                prompt,
                "%F{{{}}}%n%F{{{}}}@%m ",
                get_env("SLICK_PROMPT_ROOT_COLOR"),
                get_env("SLICK_PROMPT_SSH_COLOR")
            );
        } else {
            let _ = write!(prompt, "%F{{{}}}%n@%m ", get_env("SLICK_PROMPT_SSH_COLOR"));
        }
    } else if is_root_user {
        let _ = write!(prompt, "%F{{{}}}%n ", get_env("SLICK_PROMPT_ROOT_COLOR"));
    }
}

fn append_context_markers(prompt: &mut String, encoding: PromptLiteralEncoding) {
    let short = get_env("SLICK_PROMPT_SHORT_CONTEXT") == "1";
    for marker in collect_context_markers(short) {
        if marker.color == "gradient" {
            append_sshpod_gradient(prompt, &marker.text, encoding);
        } else {
            let _ = write!(
                prompt,
                "%F{{{}}}{}",
                marker.color,
                escape_prompt_literal(&marker.text, encoding)
            );
        }
        prompt.push(' ');
    }
}

fn append_sshpod_gradient(prompt: &mut String, text: &str, encoding: PromptLiteralEncoding) {
    let graphemes = text.graphemes(true);
    let last = graphemes.clone().count().saturating_sub(1).max(1);
    for (position, grapheme) in graphemes.enumerate() {
        let interpolate =
            |start, end| (start * (last - position) + end * position + last / 2) / last;
        let red = interpolate(0x81, 0x2D);
        let green = interpolate(0x8C, 0xD4);
        let blue = interpolate(0xF8, 0xBF);
        let escaped = escape_prompt_literal(grapheme, encoding);
        let _ = write!(prompt, "%F{{#{red:02X}{green:02X}{blue:02X}}}{escaped}");
    }
}

fn parse_psvar_index(value: &str) -> Option<usize> {
    value.parse::<usize>().ok().filter(|index| *index > 0)
}

fn prompt_literal_encoding(dollar: &str, backtick: &str, backslash: &str) -> PromptLiteralEncoding {
    match (
        parse_psvar_index(dollar),
        parse_psvar_index(backtick),
        parse_psvar_index(backslash),
    ) {
        (Some(dollar), Some(backtick), Some(backslash)) => PromptLiteralEncoding::Psvar {
            dollar,
            backtick,
            backslash,
        },
        _ => PromptLiteralEncoding::Backslash,
    }
}

fn current_prompt_literal_encoding() -> PromptLiteralEncoding {
    prompt_literal_encoding(
        &get_env_var(INTERNAL_DOLLAR_PSVAR_ENV),
        &get_env_var(INTERNAL_BACKTICK_PSVAR_ENV),
        &get_env_var(INTERNAL_BACKSLASH_PSVAR_ENV),
    )
}

fn escape_prompt_literal(segment: &str, encoding: PromptLiteralEncoding) -> String {
    let mut escaped = String::with_capacity(segment.len());
    for character in segment.chars() {
        match character {
            '%' => escaped.push_str("%%"),
            '\\' | '$' | '`' if encoding == PromptLiteralEncoding::Backslash => {
                escaped.push('\\');
                escaped.push(character);
            }
            '$' => {
                if let PromptLiteralEncoding::Psvar { dollar, .. } = encoding {
                    let _ = write!(escaped, "%{dollar}v");
                }
            }
            '`' => {
                if let PromptLiteralEncoding::Psvar { backtick, .. } = encoding {
                    let _ = write!(escaped, "%{backtick}v");
                }
            }
            '\\' => {
                if let PromptLiteralEncoding::Psvar { backslash, .. } = encoding {
                    let _ = write!(escaped, "%{backslash}v");
                }
            }
            _ => escaped.push(character),
        }
    }
    escaped
}

fn compact_path_segments<S: AsRef<OsStr>>(
    segments: impl Iterator<Item = S>,
    encoding: PromptLiteralEncoding,
) -> String {
    let mut parts = segments.peekable();
    let mut compacted = String::new();
    while let Some(part) = parts.next() {
        if !compacted.is_empty() {
            compacted.push('/');
        }
        let part = part.as_ref().to_string_lossy();
        if parts.peek().is_none() {
            compacted.push_str(&escape_prompt_literal(&part, encoding));
        } else if let Some(ch) = part.chars().next() {
            compacted.push_str(&escape_prompt_literal(&ch.to_string(), encoding));
        }
    }

    compacted
}

fn compact_path(path: &Path, home: Option<&Path>, encoding: PromptLiteralEncoding) -> String {
    if let Some(home) = home
        && let Ok(relative) = path.strip_prefix(home)
    {
        let rendered = compact_path_segments(relative.iter(), encoding);

        return if rendered.is_empty() {
            "~".to_string()
        } else {
            format!("~/{rendered}")
        };
    }

    let mut prefix = String::new();
    let mut segments = Vec::new();

    for component in path.components() {
        match component {
            Component::RootDir => prefix.push('/'),
            Component::Normal(_) | Component::CurDir | Component::ParentDir => {
                segments.push(component.as_os_str());
            }
            Component::Prefix(prefix_component) => {
                prefix.push_str(&prefix_component.as_os_str().to_string_lossy());
            }
        }
    }

    let rendered = compact_path_segments(segments.into_iter(), encoding);
    if rendered.is_empty() {
        if prefix.is_empty() {
            ".".to_string()
        } else {
            prefix
        }
    } else if prefix.is_empty() {
        rendered
    } else if prefix.ends_with('/') {
        format!("{prefix}{rendered}")
    } else {
        format!("{prefix}/{rendered}")
    }
}

fn current_path_symbol(encoding: PromptLiteralEncoding) -> String {
    if get_env("SLICK_PROMPT_SHORT_PATH") != "1" {
        return "%~".to_string();
    }

    let current_dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let current_dir = fs::canonicalize(&current_dir).unwrap_or(current_dir);
    let home_dir = env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| fs::canonicalize(&home).unwrap_or(home));

    compact_path(&current_dir, home_dir.as_deref(), encoding)
}

fn append_branch(prompt: &mut String, data: &Prompt, encoding: PromptLiteralEncoding) {
    let (prefix, label) = if data.detached_commit.is_empty() {
        ("", data.branch.as_str())
    } else {
        ("detached @ ", data.detached_commit.as_str())
    };
    let branch_color = if matches!(label, "master" | "main") {
        get_env("SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR")
    } else {
        get_env("SLICK_PROMPT_GIT_BRANCH_COLOR")
    };
    let branch_symbol = readable_symbol(get_env("SLICK_PROMPT_GIT_BRANCH_SYMBOL"), "");

    if !branch_symbol.is_empty() {
        let _ = write!(
            prompt,
            "%F{{{}}}{} ",
            get_env("SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR"),
            branch_symbol
        );
    }

    let _ = write!(
        prompt,
        "%F{{{branch_color}}}{prefix}{}",
        escape_prompt_literal(label, encoding)
    );
}

fn prompt_symbol(keymap: &str, last_return_code: &str, is_root_user: bool) -> (String, String) {
    let symbol = if keymap == "vicmd" {
        readable_symbol(get_env("SLICK_PROMPT_VICMD_SYMBOL"), ">")
    } else if is_root_user {
        readable_symbol(get_env("SLICK_PROMPT_ROOT_SYMBOL"), "#")
    } else {
        readable_symbol(get_env("SLICK_PROMPT_SYMBOL"), "$")
    };

    let color = if keymap == "vicmd" {
        get_env("SLICK_PROMPT_VICMD_COLOR")
    } else if last_return_code == "0" {
        get_env("SLICK_PROMPT_SYMBOL_COLOR")
    } else {
        get_env("SLICK_PROMPT_ERROR_COLOR")
    };

    (symbol.to_string(), color.to_string())
}

/// The exit status to show before the prompt symbol: the number of a failed
/// command, or `None` after a success, for anything that is not a status, or
/// when `SLICK_PROMPT_EXIT_CODE` is not 1.
fn failed_exit_code(last_return_code: &str) -> Option<u32> {
    if get_env("SLICK_PROMPT_EXIT_CODE") != "1" {
        return None;
    }
    last_return_code
        .parse::<u32>()
        .ok()
        .filter(|code| *code != 0)
}

fn elapsed_from_timestamp(matches: &ArgMatches) -> u64 {
    matches
        .get_one::<String>("time")
        .and_then(|time| time.parse::<u64>().ok())
        .map_or(0, |start| {
            crate::git::unix_timestamp().saturating_sub(start)
        })
}

fn parse_time_elapsed(matches: &ArgMatches) -> u64 {
    matches.get_one::<String>("elapsed").map_or_else(
        || elapsed_from_timestamp(matches),
        |elapsed| {
            elapsed
                .parse::<i64>()
                .ok()
                .and_then(|value| u64::try_from(value).ok())
                .unwrap_or(0)
        },
    )
}

/// `1`, `true`, `yes`, and `on` hide the name; every other value safely leaves it visible.
fn git_user_name_is_hidden(value: &str) -> bool {
    ["1", "true", "yes", "on"]
        .iter()
        .any(|enabled| value.eq_ignore_ascii_case(enabled))
}

fn append_git_user_name(
    prompt: &mut String,
    deserialized: &Prompt,
    encoding: PromptLiteralEncoding,
) {
    if !git_user_name_is_hidden(&get_env_var("SLICK_PROMPT_NO_GIT_UNAME"))
        && !deserialized.u_name.is_empty()
    {
        let _ = write!(
            prompt,
            "%F{{{}}}{} ",
            get_env("SLICK_PROMPT_GIT_UNAME_COLOR"),
            escape_prompt_literal(&deserialized.u_name, encoding)
        );
    }
}

/// The kinds of change of the `signs` status style, in display order: name
/// (as used in `SLICK_PROMPT_GIT_STATUS_COLORS`), sign, and the labels of
/// the `letters` style it sums up. The signs are the ones `git diff` and
/// editors use; none is special in a zsh prompt.
const STATUS_SIGNS: [(&str, &str, &[&str]); 6] = [
    ("conflict", "\u{d7}", &["UU"]),
    ("modified", "~", &["M", "MM", "AM", "T"]),
    ("added", "+", &["A"]),
    ("deleted", "-", &["D"]),
    ("renamed", "\u{bb}", &["R"]),
    ("untracked", "?", &["??"]),
];

/// The status summary (`M 1 ?? 2`) as colored signs: `~1 ?2`. `None` when it
/// holds anything but the known labels with a count, so that nothing is lost.
fn git_status_signs(status: &str) -> Option<String> {
    let mut counts = [0_u64; STATUS_SIGNS.len()];
    let mut words = status.split(' ');
    while let Some(label) = words.next() {
        let count = words.next()?.parse::<u64>().ok()?;
        let kind = STATUS_SIGNS
            .iter()
            .position(|(_, _, labels)| labels.contains(&label))?;
        // A zero or overflowing count is not something slick reports: show
        // the status as it came.
        let total = counts.get_mut(kind)?;
        *total = total.checked_add(count).filter(|_| count > 0)?;
    }

    let colors = get_env("SLICK_PROMPT_GIT_STATUS_COLORS");
    let default_color = get_env("SLICK_PROMPT_GIT_STATUS_COLOR");
    let mut signs = String::with_capacity(64);
    for ((name, sign, _), count) in STATUS_SIGNS.iter().zip(counts) {
        if count > 0 {
            let color = agent_symbol_for(name, colors, default_color);
            let _ = write!(signs, "%F{{{color}}}{sign}{count} ");
        }
    }
    Some(signs)
}

/// Whether git details are shown the grouped way: colored signs and words
/// without brackets, groups set apart by a dim `|`: `~1 ?2 staged | ⇣2`. Otherwise (the
/// `letters` style, which the classic theme uses, and plain mode) each part
/// stands alone as it did in 0.27.0: `[M 1 ?? 2] [staged]`.
fn git_details_grouped() -> bool {
    get_env("SLICK_PROMPT_GIT_STATUS_STYLE") == "signs" && !text_symbols_enabled()
}

/// The working tree status: colored signs (`~1 ?2`) when `grouped`, else the
/// bracketed letters (`[M 1 ?? 2]`). A status that is not known labels with
/// counts is shown as it came, so nothing is lost.
fn git_status(status: &str, grouped: bool) -> String {
    if status.is_empty() {
        return String::new();
    }
    let color = get_env("SLICK_PROMPT_GIT_STATUS_COLOR");
    if !grouped {
        return format!("%F{{{color}}}[{status}] ");
    }
    git_status_signs(status).unwrap_or_else(|| format!("%F{{{color}}}{status} "))
}

fn git_remote(deserialized: &Prompt) -> String {
    if deserialized.remote.is_empty() {
        return String::new();
    }
    let ahead = get_env("SLICK_PROMPT_GIT_REMOTE_AHEAD");
    let behind = get_env("SLICK_PROMPT_GIT_REMOTE_BEHIND");
    let text = text_symbols_enabled();
    let markers: Vec<String> = deserialized
        .remote
        .iter()
        .map(|marker| readable_remote_marker(marker, ahead, behind, text))
        .collect();
    format!(
        "%F{{{}}}{} ",
        get_env("SLICK_PROMPT_GIT_REMOTE_COLOR"),
        markers.join(" ")
    )
}

/// The rebase/merge action, staged marker, stash count and linked worktree count.
fn git_local_state(deserialized: &Prompt, grouped: bool) -> String {
    let mut state = String::new();
    if !deserialized.action.is_empty() {
        let _ = write!(
            state,
            "%F{{{}}}{} ",
            get_env("SLICK_PROMPT_GIT_ACTION_COLOR"),
            deserialized.action
        );
    }
    if deserialized.staged {
        let _ = write!(
            state,
            "%F{{{}}}{} ",
            get_env("SLICK_PROMPT_GIT_STAGED_COLOR"),
            if grouped { "staged" } else { "[staged]" }
        );
    }
    // An empty symbol turns the stash count off.
    let stash_symbol = get_env("SLICK_PROMPT_GIT_STASH_SYMBOL");
    if deserialized.stash > 0 && !stash_symbol.is_empty() {
        let _ = write!(
            state,
            "%F{{{}}}{}{} ",
            get_env("SLICK_PROMPT_GIT_STASH_COLOR"),
            readable_symbol(stash_symbol, "stash:"),
            deserialized.stash
        );
    }
    let worktree_symbol = get_env("SLICK_PROMPT_GIT_WORKTREE_SYMBOL");
    if deserialized.linked_worktrees > 0 && !worktree_symbol.is_empty() {
        let _ = write!(
            state,
            "%F{{{}}}{}{} ",
            get_env("SLICK_PROMPT_GIT_WORKTREE_COLOR"),
            readable_symbol(worktree_symbol, "wt:"),
            deserialized.linked_worktrees
        );
    }
    state
}

/// The symbol of a failed fetch. When `grouped`, a symbol set to nothing
/// yields nothing, so that no empty group gets a separator; otherwise its
/// color and space are still written, as 0.27.0 did.
fn git_fetch_problem(deserialized: &Prompt, grouped: bool) -> String {
    let (color, symbol) = if deserialized.auth_failed {
        (
            get_env("SLICK_PROMPT_GIT_AUTH_COLOR"),
            readable_symbol(get_env("SLICK_PROMPT_GIT_AUTH_SYMBOL"), "auth-failed"),
        )
    } else if deserialized.fetch_failed {
        (
            get_env("SLICK_PROMPT_GIT_OFFLINE_COLOR"),
            readable_symbol(get_env("SLICK_PROMPT_GIT_OFFLINE_SYMBOL"), "offline"),
        )
    } else {
        return String::new();
    };
    if grouped && symbol.is_empty() {
        return String::new();
    }
    format!("%F{{{color}}}{symbol} ")
}

/// A dim `|` between two groups of details.
fn separator() -> String {
    format!("%F{{{}}}| ", get_env("SLICK_PROMPT_SEPARATOR_COLOR"))
}

/// Appends the branch and the git details. Returns whether details were
/// written the grouped way, so that what follows them is set apart too.
fn append_git_metadata(
    prompt: &mut String,
    deserialized: &Prompt,
    encoding: PromptLiteralEncoding,
) -> bool {
    if !deserialized.branch.is_empty() || !deserialized.detached_commit.is_empty() {
        append_branch(prompt, deserialized, encoding);
        prompt.push(' ');
    }

    let grouped = git_details_grouped();
    let status = git_status(&deserialized.status, grouped);
    let remote = git_remote(deserialized);
    let local = git_local_state(deserialized, grouped);
    let problem = git_fetch_problem(deserialized, grouped);

    if !grouped {
        // The 0.27.0 order.
        for part in [status, remote, local, problem] {
            prompt.push_str(&part);
        }
        return false;
    }
    // Two groups, the local tree and the remote, with a separator between
    // them when both have something to show: `~1 staged | ⇣2`.
    let local = status + &local;
    let remote = remote + &problem;
    prompt.push_str(&local);
    if !local.is_empty() && !remote.is_empty() {
        prompt.push_str(&separator());
    }
    prompt.push_str(&remote);
    !local.is_empty() || !remote.is_empty()
}

fn append_elapsed(prompt: &mut String, time_elapsed: u64) {
    let max_time = get_env("SLICK_PROMPT_CMD_MAX_EXEC_TIME")
        .parse()
        .unwrap_or(5);
    if time_elapsed > max_time {
        let _ = write!(
            prompt,
            "%F{{{}}}",
            get_env("SLICK_PROMPT_TIME_ELAPSED_COLOR")
        );
        let symbol = readable_symbol(get_env("SLICK_PROMPT_TIME_ELAPSED_SYMBOL"), "");
        if !symbol.is_empty() {
            let _ = write!(prompt, "{symbol} ");
        }
        let _ = write!(prompt, "{} ", compound_duration::format_dhms(time_elapsed));
    }
}

fn parse_job_counts(value: &str) -> Option<(usize, usize)> {
    let (running, stopped) = value.split_once(':')?;
    Some((running.parse().ok()?, stopped.parse().ok()?))
}

fn append_jobs(prompt: &mut String, encoding: PromptLiteralEncoding) {
    let Some((running, stopped)) = parse_job_counts(&get_env_var("_SLICK_PROMPT_JOBS")) else {
        return;
    };
    let Some(total) = running.checked_add(stopped).filter(|&total| total > 0) else {
        return;
    };
    if get_env_var("SLICK_PROMPT_JOBS") == "0" {
        return;
    }

    let _ = write!(prompt, "%F{{{}}}[", get_env("SLICK_PROMPT_JOBS_COLOR"));
    let symbol = readable_symbol(get_env("SLICK_PROMPT_JOBS_SYMBOL"), "");
    if !symbol.is_empty() {
        let _ = write!(prompt, "{} ", escape_prompt_literal(symbol, encoding));
    }
    let _ = write!(prompt, "jobs:{total}");
    if running > 0 {
        let _ = write!(prompt, " running:{running}");
    }
    if stopped > 0 {
        let _ = write!(prompt, " stopped:{stopped}");
    }
    prompt.push_str("]%f ");
}

fn trim_trailing_space(prompt: &mut String) {
    if prompt.ends_with(' ') {
        prompt.pop();
    }
}

fn resolve_cursor_shape(configured_shape: &str, keymap: &str) -> Option<u8> {
    if configured_shape == "dynamic" {
        return Some(if matches!(keymap, "vicmd" | "visual") {
            2
        } else {
            6
        });
    }

    configured_shape
        .parse::<u8>()
        .ok()
        .filter(|cursor_shape| *cursor_shape <= 6)
}

fn append_cursor_shape(prompt: &mut String, keymap: &str) {
    let Some(cursor_shape) = resolve_cursor_shape(get_env("SLICK_PROMPT_CURSOR_SHAPE"), keymap)
    else {
        return;
    };

    let _ = write!(prompt, "%{{\x1b[{cursor_shape} q%}}");
}

fn build_transient_prompt(
    deserialized: &Prompt,
    is_root_user: bool,
    show_ssh_host: bool,
    symbol: &str,
    prompt_symbol_color: &str,
    transient_timestamp: &str,
    keymap: &str,
) -> String {
    let mut prompt = String::with_capacity(256);
    let encoding = current_prompt_literal_encoding();

    append_cursor_shape(&mut prompt, keymap);
    append_identity_prefix(&mut prompt, is_root_user, show_ssh_host);

    if !transient_timestamp.is_empty() {
        let _ = write!(
            prompt,
            "%F{{{}}}{transient_timestamp} ",
            get_env("TRANSIENT_TIMESTAMP_COLOR")
        );
    }

    append_context_markers(&mut prompt, encoding);
    let path_symbol = current_path_symbol(encoding);
    let _ = write!(
        prompt,
        "%F{{{}}}{path_symbol}",
        get_env("SLICK_PROMPT_PATH_COLOR")
    );

    if !deserialized.branch.is_empty() || !deserialized.detached_commit.is_empty() {
        prompt.push(' ');
        append_branch(&mut prompt, deserialized, encoding);
    }

    let _ = write!(
        prompt,
        " %F{{{}}}{}%f{}",
        prompt_symbol_color,
        symbol,
        get_env("SLICK_PROMPT_NON_BREAKING_SPACE"),
    );

    prompt
}

fn build_full_prompt(
    deserialized: &Prompt,
    is_root_user: bool,
    show_ssh_host: bool,
    symbol: &str,
    prompt_symbol_color: &str,
    matches: &ArgMatches,
    keymap: &str,
) -> String {
    let mut prompt = String::with_capacity(256);
    let encoding = current_prompt_literal_encoding();

    append_cursor_shape(&mut prompt, keymap);
    append_identity_prefix(&mut prompt, is_root_user, show_ssh_host);

    append_context_markers(&mut prompt, encoding);
    append_git_user_name(&mut prompt, deserialized, encoding);

    let path_symbol = current_path_symbol(encoding);
    let _ = write!(
        prompt,
        "%F{{{}}}{path_symbol} ",
        get_env("SLICK_PROMPT_PATH_COLOR")
    );

    let git_details = append_git_metadata(&mut prompt, deserialized, encoding);
    // The elapsed time is not about git: set it apart from the details.
    let before_elapsed = prompt.len();
    append_elapsed(&mut prompt, parse_time_elapsed(matches));
    if git_details && prompt.len() > before_elapsed {
        prompt.insert_str(before_elapsed, &separator());
    }
    if !matches.get_flag("transient") {
        append_jobs(&mut prompt, encoding);
    }
    trim_trailing_space(&mut prompt);

    let _ = write!(
        prompt,
        "\n%F{{{}}}{}%f{}",
        prompt_symbol_color,
        symbol,
        get_env("SLICK_PROMPT_NON_BREAKING_SPACE"),
    );

    prompt
}

/// Length of the zsh prompt sequence at the start of `sequence` (which begins
/// with `%`), and whether plain mode keeps it.
///
/// Kept: `%%`, the psvar literals `%<N>v`, and the path/identity expansions
/// `%~`, `%n`, `%m`. Everything else (colours, styles, `%E`, truncation, ...)
/// is styling or terminal control and is dropped, including a `{...}` argument.
fn prompt_sequence(sequence: &str) -> (usize, bool) {
    let body = sequence.get(1..).unwrap_or_default();
    let digits = body.bytes().take_while(u8::is_ascii_digit).count();
    let Some(code) = body.get(digits..).and_then(|rest| rest.chars().next()) else {
        // A lone trailing `%`, or `%` followed only by digits.
        return (sequence.len(), false);
    };
    let mut length = 1 + digits + code.len_utf8();

    if code == '{' {
        // Raw escape block: `%{ ... %}`.
        let end = sequence.get(length..).and_then(|rest| rest.find("%}"));
        return (end.map_or(sequence.len(), |end| length + end + 2), false);
    }

    let keep = match code {
        '%' | '~' | 'n' | 'm' => digits == 0,
        'v' => digits > 0,
        _ => false,
    };
    if !keep
        && sequence
            .get(length..)
            .is_some_and(|rest| rest.starts_with('{'))
    {
        let end = sequence.get(length..).and_then(|rest| rest.find('}'));
        length = end.map_or(sequence.len(), |end| length + end + 1);
    }
    (length, keep)
}

/// Removes control characters, dropping whole ANSI escape sequences so that
/// `ESC[31m` does not leave a visible `[31m` behind. Newlines become spaces.
fn strip_control_characters(text: &str) -> String {
    let mut cleaned = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();

    while let Some(character) = characters.next() {
        match character {
            '\n' => cleaned.push(' '),
            '\x1b' => {
                if characters.peek() == Some(&'[') {
                    characters.next();
                    // CSI: parameters, then one final byte in `@`..=`~`.
                    for next in characters.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                } else {
                    characters.next();
                }
            }
            character if character.is_control() => {}
            character => cleaned.push(character),
        }
    }
    cleaned
}

/// Reduces a rendered prompt to plain text for programs that read the terminal.
///
/// Keeps only literal text and the prompt sequences listed in
/// [`prompt_sequence`], drops control characters and escape sequences, joins
/// the two lines into one, and ends with an ordinary space.
fn plain_prompt(rendered: &str, non_breaking_space: &str) -> String {
    let mut plain = String::with_capacity(rendered.len());
    let mut rest = rendered;

    while let Some(position) = rest.find('%') {
        let (before, sequence) = rest.split_at(position);
        plain.push_str(before);

        let (length, keep) = prompt_sequence(sequence);
        let (matched, after) = sequence.split_at(length.min(sequence.len()));
        if keep {
            plain.push_str(matched);
        }
        rest = after;
    }
    plain.push_str(rest);

    let mut plain = strip_control_characters(&plain);
    if !non_breaking_space.is_empty()
        && let Some(stripped) = plain.strip_suffix(non_breaking_space)
    {
        plain.truncate(stripped.len());
    }
    let trimmed = plain.trim_end().len();
    plain.truncate(trimmed);
    plain.push(' ');
    plain
}

pub fn display(matches: &ArgMatches) {
    let keymap = matches
        .get_one("keymap")
        .map_or_else(|| "main".to_string(), String::clone);
    let last_return_code = matches
        .get_one("last_return_code")
        .map_or_else(|| "0".to_string(), String::clone);
    let serialized = matches
        .get_one("data")
        .map_or_else(String::new, String::clone);
    let deserialized: Prompt =
        serde_json::from_str(&serialized).unwrap_or_else(|_| Prompt::default());
    let transient = matches.get_flag("transient");
    let transient_timestamp = matches
        .get_one::<String>("transient_timestamp")
        .map_or("", String::as_str);

    let is_root_user = is_root();
    let show_ssh_host = should_show_ssh_host();
    // In plain mode icon-font glyphs become words: a reader cannot tell what
    // they depict. Set on every call so one render never affects the next.
    let plain = plain_mode_enabled(get_env("SLICK_PROMPT_PLAIN"), get_agent_name().is_some());
    use_text_symbols(plain);
    let (symbol, prompt_symbol_color) = prompt_symbol(&keymap, &last_return_code, is_root_user);
    // Shown on the full prompt only: a transient prompt is a finished line.
    // In vi command mode the symbol has its own color; the status keeps the
    // error color.
    let error_color = get_env("SLICK_PROMPT_ERROR_COLOR");
    let full_symbol = match failed_exit_code(&last_return_code) {
        Some(code) if prompt_symbol_color == error_color => format!("{code} {symbol}"),
        Some(code) => format!("%F{{{error_color}}}{code} %F{{{prompt_symbol_color}}}{symbol}"),
        None => symbol.clone(),
    };

    if plain {
        // Same content as the full prompt; the transient form is not used.
        let rendered = build_full_prompt(
            &deserialized,
            is_root_user,
            show_ssh_host,
            &full_symbol,
            &prompt_symbol_color,
            matches,
            &keymap,
        );
        print!(
            "{}",
            plain_prompt(&rendered, get_env("SLICK_PROMPT_NON_BREAKING_SPACE"))
        );
        return;
    }

    if transient {
        print!(
            "{}",
            build_transient_prompt(
                &deserialized,
                is_root_user,
                show_ssh_host,
                &symbol,
                &prompt_symbol_color,
                transient_timestamp,
                &keymap,
            )
        );
        return;
    }

    print!(
        "{}",
        build_full_prompt(
            &deserialized,
            is_root_user,
            show_ssh_host,
            &full_symbol,
            &prompt_symbol_color,
            matches,
            &keymap,
        )
    );
}

#[cfg(test)]
mod tests {
    use super::{
        PromptLiteralEncoding, append_branch, append_identity_prefix, compact_path,
        compact_path_segments, escape_prompt_literal, git_user_name_is_hidden,
        has_unknown_ssh_peer, parse_job_counts, plain_prompt, prompt_literal_encoding,
    };
    use std::path::Path;

    #[test]
    fn test_parse_job_counts_requires_two_unsigned_numbers() {
        assert_eq!(parse_job_counts("2:1"), Some((2, 1)));
        for value in ["", "2", "2:", ":1", "-2:1", "2:1:0"] {
            assert_eq!(parse_job_counts(value), None);
        }
    }

    #[test]
    fn test_unknown_ssh_peer_matches_the_first_field() {
        assert!(has_unknown_ssh_peer("UNKNOWN 65535 UNKNOWN 65535"));
        assert!(has_unknown_ssh_peer("UNKNOWN 65535 192.0.2.2 22"));
        assert!(!has_unknown_ssh_peer("192.0.2.1 54321 UNKNOWN 65535"));
        assert!(!has_unknown_ssh_peer("UNKNOWN-host 54321 192.0.2.2 22"));
        assert!(!has_unknown_ssh_peer(""));
    }

    #[test]
    fn test_identity_prefix_keeps_root_username_without_ssh_host() {
        let mut prefix = String::new();
        append_identity_prefix(&mut prefix, true, false);
        assert_eq!(plain_prompt(&prefix, ""), "%n ");
    }

    #[test]
    fn test_plain_prompt_strips_colours_and_escapes() {
        let rendered = "%{\x1b[6 q%}%F{7}(🤖 claude) %F{8}nbari %F{74}%~ %F{160}main %F{5}[M 1]\n%F{5}$%f\u{a0}";
        assert_eq!(
            plain_prompt(rendered, "\u{a0}"),
            "(🤖 claude) nbari %~ main [M 1] $ "
        );
    }

    #[test]
    fn test_plain_prompt_keeps_escaped_literals() {
        // A branch literally named `%F{1}x` is rendered as `%%F{1}x`.
        assert_eq!(
            plain_prompt("%F{3}100%%F{1}x %11v(id)\n%F{5}$%f ", "\u{a0}"),
            "100%%F{1}x %11v(id) $ "
        );
    }

    #[test]
    fn test_plain_prompt_drops_styling_and_control_characters() {
        assert_eq!(
            plain_prompt("%K{red}%B>%b%k a\rb\x1b[31mc\x1b[0m\x07 %U$%u", "\u{a0}"),
            "> abc $ "
        );
        // Numeric colour shorthand, clear-to-end-of-line and truncation go too.
        assert_eq!(plain_prompt("%1F$%f%E %10<..<x", "\u{a0}"), "$ ..<x ");
        assert_eq!(plain_prompt("%n@%m %~ %3v", "\u{a0}"), "%n@%m %~ %3v ");
    }

    #[test]
    fn test_plain_prompt_survives_truncated_sequences() {
        assert_eq!(plain_prompt("a %F{12", "\u{a0}"), "a ");
        assert_eq!(plain_prompt("a %{\x1b[6 q", "\u{a0}"), "a ");
        assert_eq!(plain_prompt("a %", "\u{a0}"), "a ");
        assert_eq!(plain_prompt("a %12", "\u{a0}"), "a ");
        assert_eq!(plain_prompt("a \x1b[31", "\u{a0}"), "a ");
        assert_eq!(plain_prompt("", ""), " ");
    }

    #[test]
    fn test_escape_prompt_literal() {
        let psvar = PromptLiteralEncoding::Psvar {
            dollar: 11,
            backtick: 12,
            backslash: 13,
        };
        let cases = [
            ("plain text", "plain text", "plain text"),
            ("%n", "%%n", "%%n"),
            ("$(id)", r"\$(id)", "%11v(id)"),
            ("`id`", r"\`id\`", "%12vid%12v"),
            (r"\$(id)", r"\\\$(id)", "%13v%11v(id)"),
            (
                r"before %n $(id) `id` \ after",
                r"before %%n \$(id) \`id\` \\ after",
                r"before %%n %11v(id) %12vid%12v %13v after",
            ),
        ];

        for (input, direct, canonical) in cases {
            assert_eq!(
                escape_prompt_literal(input, PromptLiteralEncoding::Backslash),
                direct,
                "direct caller, input: {input:?}"
            );
            assert_eq!(
                escape_prompt_literal(input, psvar),
                canonical,
                "canonical loader, input: {input:?}"
            );
        }
    }

    #[test]
    fn test_prompt_literal_encoding_defaults_safely() {
        let cases = [
            ("", "", "", PromptLiteralEncoding::Backslash),
            ("1", "2", "", PromptLiteralEncoding::Backslash),
            ("1", "invalid", "3", PromptLiteralEncoding::Backslash),
            (
                "11",
                "12",
                "13",
                PromptLiteralEncoding::Psvar {
                    dollar: 11,
                    backtick: 12,
                    backslash: 13,
                },
            ),
        ];

        for (dollar, backtick, backslash, expected) in cases {
            assert_eq!(
                prompt_literal_encoding(dollar, backtick, backslash),
                expected,
                "values: {dollar:?}, {backtick:?}, {backslash:?}"
            );
        }
    }

    #[test]
    fn test_compact_path_segments_escape_prompt_syntax() {
        let psvar = PromptLiteralEncoding::Psvar {
            dollar: 11,
            backtick: 12,
            backslash: 13,
        };
        assert_eq!(
            compact_path_segments(
                ["%parent", r"$(id)%n`id`\"].into_iter(),
                PromptLiteralEncoding::Backslash,
            ),
            r"%%/\$(id)%%n\`id\`\\"
        );
        assert_eq!(
            compact_path_segments(["%parent", r"$(id)%n`id`\"].into_iter(), psvar),
            r"%%/%11v(id)%%n%12vid%12v%13v"
        );
    }

    #[test]
    fn test_git_user_name_hidden_boolean_values() {
        let cases = [
            ("1", true),
            ("true", true),
            ("TRUE", true),
            ("YeS", true),
            ("oN", true),
            ("0", false),
            ("false", false),
            ("NO", false),
            ("Off", false),
            ("", false),
            ("invalid", false),
        ];

        for (value, expected) in cases {
            assert_eq!(git_user_name_is_hidden(value), expected, "value: {value:?}");
        }
    }

    #[test]
    fn test_append_branch_uses_separate_symbol_color() {
        if crate::settings_are_inherited() {
            return;
        }
        let mut prompt = String::new();
        let data = super::Prompt {
            branch: "main".to_owned(),
            ..Default::default()
        };
        append_branch(&mut prompt, &data, PromptLiteralEncoding::Backslash);
        assert_eq!(prompt, "%F{#A6DA95} %F{#E5484D}main");
    }

    #[test]
    fn test_compact_path_for_home_nested_path() {
        let path = Path::new("/var/home/nbari/projects/rust/slick");
        let home = Path::new("/var/home/nbari");

        assert_eq!(
            compact_path(path, Some(home), PromptLiteralEncoding::Backslash),
            "~/p/r/slick"
        );
    }

    #[test]
    fn test_compact_path_for_absolute_path_outside_home() {
        let path = Path::new("/var/home/nbari/projects/rust/slick");
        let home = Path::new("/tmp/home");

        assert_eq!(
            compact_path(path, Some(home), PromptLiteralEncoding::Backslash),
            "/v/h/n/p/r/slick"
        );
    }

    #[test]
    fn test_compact_path_preserves_non_utf8_directory() {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        let path = Path::new(OsStr::from_bytes(b"/data/bad\xff"));
        assert_eq!(
            compact_path(
                path,
                Some(Path::new("/data")),
                PromptLiteralEncoding::Backslash
            ),
            "~/bad�"
        );
        assert_eq!(
            compact_path(path, None, PromptLiteralEncoding::Backslash),
            "/d/bad�"
        );
    }

    #[test]
    fn test_compact_path_for_home_root() {
        let path = Path::new("/var/home/nbari");
        let home = Path::new("/var/home/nbari");

        assert_eq!(
            compact_path(path, Some(home), PromptLiteralEncoding::Backslash),
            "~"
        );
    }
}
