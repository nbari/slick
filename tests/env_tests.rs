//! Environment variable configuration tests
//!
//! These tests verify the behavior of `get_env()` without modifying
//! environment variables to avoid unsafe operations.

use slick::get_env;

/// Whether the shell running the tests exports a slick setting. The settings
/// are read once per process, so a test of the built-in defaults cannot
/// override them and is skipped; the rendered defaults are still checked by
/// `tests/theme_tests.rs`, which starts slick with a clean environment.
fn settings_are_inherited() -> bool {
    let inherited =
        std::env::vars_os().any(|(name, _)| name.to_string_lossy().starts_with("SLICK_PROMPT_"));
    if inherited {
        eprintln!("skipped: SLICK_PROMPT_* is set in this environment");
    }
    inherited
}

const ALL_ENV_VARS: &[&str] = &[
    "SLICK_PROMPT_AGENT_COLOR",
    "SLICK_PROMPT_AGENT_SYMBOL",
    "SLICK_PROMPT_PLAIN",
    "SLICK_PROMPT_AWS_COLOR",
    "SLICK_PROMPT_AWS_SYMBOL",
    "SLICK_PROMPT_K8S_SYMBOL",
    "SLICK_PROMPT_K8S_FULL_CONTEXT",
    "SLICK_PROMPT_CMD_MAX_EXEC_TIME",
    "SLICK_PROMPT_CURSOR_SHAPE",
    "SLICK_PROMPT_DEVPOD_COLOR",
    "SLICK_PROMPT_DEVPOD_SYMBOL",
    "SLICK_PROMPT_ERROR_COLOR",
    "SLICK_PROMPT_GIT_ACTION_COLOR",
    "SLICK_PROMPT_GIT_AUTH_COLOR",
    "SLICK_PROMPT_GIT_AUTH_SYMBOL",
    "SLICK_PROMPT_GIT_BRANCH_COLOR",
    "SLICK_PROMPT_GIT_BRANCH_SYMBOL",
    "SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR",
    "SLICK_PROMPT_GIT_FETCH",
    "SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR",
    "SLICK_PROMPT_GIT_MASTER_BRANCH_COLOR",
    "SLICK_PROMPT_GIT_REMOTE_COLOR",
    "SLICK_PROMPT_GIT_REMOTE_AHEAD",
    "SLICK_PROMPT_GIT_REMOTE_BEHIND",
    "SLICK_PROMPT_GIT_STAGED_COLOR",
    "SLICK_PROMPT_GIT_STASH_COLOR",
    "SLICK_PROMPT_GIT_STASH_SYMBOL",
    "SLICK_PROMPT_GIT_WORKTREE_COLOR",
    "SLICK_PROMPT_GIT_WORKTREE_SYMBOL",
    "SLICK_PROMPT_EXIT_CODE",
    "SLICK_PROMPT_GIT_STATUS_COLOR",
    "SLICK_PROMPT_GIT_STATUS_COLORS",
    "SLICK_PROMPT_GIT_STATUS_STYLE",
    "SLICK_PROMPT_SEPARATOR_COLOR",
    "SLICK_PROMPT_GIT_UNAME_COLOR",
    "SLICK_PROMPT_ANSIBLE_COLOR",
    "SLICK_PROMPT_ANSIBLE_SYMBOL",
    "SLICK_PROMPT_K8S_COLOR",
    "SLICK_PROMPT_NON_BREAKING_SPACE",
    "SLICK_PROMPT_PATH_COLOR",
    "SLICK_PROMPT_PYTHON_ENV_COLOR",
    "SLICK_PROMPT_PYTHON_ENV_SYMBOL",
    "SLICK_PROMPT_ROOT_COLOR",
    "SLICK_PROMPT_ROOT_SYMBOL",
    "SLICK_PROMPT_SSH_COLOR",
    "SLICK_PROMPT_SYMBOL",
    "SLICK_PROMPT_SYMBOL_COLOR",
    "SLICK_PROMPT_TIME_ELAPSED_COLOR",
    "SLICK_PROMPT_TIME_ELAPSED_SYMBOL",
    "SLICK_PROMPT_TOOLBOX_COLOR",
    "SLICK_PROMPT_TRANSIENT",
    "SLICK_PROMPT_TOOLBOX_SYMBOL",
    "SLICK_PROMPT_VICMD_COLOR",
    "SLICK_PROMPT_VICMD_SYMBOL",
    "SLICK_PROMPT_SHORT_CONTEXT",
    "SLICK_PROMPT_SHORT_PATH",
    "SLICK_PROMPT_SHORT_TIMESTAMP",
];

const OPTIONAL_EMPTY_ENV_VARS: &[&str] = &[];

#[test]
fn test_get_env_returns_non_empty_defaults() {
    if settings_are_inherited() {
        return;
    }
    assert_ne!(get_env("SLICK_PROMPT_SYMBOL"), "");
    assert_ne!(get_env("SLICK_PROMPT_ROOT_SYMBOL"), "");
    assert_ne!(get_env("SLICK_PROMPT_VICMD_SYMBOL"), "");
}

#[test]
fn test_get_env_git_remote_symbols_exist() {
    if settings_are_inherited() {
        return;
    }
    assert_ne!(get_env("SLICK_PROMPT_GIT_REMOTE_AHEAD"), "");
    assert_ne!(get_env("SLICK_PROMPT_GIT_REMOTE_BEHIND"), "");
    assert_ne!(get_env("SLICK_PROMPT_GIT_AUTH_SYMBOL"), "");
    assert_ne!(get_env("SLICK_PROMPT_TOOLBOX_SYMBOL"), "");
}

#[test]
fn test_get_env_color_values_are_numeric_or_named() {
    if settings_are_inherited() {
        return;
    }
    let colors = [
        "SLICK_PROMPT_AWS_COLOR",
        "SLICK_PROMPT_DEVPOD_COLOR",
        "SLICK_PROMPT_ERROR_COLOR",
        "SLICK_PROMPT_GIT_BRANCH_COLOR",
        "SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR",
        "SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR",
        "SLICK_PROMPT_GIT_MASTER_BRANCH_COLOR",
        "SLICK_PROMPT_GIT_STATUS_COLOR",
        "SLICK_PROMPT_K8S_COLOR",
        "SLICK_PROMPT_PATH_COLOR",
        "SLICK_PROMPT_PYTHON_ENV_COLOR",
        "SLICK_PROMPT_ROOT_COLOR",
        "SLICK_PROMPT_SSH_COLOR",
        "SLICK_PROMPT_SYMBOL_COLOR",
        "SLICK_PROMPT_TOOLBOX_COLOR",
    ];

    for color_var in &colors {
        let val = get_env(color_var);
        assert!(!val.is_empty(), "{color_var} should not be empty");
        assert_ne!(val, "??", "{color_var} should be a valid config");
    }
}

#[test]
fn test_get_env_git_fetch_is_boolean() {
    if settings_are_inherited() {
        return;
    }
    let val = get_env("SLICK_PROMPT_GIT_FETCH");
    assert!(val == "0" || val == "1", "GIT_FETCH should be 0 or 1");
}

#[test]
fn test_get_env_transient_is_boolean() {
    if settings_are_inherited() {
        return;
    }
    let val = get_env("SLICK_PROMPT_TRANSIENT");
    assert!(val == "0" || val == "1", "TRANSIENT should be 0 or 1");
}

#[test]
fn test_get_env_max_exec_time_is_numeric() {
    if settings_are_inherited() {
        return;
    }
    let val = get_env("SLICK_PROMPT_CMD_MAX_EXEC_TIME");
    assert!(
        val.parse::<u64>().is_ok(),
        "CMD_MAX_EXEC_TIME should be numeric"
    );
}

#[test]
fn test_get_env_cursor_shape_is_supported() {
    if settings_are_inherited() {
        return;
    }
    let val = get_env("SLICK_PROMPT_CURSOR_SHAPE");
    assert!(
        matches!(val, "dynamic" | "0" | "1" | "2" | "3" | "4" | "5" | "6"),
        "CURSOR_SHAPE should be dynamic or a supported DECSCUSR value"
    );
}

#[test]
fn test_get_env_special_chars() {
    if settings_are_inherited() {
        return;
    }
    let nbsp = get_env("SLICK_PROMPT_NON_BREAKING_SPACE");
    assert_eq!(nbsp.chars().count(), 1);

    let toolbox_symbol = get_env("SLICK_PROMPT_TOOLBOX_SYMBOL");
    assert_eq!(toolbox_symbol, "\u{f09ac}");

    let git_auth_symbol = get_env("SLICK_PROMPT_GIT_AUTH_SYMBOL");
    assert_eq!(git_auth_symbol, "\u{f456}");

    assert_eq!(get_env("SLICK_PROMPT_GIT_REMOTE_AHEAD"), "\u{f176}");
    assert_eq!(get_env("SLICK_PROMPT_GIT_REMOTE_BEHIND"), "\u{f175}");

    let devpod_symbol = get_env("SLICK_PROMPT_DEVPOD_SYMBOL");
    assert_eq!(devpod_symbol, "");

    let git_branch_symbol = get_env("SLICK_PROMPT_GIT_BRANCH_SYMBOL");
    assert_eq!(git_branch_symbol, "");

    let git_branch_symbol_color = get_env("SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR");
    assert_eq!(git_branch_symbol_color, "#A6DA95");
}

#[test]
fn test_all_env_vars_have_defaults() {
    if settings_are_inherited() {
        return;
    }
    for var in ALL_ENV_VARS {
        let value = get_env(var);
        assert_ne!(value, "??", "{var} should resolve to a known default");
        if !OPTIONAL_EMPTY_ENV_VARS.contains(var) {
            assert!(!value.is_empty(), "{var} should have a default value");
        }
    }
}

#[test]
fn test_get_env_unknown_vars_return_question_marks() {
    assert_eq!(get_env("UNKNOWN_VAR"), "??");
    assert_eq!(get_env("DOES_NOT_EXIST"), "??");
    assert_eq!(get_env(""), "??");
}
