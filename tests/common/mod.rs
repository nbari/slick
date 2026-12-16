#![allow(clippy::unwrap_used)]
#![allow(dead_code)]

use git2::{Repository, Signature};
use std::process::Command;
use tempfile::TempDir;

pub fn create_test_repo() -> (TempDir, Repository) {
    let dir = TempDir::new().unwrap();
    let repo = Repository::init(dir.path()).unwrap();

    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Test User").unwrap();
    config.set_str("user.email", "test@example.com").unwrap();

    (dir, repo)
}

pub fn create_commit(repo: &Repository, message: &str) {
    let mut index = repo.index().unwrap();
    let tree_id = index.write_tree().unwrap();
    let tree = repo.find_tree(tree_id).unwrap();
    let sig = Signature::now("Test User", "test@example.com").unwrap();

    let parent_commit = repo.head().ok().and_then(|h| h.peel_to_commit().ok());

    if let Some(parent) = parent_commit {
        repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &[&parent])
            .unwrap();
    } else {
        repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &[])
            .unwrap();
    }
}

/// Variables slick reads besides `SLICK_PROMPT_*`: left set in the developer's
/// shell they would change the rendered prompt.
const AMBIENT_VARS: [&str; 14] = [
    "BAO_ADDR",
    "VAULT_ADDR",
    "KUBECONFIG",
    "VIRTUAL_ENV",
    "VIRTUAL_ENV_PROMPT",
    "CONDA_DEFAULT_ENV",
    "PYENV_VERSION",
    "SSH_CONNECTION",
    "_SLICK_PROMPT_JOBS",
    "CLAUDECODE",
    "AI_AGENT",
    "XDG_CACHE_HOME",
    "TOOLBOX_PATH",
    "container",
];
const AMBIENT_PREFIXES: [&str; 9] = [
    "SLICK_PROMPT_",
    "SLICK_PREVIEW_",
    "SLICK_TEST_",
    "AWS_",
    "ANSIBLE_",
    "DEVPOD",
    "SSHPOD",
    "PIPENV_",
    "CODEX_",
];

/// A `slick` command that renders the same in every shell: no setting, context
/// or coding-agent variable is inherited, and no real Toolbx is detected. A
/// test sets what it needs with `.env()`.
pub fn slick_command() -> Command {
    slick_command_env(Command::new(env!("CARGO_BIN_EXE_slick")))
}

/// Gives `command` the environment of [`slick_command`]: for a program that
/// starts slick itself.
pub fn slick_command_env(mut command: Command) -> Command {
    for (name, _) in std::env::vars_os() {
        let inherited = name.to_string_lossy();
        if AMBIENT_VARS.contains(&inherited.as_ref())
            || AMBIENT_PREFIXES
                .iter()
                .any(|prefix| inherited.starts_with(prefix))
        {
            command.env_remove(&name);
        }
    }
    command
        .env(
            "SLICK_TEST_TOOLBOXENV_PATH",
            "/nonexistent/slick-toolboxenv",
        )
        .env(
            "SLICK_TEST_CONTAINERENV_PATH",
            "/nonexistent/slick-containerenv",
        );
    command
}
