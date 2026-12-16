pub mod context;
pub mod git;
pub mod precmd;
pub mod prompt;

use std::env;
use std::sync::OnceLock;

// Cache for environment variable defaults to avoid repeated env::var() calls
static ENV_CACHE: OnceLock<EnvDefaults> = OnceLock::new();

struct EnvDefaults {
    agent_color: String,
    agent_symbol: String,
    agent_symbols: String,
    plain: String,
    bao_color: String,
    bao_symbol: String,
    aws_color: String,
    aws_symbol: String,
    cmd_max_exec_time: String,
    cursor_shape: String,
    devpod_color: String,
    devpod_symbol: String,
    ansible_color: String,
    ansible_symbol: String,
    k8s_color: String,
    k8s_symbol: String,
    k8s_full_context: String,
    error_color: String,
    git_action_color: String,
    git_auth_color: String,
    git_auth_symbol: String,
    git_branch_color: String,
    git_branch_symbol: String,
    git_branch_symbol_color: String,
    git_fetch: String,
    git_fetch_interval: String,
    git_fetch_timeout: String,
    git_main_branch_color: String,
    git_offline_color: String,
    git_offline_symbol: String,
    git_remote_color: String,
    git_remote_ahead: String,
    git_remote_behind: String,
    git_staged_color: String,
    git_stash_color: String,
    git_stash_symbol: String,
    git_worktree_color: String,
    git_worktree_symbol: String,
    exit_code: String,
    git_status_color: String,
    git_status_colors: String,
    separator_color: String,
    git_status_style: String,
    git_uname_color: String,
    jobs_color: String,
    jobs_symbol: String,
    non_breaking_space: String,
    path_color: String,
    python_env_color: String,
    python_env_symbol: String,
    root_color: String,
    root_symbol: String,
    ssh_color: String,
    sshpod_color: String,
    sshpod_symbol: String,
    symbol: String,
    symbol_color: String,
    time_elapsed_color: String,
    time_elapsed_symbol: String,
    transient: String,
    transient_timestamp_color: String,
    toolbox_color: String,
    toolbox_symbol: String,
    vicmd_color: String,
    vicmd_symbol: String,
    short_context: String,
    short_path: String,
    short_timestamp: String,
}

/// Default color of each kind of change in the `signs` git status style.
const GIT_STATUS_COLORS: &str = "conflict=#FF6B6B,modified=#EED49F,added=#A6DA95,deleted=#FF6B6B,renamed=#7DBFE8,untracked=#7C8597";

impl EnvDefaults {
    fn new() -> Self {
        // `SLICK_PROMPT_THEME=classic` restores the defaults used before the
        // truecolor palette and the Nerd Font symbols.
        let classic = env::var("SLICK_PROMPT_THEME")
            .is_ok_and(|theme| theme.trim().eq_ignore_ascii_case("classic"));
        let themed = |modern, classic_value| if classic { classic_value } else { modern };
        let var = get_env_var_or;
        Self {
            agent_color: var("SLICK_PROMPT_AGENT_COLOR", themed("#A9B1D6", "7")),
            agent_symbol: var("SLICK_PROMPT_AGENT_SYMBOL", "🤖"),
            agent_symbols: env::var("SLICK_PROMPT_AGENT_SYMBOLS").unwrap_or_default(),
            plain: var("SLICK_PROMPT_PLAIN", "auto"),
            bao_color: var("SLICK_PROMPT_BAO_COLOR", themed("#7EE6C3", "7")),
            bao_symbol: var("SLICK_PROMPT_BAO_SYMBOL", themed("\u{f0499}", "")),
            aws_color: var("SLICK_PROMPT_AWS_COLOR", themed("#FF9900", "7")),
            aws_symbol: var("SLICK_PROMPT_AWS_SYMBOL", themed("\u{f0e0f}", "\u{2601}")),
            cmd_max_exec_time: var("SLICK_PROMPT_CMD_MAX_EXEC_TIME", "5"),
            cursor_shape: var("SLICK_PROMPT_CURSOR_SHAPE", "dynamic"),
            devpod_color: var("SLICK_PROMPT_DEVPOD_COLOR", themed("#B4A7FF", "7")),
            devpod_symbol: var("SLICK_PROMPT_DEVPOD_SYMBOL", ""),
            ansible_color: var("SLICK_PROMPT_ANSIBLE_COLOR", themed("#FF5F5F", "7")),
            ansible_symbol: var(
                "SLICK_PROMPT_ANSIBLE_SYMBOL",
                themed("\u{f109a}", "\u{1f170}"),
            ),
            k8s_color: var("SLICK_PROMPT_K8S_COLOR", themed("#5B8DEF", "7")),
            k8s_symbol: var("SLICK_PROMPT_K8S_SYMBOL", themed("\u{f10fe}", "\u{2388}")),
            k8s_full_context: var("SLICK_PROMPT_K8S_FULL_CONTEXT", "0"),
            error_color: var("SLICK_PROMPT_ERROR_COLOR", themed("#FF6B6B", "196")),
            git_action_color: var("SLICK_PROMPT_GIT_ACTION_COLOR", themed("#EED49F", "3")),
            git_auth_color: var("SLICK_PROMPT_GIT_AUTH_COLOR", themed("#FF6B6B", "red")),
            git_auth_symbol: var(
                "SLICK_PROMPT_GIT_AUTH_SYMBOL",
                themed("\u{f456}", "\u{1f512}"),
            ),
            git_branch_color: var("SLICK_PROMPT_GIT_BRANCH_COLOR", themed("#F4BF75", "3")),
            git_branch_symbol: var("SLICK_PROMPT_GIT_BRANCH_SYMBOL", ""),
            git_branch_symbol_color: var(
                "SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR",
                themed("#A6DA95", "2"),
            ),
            git_fetch: var("SLICK_PROMPT_GIT_FETCH", "1"),
            git_fetch_interval: var("SLICK_PROMPT_GIT_FETCH_INTERVAL", "60"),
            git_fetch_timeout: var("SLICK_PROMPT_GIT_FETCH_TIMEOUT", "5"),
            git_main_branch_color: env::var("SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR")
                .or_else(|_| env::var("SLICK_PROMPT_GIT_MASTER_BRANCH_COLOR"))
                .unwrap_or_else(|_| themed("#E5484D", "160").to_string()),
            git_offline_color: var("SLICK_PROMPT_GIT_OFFLINE_COLOR", themed("#EED49F", "3")),
            git_offline_symbol: var(
                "SLICK_PROMPT_GIT_OFFLINE_SYMBOL",
                themed("\u{f0319}", "\u{26a0}"),
            ),
            git_remote_color: var("SLICK_PROMPT_GIT_REMOTE_COLOR", themed("#8BD5CA", "6")),
            git_remote_ahead: var(
                "SLICK_PROMPT_GIT_REMOTE_AHEAD",
                themed("\u{f176}", "\u{21e1}"),
            ),
            git_remote_behind: var(
                "SLICK_PROMPT_GIT_REMOTE_BEHIND",
                themed("\u{f175}", "\u{21e3}"),
            ),
            git_staged_color: var("SLICK_PROMPT_GIT_STAGED_COLOR", themed("#CDD6F4", "7")),
            git_stash_color: var("SLICK_PROMPT_GIT_STASH_COLOR", themed("#F5A97F", "7")),
            git_stash_symbol: var("SLICK_PROMPT_GIT_STASH_SYMBOL", themed("\u{f51e}", "")),
            git_worktree_color: var("SLICK_PROMPT_GIT_WORKTREE_COLOR", themed("#8BD5CA", "6")),
            git_worktree_symbol: var("SLICK_PROMPT_GIT_WORKTREE_SYMBOL", themed("\u{ec7e}", "")),
            exit_code: var("SLICK_PROMPT_EXIT_CODE", themed("1", "0")),
            git_status_color: var("SLICK_PROMPT_GIT_STATUS_COLOR", themed("#C6A0F6", "5")),
            git_status_colors: var("SLICK_PROMPT_GIT_STATUS_COLORS", GIT_STATUS_COLORS),
            separator_color: var("SLICK_PROMPT_SEPARATOR_COLOR", "#4A5263"),
            git_status_style: var("SLICK_PROMPT_GIT_STATUS_STYLE", themed("signs", "letters")),
            git_uname_color: var("SLICK_PROMPT_GIT_UNAME_COLOR", themed("#7C8597", "8")),
            jobs_color: var("SLICK_PROMPT_JOBS_COLOR", themed("#E990A9", "1")),
            jobs_symbol: var("SLICK_PROMPT_JOBS_SYMBOL", themed("\u{f4a0}", "")),
            non_breaking_space: var("SLICK_PROMPT_NON_BREAKING_SPACE", "\u{a0}"),
            path_color: var("SLICK_PROMPT_PATH_COLOR", themed("#7DBFE8", "74")),
            python_env_color: var("SLICK_PROMPT_PYTHON_ENV_COLOR", themed("#FFD43B", "7")),
            python_env_symbol: var(
                "SLICK_PROMPT_PYTHON_ENV_SYMBOL",
                themed("\u{f0320}", "\u{1f40d}"),
            ),
            root_color: var("SLICK_PROMPT_ROOT_COLOR", themed("#FF6B6B", "1")),
            root_symbol: var("SLICK_PROMPT_ROOT_SYMBOL", "#"),
            ssh_color: var("SLICK_PROMPT_SSH_COLOR", themed("#7C8597", "8")),
            sshpod_color: var("SLICK_PROMPT_SSHPOD_COLOR", themed("gradient", "7")),
            sshpod_symbol: var("SLICK_PROMPT_SSHPOD_SYMBOL", themed("\u{f8000}", "")),
            symbol: var("SLICK_PROMPT_SYMBOL", "$"),
            symbol_color: var("SLICK_PROMPT_SYMBOL_COLOR", "5"),
            time_elapsed_color: var("SLICK_PROMPT_TIME_ELAPSED_COLOR", themed("#EED49F", "3")),
            time_elapsed_symbol: var("SLICK_PROMPT_TIME_ELAPSED_SYMBOL", themed("\u{f520}", "")),
            transient: var("SLICK_PROMPT_TRANSIENT", "1"),
            transient_timestamp_color: themed("#7C8597", "8").to_string(),
            toolbox_color: var("SLICK_PROMPT_TOOLBOX_COLOR", themed("#F4DBD6", "3")),
            toolbox_symbol: var(
                "SLICK_PROMPT_TOOLBOX_SYMBOL",
                themed("\u{f09ac}", "\u{25a3}"),
            ),
            vicmd_color: var("SLICK_PROMPT_VICMD_COLOR", themed("#EED49F", "3")),
            vicmd_symbol: var("SLICK_PROMPT_VICMD_SYMBOL", ">"),
            short_context: var("SLICK_PROMPT_SHORT_CONTEXT", "0"),
            short_path: var("SLICK_PROMPT_SHORT_PATH", "0"),
            short_timestamp: var("SLICK_PROMPT_SHORT_TIMESTAMP", "0"),
        }
    }
}

#[must_use]
pub fn get_env(e: &str) -> &str {
    let cache = ENV_CACHE.get_or_init(EnvDefaults::new);

    match e {
        "SLICK_PROMPT_AGENT_COLOR" => &cache.agent_color,
        "SLICK_PROMPT_AGENT_SYMBOL" => &cache.agent_symbol,
        "SLICK_PROMPT_AGENT_SYMBOLS" => &cache.agent_symbols,
        "SLICK_PROMPT_AWS_COLOR" => &cache.aws_color,
        "SLICK_PROMPT_AWS_SYMBOL" => &cache.aws_symbol,
        "SLICK_PROMPT_CMD_MAX_EXEC_TIME" => &cache.cmd_max_exec_time,
        "SLICK_PROMPT_CURSOR_SHAPE" => &cache.cursor_shape,
        "SLICK_PROMPT_DEVPOD_COLOR" => &cache.devpod_color,
        "SLICK_PROMPT_DEVPOD_SYMBOL" => &cache.devpod_symbol,
        "SLICK_PROMPT_ERROR_COLOR" => &cache.error_color,
        "SLICK_PROMPT_GIT_ACTION_COLOR" => &cache.git_action_color,
        "SLICK_PROMPT_GIT_AUTH_COLOR" => &cache.git_auth_color,
        "SLICK_PROMPT_GIT_AUTH_SYMBOL" => &cache.git_auth_symbol,
        "SLICK_PROMPT_GIT_BRANCH_COLOR" => &cache.git_branch_color,
        "SLICK_PROMPT_GIT_BRANCH_SYMBOL" => &cache.git_branch_symbol,
        "SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR" => &cache.git_branch_symbol_color,
        "SLICK_PROMPT_GIT_FETCH" => &cache.git_fetch,
        "SLICK_PROMPT_GIT_FETCH_INTERVAL" => &cache.git_fetch_interval,
        "SLICK_PROMPT_GIT_FETCH_TIMEOUT" => &cache.git_fetch_timeout,
        "SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR" | "SLICK_PROMPT_GIT_MASTER_BRANCH_COLOR" => {
            &cache.git_main_branch_color
        }
        "SLICK_PROMPT_GIT_OFFLINE_COLOR" => &cache.git_offline_color,
        "SLICK_PROMPT_GIT_OFFLINE_SYMBOL" => &cache.git_offline_symbol,
        "SLICK_PROMPT_GIT_REMOTE_COLOR" => &cache.git_remote_color,
        "SLICK_PROMPT_GIT_REMOTE_AHEAD" => &cache.git_remote_ahead,
        "SLICK_PROMPT_GIT_REMOTE_BEHIND" => &cache.git_remote_behind,
        "SLICK_PROMPT_GIT_STAGED_COLOR" => &cache.git_staged_color,
        "SLICK_PROMPT_GIT_STASH_COLOR" => &cache.git_stash_color,
        "SLICK_PROMPT_GIT_STASH_SYMBOL" => &cache.git_stash_symbol,
        "SLICK_PROMPT_GIT_WORKTREE_COLOR" => &cache.git_worktree_color,
        "SLICK_PROMPT_GIT_WORKTREE_SYMBOL" => &cache.git_worktree_symbol,
        "SLICK_PROMPT_EXIT_CODE" => &cache.exit_code,
        "SLICK_PROMPT_GIT_STATUS_COLOR" => &cache.git_status_color,
        "SLICK_PROMPT_GIT_STATUS_COLORS" => &cache.git_status_colors,
        "SLICK_PROMPT_SEPARATOR_COLOR" => &cache.separator_color,
        "SLICK_PROMPT_GIT_STATUS_STYLE" => &cache.git_status_style,
        "SLICK_PROMPT_GIT_UNAME_COLOR" => &cache.git_uname_color,
        "SLICK_PROMPT_JOBS_COLOR" => &cache.jobs_color,
        "SLICK_PROMPT_JOBS_SYMBOL" => &cache.jobs_symbol,
        "SLICK_PROMPT_NON_BREAKING_SPACE" => &cache.non_breaking_space,
        "SLICK_PROMPT_BAO_COLOR" => &cache.bao_color,
        "SLICK_PROMPT_BAO_SYMBOL" => &cache.bao_symbol,
        "SLICK_PROMPT_ANSIBLE_COLOR" => &cache.ansible_color,
        "SLICK_PROMPT_ANSIBLE_SYMBOL" => &cache.ansible_symbol,
        "SLICK_PROMPT_K8S_COLOR" => &cache.k8s_color,
        "SLICK_PROMPT_K8S_SYMBOL" => &cache.k8s_symbol,
        "SLICK_PROMPT_K8S_FULL_CONTEXT" => &cache.k8s_full_context,
        "SLICK_PROMPT_PATH_COLOR" => &cache.path_color,
        "SLICK_PROMPT_PLAIN" => &cache.plain,
        "SLICK_PROMPT_PYTHON_ENV_COLOR" => &cache.python_env_color,
        "SLICK_PROMPT_PYTHON_ENV_SYMBOL" => &cache.python_env_symbol,
        "SLICK_PROMPT_ROOT_COLOR" => &cache.root_color,
        "SLICK_PROMPT_ROOT_SYMBOL" => &cache.root_symbol,
        "SLICK_PROMPT_SSH_COLOR" => &cache.ssh_color,
        "SLICK_PROMPT_SSHPOD_COLOR" => &cache.sshpod_color,
        "SLICK_PROMPT_SSHPOD_SYMBOL" => &cache.sshpod_symbol,
        "SLICK_PROMPT_SYMBOL" => &cache.symbol,
        "SLICK_PROMPT_SYMBOL_COLOR" => &cache.symbol_color,
        "SLICK_PROMPT_TIME_ELAPSED_COLOR" => &cache.time_elapsed_color,
        "SLICK_PROMPT_TIME_ELAPSED_SYMBOL" => &cache.time_elapsed_symbol,
        "SLICK_PROMPT_TRANSIENT" => &cache.transient,
        // Not a setting: the theme decides it.
        "TRANSIENT_TIMESTAMP_COLOR" => &cache.transient_timestamp_color,
        "SLICK_PROMPT_TOOLBOX_COLOR" => &cache.toolbox_color,
        "SLICK_PROMPT_TOOLBOX_SYMBOL" => &cache.toolbox_symbol,
        "SLICK_PROMPT_VICMD_COLOR" => &cache.vicmd_color,
        "SLICK_PROMPT_VICMD_SYMBOL" => &cache.vicmd_symbol,
        "SLICK_PROMPT_SHORT_CONTEXT" => &cache.short_context,
        "SLICK_PROMPT_SHORT_PATH" => &cache.short_path,
        "SLICK_PROMPT_SHORT_TIMESTAMP" => &cache.short_timestamp,
        _ => "??",
    }
}

// For environment variables that aren't cached in EnvDefaults, use this function
#[must_use]
pub fn get_env_var(e: &str) -> String {
    env::var(e).unwrap_or_default()
}

#[must_use]
pub fn get_env_var_or(e: &str, default: &str) -> String {
    env::var(e).unwrap_or_else(|_| default.to_owned())
}

#[cfg(test)]
/// Whether the shell running the tests exports a slick setting. The settings
/// are read once per process, so a test of the built-in defaults cannot
/// override them and is skipped; the rendered defaults are still checked by
/// `tests/theme_tests.rs`, which starts slick with a clean environment.
pub(crate) fn settings_are_inherited() -> bool {
    let inherited =
        std::env::vars_os().any(|(name, _)| name.to_string_lossy().starts_with("SLICK_PROMPT_"));
    if inherited {
        eprintln!("skipped: SLICK_PROMPT_* is set in this environment");
    }
    inherited
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_env_returns_default_symbol() {
        if settings_are_inherited() {
            return;
        }
        // Test with an env var that's unlikely to be set in test environment
        assert_eq!(get_env("SLICK_PROMPT_SYMBOL"), "$");
    }

    #[test]
    fn test_get_env_returns_default_colors() {
        if settings_are_inherited() {
            return;
        }
        assert_eq!(get_env("SLICK_PROMPT_ERROR_COLOR"), "#FF6B6B");
        assert_eq!(get_env("SLICK_PROMPT_PATH_COLOR"), "#7DBFE8");
        assert_eq!(get_env("SLICK_PROMPT_GIT_BRANCH_COLOR"), "#F4BF75");
        assert_eq!(get_env("SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR"), "#A6DA95");
        assert_eq!(get_env("SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR"), "#E5484D");
        assert_eq!(get_env("SLICK_PROMPT_GIT_MASTER_BRANCH_COLOR"), "#E5484D");
    }

    #[test]
    fn test_get_env_unknown_returns_question_marks() {
        assert_eq!(get_env("UNKNOWN_VAR"), "??");
    }

    #[test]
    fn test_get_env_var_returns_empty_for_missing() {
        // Test with an env var that's unlikely to be set
        assert_eq!(get_env_var("UNLIKELY_TO_EXIST_VAR_12345"), "");
    }

    #[test]
    fn test_get_env_var_or_returns_default() {
        assert_eq!(
            get_env_var_or("UNLIKELY_TO_EXIST_VAR_12345", "default"),
            "default"
        );
    }
}
