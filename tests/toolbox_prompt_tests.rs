//! Tests for Toolbx prompt marker rendering.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

mod common;

use std::fs;
use tempfile::tempdir;

fn prompt_data(branch: &str, status: &str) -> String {
    format!(
        r#"{{"action":"","auth_failed":false,"branch":"{branch}","remote":[],"staged":false,"status":"{status}","u_name":""}}"#,
    )
}

#[test]
fn test_detached_label_keeps_the_configured_branch_symbol_and_color() {
    let render = |data: &str, flags: &[&str]| {
        let output = common::slick_command()
            .env("SLICK_PROMPT_GIT_BRANCH_SYMBOL", "BRANCH")
            .env("SLICK_PROMPT_GIT_BRANCH_COLOR", "3")
            .args(["prompt", "-d", data])
            .args(flags)
            .output()
            .expect("render prompt");
        assert!(output.status.success());
        String::from_utf8(output.stdout).expect("UTF-8 prompt")
    };
    let data = r#"{"branch":"HEAD","detached_commit":"a31c42f","linked_worktrees":1}"#;
    for flags in [&[][..], &["--transient"][..]] {
        let prompt = render(data, flags);
        assert!(
            prompt.contains("BRANCH %F{3}detached @ a31c42f "),
            "{prompt}"
        );
    }
    assert!(render(data, &[]).contains("detached @ a31c42f %F{#8BD5CA}1"));
    let named = r#"{"branch":"feature/login","linked_worktrees":1}"#;
    assert!(render(named, &[]).contains("BRANCH %F{3}feature/login %F{#8BD5CA}1"));
}

#[test]
fn test_linked_worktree_count_in_rendered_prompt() {
    let render = |data: &str, settings: &[(&str, &str)]| {
        let output = common::slick_command()
            .args(["prompt", "-d", data])
            .envs(settings.iter().copied())
            .output()
            .expect("render worktree marker");
        assert!(output.status.success());
        String::from_utf8(output.stdout).expect("UTF-8 prompt")
    };
    let data = r#"{"branch":"main","linked_worktrees":2}"#;
    assert!(render(data, &[]).contains("main %F{#8BD5CA}\u{ec7e}2\n"));
    assert!(render(data, &[("SLICK_PROMPT_PLAIN", "1")]).contains("main wt:2 "));
    assert!(render(data, &[("SLICK_PROMPT_GIT_WORKTREE_SYMBOL", "")]).contains("main\n"));
    assert!(render(data, &[("SLICK_PROMPT_THEME", "classic")]).contains("main\n"));
    let classic = render(
        data,
        &[
            ("SLICK_PROMPT_THEME", "classic"),
            ("SLICK_PROMPT_GIT_WORKTREE_SYMBOL", "wt:"),
        ],
    );
    assert!(classic.contains("main %F{6}wt:2\n"), "{classic:?}");
    assert!(
        render(
            data,
            &[
                ("SLICK_PROMPT_GIT_WORKTREE_SYMBOL", "W"),
                ("SLICK_PROMPT_GIT_WORKTREE_COLOR", "3")
            ]
        )
        .contains("%F{3}W2\n")
    );
    for single in [
        r#"{"branch":"main"}"#,
        r#"{"branch":"main","linked_worktrees":0}"#,
    ] {
        let prompt = render(single, &[]);
        assert!(prompt.contains("main\n"));
    }
}

#[test]
fn test_openbao_target_precedence_and_redaction() {
    let render = |bao: &str, vault: &str, plain: &str| {
        let output = common::slick_command()
            .arg("prompt")
            .env("BAO_ADDR", bao)
            .env("VAULT_ADDR", vault)
            .env("SLICK_PROMPT_PLAIN", plain)
            .output()
            .expect("render OpenBao target");
        assert!(output.status.success());
        assert_eq!(output.stderr.as_slice(), b"");
        String::from_utf8(output.stdout).expect("UTF-8 prompt")
    };
    let prod = "https://secret-user:secret-pass@vault.prod.example:8200/secret-path?q=secret-query#secret-fragment";
    let dev = "https://vault.dev.example";
    for (plain, marker) in [("0", "󰒙"), ("1", "bao")] {
        let prompt = render(prod, dev, plain);
        assert!(prompt.contains(&format!("({marker} vault.prod.example:8200)")));
        assert!(!prompt.contains("secret") && !prompt.contains("vault.dev"));
        assert!(render("", dev, plain).contains(&format!("({marker} vault.dev.example)")));
        assert!(!render("", "", plain).contains(&format!("({marker}")));
    }
}

#[test]
fn test_openbao_shield_in_short_context_and_text_fallbacks() {
    for (setting, value, expected) in [
        ("SLICK_PROMPT_SHORT_CONTEXT", "1", "%F{#7EE6C3}(󰒙)"),
        ("SLICK_PROMPT_THEME", "classic", "%F{7}(bao vault.dev)"),
        ("SLICK_PROMPT_BAO_SYMBOL", "", "%F{#7EE6C3}(bao vault.dev)"),
    ] {
        let output = common::slick_command()
            .arg("prompt")
            .env("VAULT_ADDR", "https://vault.dev")
            .env("SLICK_PROMPT_PLAIN", "0")
            .env(setting, value)
            .output()
            .expect("render OpenBao marker");
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
    }
}

#[test]
fn test_short_path_preserves_non_utf8_directory() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let home = tempdir().expect("home");
    let dir = home.path().join(OsStr::from_bytes(b"bad\xff"));
    match fs::create_dir(&dir) {
        Ok(()) => {}
        // Some filesystems only accept Unicode filenames.
        Err(error) if matches!(error.raw_os_error(), Some(libc::EILSEQ | libc::EINVAL)) => return,
        Err(error) => panic!("create non-UTF-8 test directory: {error}"),
    }
    let output = common::slick_command()
        .arg("prompt")
        .current_dir(dir)
        .env("HOME", home.path())
        .env("SLICK_PROMPT_SHORT_PATH", "1")
        .output()
        .expect("run slick");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("~/bad�"));
}

fn prompt_data_with_branch(branch: &str) -> String {
    prompt_data(branch, "")
}

#[test]
fn test_ansible_marker_uses_only_a_local_config_file() {
    let project = tempdir().expect("create project");
    let roles = project.path().join("roles");
    fs::create_dir(&roles).expect("create roles directory");
    fs::write(project.path().join("ansible.cfg"), "").expect("create local Ansible config");

    let render = |cwd: &std::path::Path, inventory: &str| {
        let output = common::slick_command()
            .arg("prompt")
            .current_dir(cwd)
            .env("ANSIBLE_INVENTORY", inventory)
            .output()
            .expect("run slick");
        assert!(output.status.success());
        String::from_utf8(output.stdout).expect("UTF-8 prompt")
    };

    assert!(render(project.path(), "").contains("(󱂚)"));
    assert!(render(project.path(), "inventory/prod.yml").contains("(󱂚 prod.yml)"));
    assert!(!render(&roles, "").contains("󱂚"));
    fs::create_dir(roles.join("ansible.cfg")).expect("create directory named ansible.cfg");
    assert!(!render(&roles, "").contains("󱂚"));
}

fn write_toolbox_metadata() -> (tempfile::TempDir, String, String) {
    let tempdir = tempdir().expect("tempdir should be created");
    let toolboxenv_path = tempdir.path().join(".toolboxenv");
    let containerenv_path = tempdir.path().join(".containerenv");

    fs::write(&toolboxenv_path, "").expect("toolboxenv should be written");
    fs::write(
        &containerenv_path,
        "engine=\"podman\"\nname=\"codex\"\nid=\"abc\"\n",
    )
    .expect("containerenv should be written");

    (
        tempdir,
        toolboxenv_path.display().to_string(),
        containerenv_path.display().to_string(),
    )
}

#[test]
fn test_toolbox_marker_renders_with_default_symbol_before_path() {
    let (_tempdir, toolboxenv_path, containerenv_path) = write_toolbox_metadata();

    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("SLICK_TEST_TOOLBOXENV_PATH", &toolboxenv_path)
        .env("SLICK_TEST_CONTAINERENV_PATH", &containerenv_path)
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let marker_index = stdout
        .find("(󰦬 codex)")
        .expect("toolbox marker should be present");
    let path_index = stdout.find("%~").expect("path marker should be present");

    assert!(marker_index < path_index);
}

#[test]
fn test_toolbox_marker_uses_custom_symbol_and_color() {
    let (_tempdir, toolboxenv_path, containerenv_path) = write_toolbox_metadata();

    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("SLICK_PROMPT_TOOLBOX_SYMBOL", "📦")
        .env("SLICK_PROMPT_TOOLBOX_COLOR", "42")
        .env("SLICK_TEST_TOOLBOXENV_PATH", &toolboxenv_path)
        .env("SLICK_TEST_CONTAINERENV_PATH", &containerenv_path)
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("%F{42}(📦 codex) "));
}

#[test]
fn test_toolbox_marker_is_absent_without_toolbox_metadata() {
    let tempdir = tempdir().expect("tempdir should be created");
    let missing_toolboxenv = tempdir.path().join(".missing-toolboxenv");
    let missing_containerenv = tempdir.path().join(".missing-containerenv");

    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("SLICK_PROMPT_TOOLBOX_SYMBOL", "📦")
        .env("SLICK_TEST_TOOLBOXENV_PATH", missing_toolboxenv)
        .env("SLICK_TEST_CONTAINERENV_PATH", missing_containerenv)
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("📦"));
    assert!(!stdout.contains("codex"));
}

#[test]
fn test_toolbox_marker_precedes_virtual_env_marker() {
    let (_tempdir, toolboxenv_path, containerenv_path) = write_toolbox_metadata();

    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("VIRTUAL_ENV", "/tmp/venvs/project")
        .env("SLICK_TEST_TOOLBOXENV_PATH", &toolboxenv_path)
        .env("SLICK_TEST_CONTAINERENV_PATH", &containerenv_path)
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let toolbox_index = stdout
        .find("(󰦬 codex)")
        .expect("toolbox marker should be present");
    let venv_index = stdout
        .find("(󰌠 project)")
        .expect("virtualenv marker should be present");

    assert!(toolbox_index < venv_index);
}

#[test]
fn test_devpod_marker_renders_before_path() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("DEVPOD", "true")
        .env("DEVPOD_WORKSPACE_ID", "hfile")
        .env_remove("SLICK_PROMPT_DEVPOD_SYMBOL")
        .env_remove("SLICK_PROMPT_DEVPOD_COLOR")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let marker_index = stdout
        .find("( hfile)")
        .expect("devpod marker should be present");
    let path_index = stdout.find("%~").expect("path marker should be present");

    assert!(marker_index < path_index);
    assert!(stdout.contains("%F{#B4A7FF}( hfile) "));
}

#[test]
fn test_devpod_marker_uses_custom_symbol_and_color() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("DEVPOD", "true")
        .env("DEVPOD_WORKSPACE_ID", "hfile")
        .env("SLICK_PROMPT_DEVPOD_SYMBOL", "🧪")
        .env("SLICK_PROMPT_DEVPOD_COLOR", "42")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("%F{42}(🧪 hfile) "));
}

#[test]
fn test_sshpod_uses_its_own_marker() {
    let render = |settings: &[(&str, &str)]| {
        let output = common::slick_command()
            .arg("prompt")
            .envs(settings.iter().copied())
            .output()
            .expect("render workspace marker");
        assert!(output.status.success());
        String::from_utf8(output.stdout).expect("UTF-8 prompt")
    };
    let sshpod = ("SSHPOD", "true");
    let workspace = ("SSHPOD_WORKSPACE_ID", "demo");
    let prompt = render(&[
        sshpod,
        workspace,
        ("DEVPOD_WORKSPACE_ID", "hfile"),
        ("SLICK_PROMPT_DEVPOD_SYMBOL", "📦"),
        ("SLICK_PROMPT_DEVPOD_COLOR", "42"),
    ]);
    let marker = prompt
        .find("%F{#818CF8}(%F{#7596F0}\u{f8000}")
        .expect("workspace marker");
    let path = prompt.find("%~").expect("path marker");
    assert!(marker < path);
    assert!(prompt.contains("%F{#2DD4BF}) "));
    let prompt = render(&[
        sshpod,
        workspace,
        ("SLICK_PROMPT_SSHPOD_SYMBOL", "🧪"),
        ("SLICK_PROMPT_SSHPOD_COLOR", "42"),
    ]);
    assert!(prompt.contains("%F{42}(🧪 demo) "));
    assert!(render(&[sshpod, workspace, ("SLICK_PROMPT_PLAIN", "1")]).contains("(sshpod demo)"));
    assert!(
        render(&[sshpod, workspace, ("SLICK_PROMPT_THEME", "classic")])
            .contains("%F{7}(sshpod demo) ")
    );
    assert!(
        render(&[
            sshpod,
            workspace,
            ("SLICK_PROMPT_SSHPOD_SYMBOL", ""),
            ("SLICK_PROMPT_SSHPOD_COLOR", "#2DD4BF"),
        ])
        .contains("%F{#2DD4BF}(sshpod demo)")
    );
    assert!(
        render(&[sshpod, workspace, ("SLICK_PROMPT_SHORT_CONTEXT", "1")]).contains("(\u{f8000})")
    );
    assert!(render(&[sshpod]).contains("(\u{f8000})"));
    assert!(render(&[sshpod, workspace, ("SLICK_PROMPT_SSHPOD_SYMBOL", "")]).contains(""));
    assert!(render(&[sshpod, ("SLICK_PROMPT_PLAIN", "1")]).contains("(sshpod)"));
    assert!(!render(&[workspace]).contains('\u{f8000}'));
    let prompt = render(&[
        sshpod,
        workspace,
        ("DEVPOD", "true"),
        ("DEVPOD_WORKSPACE_ID", "hfile"),
    ]);
    assert!(prompt.contains("%F{#B4A7FF}( hfile) %F{#818CF8}("));
    let prompt = render(&[
        sshpod,
        ("SSHPOD_WORKSPACE_ID", "cafe\u{301}%"),
        ("SLICK_PROMPT_SSHPOD_SYMBOL", "👩‍💻"),
    ]);
    assert!(prompt.contains("👩‍💻"));
    assert!(prompt.contains("e\u{301}"));
    assert!(prompt.contains("%%%F{#2DD4BF})"));
}

#[test]
fn test_workspace_markers_replace_the_ssh_host() {
    for (active, workspace_id, marker) in [
        ("SSHPOD", "SSHPOD_WORKSPACE_ID", "sshpod"),
        ("DEVPOD", "DEVPOD_WORKSPACE_ID", "devpod"),
    ] {
        assert_ssh_prompt_identity(
            &[
                ("SSH_CONNECTION", "192.0.2.1 54321 192.0.2.2 22"),
                (active, "true"),
                (workspace_id, "infra"),
            ],
            false,
            &format!("({marker} infra) "),
        );
        assert_ssh_prompt_identity(
            &[
                ("SSH_CONNECTION", "192.0.2.1 54321 192.0.2.2 22"),
                (active, "true"),
                ("SLICK_PROMPT_SHORT_CONTEXT", "1"),
            ],
            false,
            &format!("({marker}) "),
        );
    }
}

#[test]
fn test_unknown_ssh_peer_omits_host_with_or_without_a_workspace_marker() {
    let connection = ("SSH_CONNECTION", "UNKNOWN 65535 UNKNOWN 65535");
    assert_ssh_prompt_identity(&[connection], false, "");
    assert_ssh_prompt_identity(
        &[
            connection,
            ("SSHPOD", "true"),
            ("SSHPOD_WORKSPACE_ID", "infra"),
        ],
        false,
        "(sshpod infra) ",
    );
}

#[test]
fn test_regular_ssh_keeps_the_host_when_workspace_markers_are_inactive() {
    let connection = ("SSH_CONNECTION", "2001:db8::1 54321 2001:db8::2 22");
    assert_ssh_prompt_identity(&[connection], true, "");
    assert_ssh_prompt_identity(
        &[
            connection,
            ("SSHPOD_WORKSPACE_ID", "infra"),
            ("DEVPOD_WORKSPACE_ID", "demo"),
            ("SSHPOD", ""),
        ],
        true,
        "",
    );
}

fn assert_ssh_prompt_identity(envs: &[(&str, &str)], show_host: bool, marker: &str) {
    let root = uzers::get_current_uid() == 0;
    for (args, plain) in [(&[][..], "0"), (&["--transient"][..], "0"), (&[][..], "1")] {
        let output = common::slick_command()
            .arg("prompt")
            .args(args)
            .env("SLICK_PROMPT_PLAIN", plain)
            .env("SLICK_PROMPT_CURSOR_SHAPE", "")
            .env("SLICK_PROMPT_ROOT_COLOR", "1")
            .env("SLICK_PROMPT_SSH_COLOR", "8")
            .env("SLICK_PROMPT_SSHPOD_SYMBOL", "")
            .env("SLICK_PROMPT_DEVPOD_SYMBOL", "devpod")
            .env("SLICK_PROMPT_SSHPOD_COLOR", "6")
            .env("SLICK_PROMPT_DEVPOD_COLOR", "6")
            .env("SLICK_PROMPT_PATH_COLOR", "7")
            .envs(envs.iter().copied())
            .output()
            .expect("render SSH prompt");
        assert!(output.status.success());
        let prompt = String::from_utf8(output.stdout).expect("UTF-8 prompt");
        let identity = match (plain == "1", root, show_host) {
            (true, _, true) => "%n@%m ",
            (true, true, false) => "%n ",
            (false, true, true) => "%F{1}%n%F{8}@%m ",
            (false, false, true) => "%F{8}%n@%m ",
            (false, true, false) => "%F{1}%n ",
            (_, false, false) => "",
        };
        let prefix = if plain == "1" {
            format!("{identity}{marker}%~")
        } else {
            let marker_color = if marker.is_empty() { "" } else { "%F{6}" };
            format!("{identity}{marker_color}{marker}%F{{7}}%~")
        };
        assert!(
            prompt.starts_with(&prefix),
            "expected {prefix:?}, got {prompt:?} with {envs:?} and {args:?}"
        );
    }
}

#[test]
fn test_devpod_marker_precedes_virtual_env_marker() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("DEVPOD", "true")
        .env("DEVPOD_WORKSPACE_ID", "hfile")
        .env("VIRTUAL_ENV", "/tmp/venvs/project")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let devpod_index = stdout
        .find("( hfile)")
        .expect("devpod marker should be present");
    let venv_index = stdout
        .find("(󰌠 project)")
        .expect("virtualenv marker should be present");

    assert!(devpod_index < venv_index);
}

#[test]
fn test_virtualenv_marker_uses_configured_color() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("VIRTUAL_ENV", "/tmp/venvs/project")
        .env("SLICK_PROMPT_PYTHON_ENV_COLOR", "42")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("%F{42}(󰌠 project) "));
}

#[test]
fn test_git_branch_renders_with_default_symbol() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args([
            "prompt",
            "-e",
            "0",
            "-r",
            "0",
            "-k",
            "main",
            "-d",
            &prompt_data_with_branch("feature/test"),
        ])
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(
        "%F{#A6DA95} %F{#F4BF75}feature/test
"
    ));
}

#[test]
fn test_git_branch_symbol_can_be_disabled_with_empty_string() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args([
            "prompt",
            "-e",
            "0",
            "-r",
            "0",
            "-k",
            "main",
            "-d",
            &prompt_data_with_branch("main"),
        ])
        .env("SLICK_PROMPT_GIT_BRANCH_SYMBOL", "")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(
        "%F{#E5484D}main
"
    ));
    assert!(!stdout.contains(" main"));
}

#[test]
fn test_git_branch_renders_with_custom_symbol() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args([
            "prompt",
            "-e",
            "0",
            "-r",
            "0",
            "-k",
            "main",
            "-d",
            &prompt_data_with_branch("main"),
        ])
        .env("SLICK_PROMPT_GIT_BRANCH_SYMBOL", "git:")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(
        "%F{#A6DA95}git: %F{#E5484D}main
"
    ));
}

#[test]
fn test_git_branch_symbol_uses_custom_color() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args([
            "prompt",
            "-e",
            "0",
            "-r",
            "0",
            "-k",
            "main",
            "-d",
            &prompt_data_with_branch("feature/test"),
        ])
        .env("SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR", "42")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(
        "%F{42} %F{#F4BF75}feature/test
"
    ));
}

#[test]
fn test_git_main_branch_color_prefers_main_env_var() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args([
            "prompt",
            "-e",
            "0",
            "-r",
            "0",
            "-k",
            "main",
            "-d",
            &prompt_data_with_branch("main"),
        ])
        .env("SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR", "42")
        .env("SLICK_PROMPT_GIT_MASTER_BRANCH_COLOR", "160")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(
        "%F{#A6DA95} %F{42}main
"
    ));
}

#[test]
fn test_git_main_branch_color_falls_back_to_master_env_var() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args([
            "prompt",
            "-e",
            "0",
            "-r",
            "0",
            "-k",
            "main",
            "-d",
            &prompt_data_with_branch("main"),
        ])
        .env("SLICK_PROMPT_GIT_MASTER_BRANCH_COLOR", "99")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(
        "%F{#A6DA95} %F{99}main
"
    ));
}

#[test]
fn test_pyenv_marker_renders_with_python_env_color() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("PYENV_VERSION", "3.12.1/envs/project")
        .env("SLICK_PROMPT_PYTHON_ENV_COLOR", "99")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("%F{99}(󰌠 project) "));
}

#[test]
fn test_pipenv_marker_keeps_internal_hyphens() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("PIPENV_ACTIVE", "1")
        .env("VIRTUAL_ENV", "/tmp/venvs/my-app-a1b2c3d4")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("(󰌠 my-app) "));
    assert!(!stdout.contains("(my) "));
}

#[test]
fn test_python_env_color_falls_back_to_legacy_pipenv_color() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("PIPENV_ACTIVE", "1")
        .env("PIPENV_ACTIVE_COLOR", "88")
        .env("VIRTUAL_ENV", "/tmp/venvs/project-a1b2c3d4")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("%F{88}(󰌠 project) "));
}

#[test]
fn test_pyenv_system_only_marker_is_suppressed() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("PYENV_VERSION", "system")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("(system) "));
}

#[test]
fn test_pyenv_marker_uses_first_real_entry() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("PYENV_VERSION", "system:3.12.1/envs/project")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("(󰌠 project) "));
    assert!(!stdout.contains("(system) "));
}

#[test]
fn test_pyenv_color_does_not_fall_back_to_legacy_pipenv_color() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("PYENV_VERSION", "3.12.1/envs/project")
        .env("PIPENV_ACTIVE_COLOR", "88")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("%F{#FFD43B}(󰌠 project) "));
    assert!(!stdout.contains("%F{88}(󰌠 project) "));
}

#[test]
fn test_transient_prompt_renders_single_line_with_timestamp() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args([
            "prompt",
            "--transient",
            "--transient-timestamp",
            "2026-04-04T16:12:03+02:00",
            "-e",
            "0",
            "-r",
            "1",
            "-k",
            "main",
            "-d",
            &prompt_data("feature/test", "M 10"),
        ])
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("%F{#7C8597}2026-04-04T16:12:03+02:00 "));
    assert!(stdout.contains("%F{#7DBFE8}%~ %F{#A6DA95} %F{#F4BF75}feature/test %F{#FF6B6B}$"));
    assert!(!stdout.contains("[M 10]"));
    assert!(!stdout.contains('\n'));
}

#[test]
fn test_transient_prompt_renders_single_line_with_short_timestamp() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args([
            "prompt",
            "--transient",
            "--transient-timestamp",
            "16:12:03",
            "-e",
            "0",
            "-r",
            "1",
            "-k",
            "main",
            "-d",
            &prompt_data("feature/test", "M 10"),
        ])
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("%F{#7C8597}16:12:03 "));
    assert!(stdout.contains("%F{#7DBFE8}%~ %F{#A6DA95} %F{#F4BF75}feature/test %F{#FF6B6B}$"));
    assert!(!stdout.contains("[M 10]"));
    assert!(!stdout.contains('\n'));
}

#[test]
fn test_transient_prompt_keeps_context_markers_but_stays_compact() {
    let (_tempdir, toolboxenv_path, containerenv_path) = write_toolbox_metadata();

    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args([
            "prompt",
            "--transient",
            "--transient-timestamp",
            "2026-04-04T16:12:03+02:00",
            "-e",
            "0",
            "-r",
            "0",
            "-k",
            "main",
            "-d",
            &prompt_data_with_branch("develop"),
        ])
        .env("VIRTUAL_ENV", "/tmp/venvs/project")
        .env("SLICK_TEST_TOOLBOXENV_PATH", &toolboxenv_path)
        .env("SLICK_TEST_CONTAINERENV_PATH", &containerenv_path)
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("%F{#F4DBD6}(󰦬 codex) "));
    assert!(stdout.contains("%F{#FFD43B}(󰌠 project) "));
    assert!(!stdout.contains("[staged]"));
    assert!(!stdout.contains('\n'));
}

#[test]
fn test_aws_marker_renders_before_path_with_profile() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("AWS_PROFILE", "prod")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let aws_index = stdout
        .find("(󰸏 prod)")
        .expect("aws marker should be present");
    let path_index = stdout.find("%~").expect("path marker should be present");

    assert!(aws_index < path_index);
    assert!(stdout.contains("%F{#FF9900}(󰸏 prod) "));
}

#[test]
fn test_missing_kubeconfig_shows_which_file_until_a_context_is_available() {
    let dir = tempdir().expect("temp dir");
    let cluster = dir.path().join("wurzellos-fi-prod-01");
    fs::create_dir(&cluster).expect("create cluster directory");
    let config = cluster.join("kubeconfig");
    let second = dir.path().join("other");
    let paths = std::env::join_paths([&config, &second]).expect("kubeconfig list");
    let render = || {
        let output = common::slick_command()
            .arg("prompt")
            .env("KUBECONFIG", &paths)
            .env("SLICK_PROMPT_PLAIN", "1")
            .output()
            .expect("run slick");
        assert!(output.status.success());
        String::from_utf8(output.stdout).expect("UTF-8 prompt")
    };
    assert!(render().contains("(k8s wurzellos-fi-prod-01/kubeconfig missing)"));
    fs::write(&second, "current-context: dev").expect("write secondary config");
    assert!(render().contains("(k8s dev)"));
    fs::write(&config, "current-context: prod").expect("write primary config");
    assert!(render().contains("(k8s prod)"));
}

#[test]
fn test_k8s_marker_rejects_second_document_after_list() {
    let prompt = render_with_kubeconfig(
        "current-context: dev\nclusters:\n- name: c\n---\ncurrent-context: prod\n",
        &[("SLICK_PROMPT_K8S_SYMBOL", "")],
    );
    assert!(prompt.contains("(k8s kubeconfig)"), "{prompt}");
}

#[test]
fn test_k8s_marker_reads_json_after_whitespace() {
    let prompt = render_with_kubeconfig(
        " \r\n  {\"current-context\":\"dev\"}",
        &[("SLICK_PROMPT_K8S_SYMBOL", "")],
    );
    assert!(prompt.contains("(k8s dev)"), "{prompt}");
}

#[test]
fn test_k8s_marker_renders_kubeconfig_basename_before_path() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env(
            "KUBECONFIG",
            "/nonexistent/dev-cluster:/nonexistent/prod-cluster",
        )
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let k8s_index = stdout
        .find("(󱃾 dev-cluster missing)")
        .expect("k8s marker should be present");
    let path_index = stdout.find("%~").expect("path marker should be present");

    assert!(k8s_index < path_index);
    assert!(stdout.contains("%F{#5B8DEF}(󱃾 dev-cluster missing) "));
}

/// Renders the prompt with `KUBECONFIG` pointing at a file with `content`.
fn render_with_kubeconfig(content: &str, envs: &[(&str, &str)]) -> String {
    let dir = tempdir().expect("temp dir");
    let kubeconfig = dir.path().join("kubeconfig");
    fs::write(&kubeconfig, content).expect("write kubeconfig");

    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .env_remove("SLICK_PROMPT_K8S_FULL_CONTEXT")
        .env_remove("AWS_PROFILE")
        .env_remove("AWS_VAULT")
        .env_remove("VIRTUAL_ENV")
        .env_remove("CONDA_DEFAULT_ENV")
        .env_remove("PYENV_VERSION")
        .env_remove("DEVPOD")
        .env(
            "SLICK_TEST_TOOLBOXENV_PATH",
            "/nonexistent/slick-toolboxenv",
        )
        .env(
            "SLICK_TEST_CONTAINERENV_PATH",
            "/nonexistent/slick-containerenv",
        )
        .env_remove("SLICK_PROMPT_K8S_SYMBOL")
        .env_remove("SLICK_PROMPT_K8S_COLOR")
        .env_remove("SLICK_PROMPT_THEME")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("KUBECONFIG", &kubeconfig)
        .envs(envs.iter().copied())
        .output()
        .expect("Failed to execute slick");
    assert!(output.status.success());
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn test_short_k8s_marker_skips_reading_the_kubeconfig() {
    let dir = tempdir().expect("create temp dir");
    let path = dir.path().join("kubeconfig");
    fs::write(&path, "current-context: prod\n").expect("write kubeconfig");

    // A past access time makes a read observable even on relatime filesystems.
    let accessed = std::time::SystemTime::UNIX_EPOCH;
    fs::File::open(&path)
        .expect("open kubeconfig")
        .set_times(fs::FileTimes::new().set_accessed(accessed))
        .expect("set access time");
    let output = common::slick_command()
        .arg("prompt")
        .env("KUBECONFIG", &path)
        .env("SLICK_PROMPT_SHORT_CONTEXT", "1")
        .env("SLICK_PROMPT_PLAIN", "1")
        .output()
        .expect("render compact prompt");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("(k8s)"));
    assert_eq!(
        fs::metadata(&path)
            .and_then(|m| m.accessed())
            .expect("read access time"),
        accessed
    );
}

#[test]
fn test_k8s_marker_shows_the_current_context() {
    let kubeconfig =
        "apiVersion: v1\ncurrent-context: uk-dev-01-api.example.ts.net\nkind: Config\n";

    // Shortened at the first dot by default.
    let prompt = render_with_kubeconfig(kubeconfig, &[]);
    assert!(
        prompt.contains("%F{#5B8DEF}(\u{f10fe} uk-dev-01-api) "),
        "{prompt:?}"
    );

    let full = render_with_kubeconfig(kubeconfig, &[("SLICK_PROMPT_K8S_FULL_CONTEXT", "1")]);
    assert!(
        full.contains("(\u{f10fe} uk-dev-01-api.example.ts.net) "),
        "{full:?}"
    );

    // The short context form stays the symbol alone.
    let short = render_with_kubeconfig(kubeconfig, &[("SLICK_PROMPT_SHORT_CONTEXT", "1")]);
    assert!(short.contains("%F{#5B8DEF}(\u{f10fe}) "), "{short:?}");

    let text = render_with_kubeconfig(kubeconfig, &[("SLICK_PROMPT_K8S_SYMBOL", "")]);
    assert!(text.contains("(k8s uk-dev-01-api) "), "{text:?}");

    let plain = render_with_kubeconfig(kubeconfig, &[("SLICK_PROMPT_PLAIN", "1")]);
    assert!(plain.starts_with("(k8s uk-dev-01-api) "), "{plain:?}");
}

#[test]
fn test_k8s_marker_falls_back_to_the_file_name_without_a_context() {
    let prompt = render_with_kubeconfig("apiVersion: v1\nkind: Config\n", &[]);
    assert!(prompt.contains("(\u{f10fe} kubeconfig) "), "{prompt:?}");
}

#[test]
fn test_k8s_context_cannot_inject_prompt_sequences() {
    let prompt = render_with_kubeconfig("current-context: \"%F{1}$(id)`x`%n\"\n", &[]);
    // Every metacharacter arrives escaped, so zsh prints the name literally.
    assert!(
        prompt.contains("(\u{f10fe} %%F{1}\\$(id)\\`x\\`%%n) "),
        "{prompt:?}"
    );
}

#[test]
fn test_context_marker_order_includes_aws_and_k8s() {
    let (_tempdir, toolboxenv_path, containerenv_path) = write_toolbox_metadata();

    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env("SLICK_TEST_TOOLBOXENV_PATH", &toolboxenv_path)
        .env("SLICK_TEST_CONTAINERENV_PATH", &containerenv_path)
        .env("DEVPOD", "true")
        .env("DEVPOD_WORKSPACE_ID", "hfile")
        .env("AWS_PROFILE", "prod")
        .env("KUBECONFIG", "/nonexistent/dev-cluster")
        .env("VIRTUAL_ENV", "/tmp/venvs/project")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let toolbox_index = stdout
        .find("(󰦬 codex)")
        .expect("toolbox marker should be present");
    let devpod_index = stdout
        .find("( hfile)")
        .expect("devpod marker should be present");
    let aws_index = stdout
        .find("(󰸏 prod)")
        .expect("aws marker should be present");
    let k8s_index = stdout
        .find("(󱃾 dev-cluster missing)")
        .expect("k8s marker should be present");
    let python_index = stdout
        .find("(󰌠 project)")
        .expect("python marker should be present");

    assert!(toolbox_index < devpod_index);
    assert!(devpod_index < aws_index);
    assert!(aws_index < k8s_index);
    assert!(k8s_index < python_index);
}

#[test]
fn test_transient_prompt_includes_aws_and_k8s_markers() {
    let output = common::slick_command()
        .env("SLICK_PROMPT_AGENT", "0")
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .args([
            "prompt",
            "--transient",
            "--transient-timestamp",
            "2026-04-04T16:12:03+02:00",
            "-e",
            "0",
            "-r",
            "0",
            "-k",
            "main",
            "-d",
            &prompt_data_with_branch("develop"),
        ])
        .env("AWS_REGION", "eu-central-1")
        .env("KUBECONFIG", "/nonexistent/dev-cluster")
        .output()
        .expect("Failed to execute slick");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("%F{#FF9900}(󰸏 eu-central-1) "));
    assert!(stdout.contains("%F{#5B8DEF}(󱃾 dev-cluster missing) "));
    assert!(!stdout.contains('\n'));
}
