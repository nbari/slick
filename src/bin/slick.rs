use clap::{Arg, ArgAction, Command};
use slick::{precmd, prompt};

/// Help of the `prompt` subcommand: every setting with its default value.
const PROMPT_HELP: &str = r#"Builds the prompt, render is affected by this environment vars:

The default values are:

    SLICK_PROMPT_AGENT= (name of the coding agent driving this shell; detected from CODEX_SESSION_ID/CODEX_THREAD_ID, CLAUDECODE and AI_AGENT when unset; 0 hides the marker)
    SLICK_PROMPT_AGENT_COLOR=#A9B1D6
    SLICK_PROMPT_AGENT_SYMBOL=🤖
    SLICK_PROMPT_AGENT_SYMBOLS= (per-agent symbols, e.g. "claude=✳,codex=◎")
    SLICK_PROMPT_AWS_COLOR=#FF9900
    SLICK_PROMPT_AWS_SYMBOL=󰸏 (set to "" for the text form: (aws prod))
    SLICK_PROMPT_CMD_MAX_EXEC_TIME=5
    SLICK_PROMPT_CURSOR_SHAPE=dynamic (2 in command/visual mode, 6 otherwise; empty disables)
    SLICK_PROMPT_DEVPOD_COLOR=#B4A7FF
    SLICK_PROMPT_DEVPOD_SYMBOL=
    SLICK_PROMPT_ERROR_COLOR=#FF6B6B
    SLICK_PROMPT_GIT_ACTION_COLOR=#EED49F
    SLICK_PROMPT_GIT_AUTH_COLOR=#FF6B6B
    SLICK_PROMPT_GIT_AUTH_SYMBOL=
    SLICK_PROMPT_GIT_BRANCH_COLOR=#F4BF75
    SLICK_PROMPT_GIT_BRANCH_SYMBOL= (set to "" to disable)
    SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR=#A6DA95
    SLICK_PROMPT_GIT_FETCH=1 (if set to 0 disables git fetch)
    SLICK_PROMPT_GIT_FETCH_INTERVAL=60 (minimum seconds between background fetches per repository; 0 fetches on every prompt)
    SLICK_PROMPT_GIT_FETCH_TIMEOUT=5 (seconds to wait for the background git fetch)
    SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR=#E5484D
    SLICK_PROMPT_GIT_MASTER_BRANCH_COLOR=#E5484D (deprecated fallback)
    SLICK_PROMPT_GIT_OFFLINE_COLOR=#EED49F
    SLICK_PROMPT_GIT_OFFLINE_SYMBOL=󰌙 (shown when the remote cannot be reached)
    SLICK_PROMPT_GIT_REMOTE_COLOR=#8BD5CA
    SLICK_PROMPT_GIT_REMOTE_AHEAD=
    SLICK_PROMPT_GIT_REMOTE_BEHIND=
    SLICK_PROMPT_GIT_STAGED_COLOR=#CDD6F4
    SLICK_PROMPT_GIT_STASH_COLOR=#F5A97F
    SLICK_PROMPT_GIT_STASH_SYMBOL= (shown before the number of stashes; set to "" to hide the count)
    SLICK_PROMPT_GIT_WORKTREE_COLOR=#8BD5CA
    SLICK_PROMPT_GIT_WORKTREE_SYMBOL= (prefix for the linked worktree count, empty to hide)
    SLICK_PROMPT_EXIT_CODE=1 (shows the exit status of a failed command before the prompt symbol; 0 to disable)
    SLICK_PROMPT_GIT_STATUS_COLOR=#C6A0F6 (the letters style, and any kind missing from the list below)
    SLICK_PROMPT_GIT_STATUS_STYLE=signs (signs: ~1 +2 -3 ?4 staged | ⇣2, no brackets; letters: [M 1 A 2 D 3 ?? 4] ⇣2 [staged])
    SLICK_PROMPT_SEPARATOR_COLOR=#4A5263 (the | between the local git details, the remote ones and the elapsed time in the signs style)
    SLICK_PROMPT_GIT_STATUS_COLORS=conflict=#FF6B6B,modified=#EED49F,added=#A6DA95,deleted=#FF6B6B,renamed=#7DBFE8,untracked=#7C8597
    SLICK_PROMPT_BAO_COLOR=#7EE6C3
    SLICK_PROMPT_BAO_SYMBOL=󰒙 (set to "" for the text form: (bao host:port))
    SLICK_PROMPT_ANSIBLE_COLOR=#FF5F5F
    SLICK_PROMPT_ANSIBLE_SYMBOL=󱂚 (set to "" for the text form: (ansible))
    SLICK_PROMPT_K8S_COLOR=#5B8DEF
    SLICK_PROMPT_K8S_SYMBOL=󱃾 (set to "" for the text form: (k8s dev-cluster))
    SLICK_PROMPT_K8S_FULL_CONTEXT=0 (if set to 1 shows the context name unshortened, up to 64 characters)
    SLICK_PROMPT_GIT_UNAME_COLOR=#7C8597
    SLICK_PROMPT_JOBS=1 (shows running and stopped Zsh jobs on the live prompt; 0 to disable)
    SLICK_PROMPT_JOBS_COLOR=#E990A9
    SLICK_PROMPT_JOBS_SYMBOL= (empty uses the text form)
    SLICK_PROMPT_NON_BREAKING_SPACE="\u{a0}"
    SLICK_PROMPT_PATH_COLOR=#7DBFE8
    SLICK_PROMPT_PLAIN=auto (one-line prompt without colours or escape codes; auto enables it when an agent is detected, 1 forces it, 0 disables it)
    SLICK_PROMPT_PYTHON_ENV_COLOR=#FFD43B
    SLICK_PROMPT_PYTHON_ENV_SYMBOL=󰌠 (set to "" for the text form: (project))
    SLICK_PROMPT_ROOT_COLOR=#FF6B6B
    SLICK_PROMPT_ROOT_SYMBOL=#
    SLICK_PROMPT_SSH_COLOR=#7C8597
    SLICK_PROMPT_SSHPOD_COLOR=gradient (indigo to teal; use a color value for a solid marker)
    SLICK_PROMPT_SSHPOD_SYMBOL=󸀀 (SSHPod Icons, U+F8000; use U+F489 for Octicons or "" for the text form)
    SLICK_PROMPT_SHORT_CONTEXT=0 (if set to 1 shortens context markers to icons/labels)
    SLICK_PROMPT_SHORT_PATH=0 (if set to 1 uses a compact path like ~/p/r/slick)
    SLICK_PROMPT_SHORT_TIMESTAMP=0 (if set to 1 uses %H:%M:%S in transient prompt)
    SLICK_PROMPT_SYMBOL="$"
    SLICK_PROMPT_SYMBOL_COLOR=5 (the terminal's magenta)
    SLICK_PROMPT_THEME= (set to classic for the previous defaults: 256-color codes and plain Unicode symbols, for light themes or terminals without truecolor; explicit settings still win)
    SLICK_PROMPT_TIME_ELAPSED_COLOR=#EED49F
    SLICK_PROMPT_TIME_ELAPSED_SYMBOL= (shown before the elapsed time; set to "" to disable)
    SLICK_PROMPT_TRANSIENT=1
    SLICK_PROMPT_TOOLBOX_COLOR=#F4DBD6
    SLICK_PROMPT_TOOLBOX_SYMBOL=󰦬
    SLICK_PROMPT_VICMD_COLOR=#EED49F
    SLICK_PROMPT_VICMD_SYMBOL=">"
    PIPENV_ACTIVE_COLOR=#FFD43B (legacy fallback)
"#;

fn main() {
    let matches = Command::new("slick")
        .version(env!("CARGO_PKG_VERSION"))
        .long_version(env!("SLICK_LONG_VERSION"))
        .subcommand_required(true)
        .subcommand(
            Command::new("precmd")
                .about("precmd")
                .override_help("Executed before each prompt."),
        )
        .subcommand(
            Command::new("prompt")
                .about("prompt")
                .override_help(PROMPT_HELP)
                .arg(
                    Arg::new("transient")
                        .long("transient")
                        .action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("transient_timestamp")
                        .long("transient-timestamp")
                        .num_args(1),
                )
                .arg(Arg::new("last_return_code").short('r').num_args(1))
                .arg(Arg::new("keymap").short('k').num_args(1))
                .arg(Arg::new("data").short('d').num_args(1))
                .arg(Arg::new("time").short('t').num_args(1))
                .arg(
                    Arg::new("elapsed")
                        .short('e')
                        .num_args(1)
                        .allow_negative_numbers(true),
                ),
        )
        .get_matches();

    match matches.subcommand() {
        Some(("precmd", _)) => run_precmd(),
        Some(("prompt", sub_m)) => prompt::display(sub_m),
        _ => (),
    }
}

#[tokio::main(flavor = "current_thread")]
async fn run_precmd() {
    precmd::render().await;
}
