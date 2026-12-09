//! Every context marker has a `<ITEM>_COLOR` and `<ITEM>_SYMBOL` pair.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

fn render(envs: &[(&str, &str)]) -> String {
    let mut command = common::slick_command();
    command
        .args(["prompt", "-e", "0", "-r", "0", "-k", "main", "-d", ""])
        .env_clear()
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .env("SLICK_TEST_TOOLBOXENV_PATH", "/nonexistent/toolboxenv")
        .env("SLICK_TEST_CONTAINERENV_PATH", "/nonexistent/containerenv");
    for (key, value) in envs {
        command.env(key, value);
    }
    let output = command.output().expect("slick prompt should run");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("prompt is UTF-8")
}

#[test]
fn test_aws_marker_uses_the_default_symbol() {
    assert!(render(&[("AWS_PROFILE", "prod")]).contains("%F{#FF9900}(󰸏 prod) "));
    // Credentials only: nothing to name, so the symbol stands alone.
    assert!(render(&[("AWS_ACCESS_KEY_ID", "x")]).contains("%F{#FF9900}(󰸏) "));
    assert!(
        render(&[("AWS_PROFILE", "prod"), ("SLICK_PROMPT_SHORT_CONTEXT", "1")])
            .contains("%F{#FF9900}(󰸏) ")
    );
}

#[test]
fn test_aws_marker_symbol_and_color_are_configurable() {
    let prompt = render(&[
        ("AWS_PROFILE", "prod"),
        ("SLICK_PROMPT_AWS_SYMBOL", "AWS"),
        ("SLICK_PROMPT_AWS_COLOR", "208"),
    ]);
    assert!(prompt.contains("%F{208}(AWS prod) "), "{prompt:?}");
}

#[test]
fn test_aws_marker_without_a_symbol_keeps_the_text_form() {
    let text = [("AWS_PROFILE", "prod"), ("SLICK_PROMPT_AWS_SYMBOL", "")];
    assert!(render(&text).contains("%F{#FF9900}(aws prod) "));

    let mut short = text.to_vec();
    short.push(("SLICK_PROMPT_SHORT_CONTEXT", "1"));
    assert!(render(&short).contains("%F{#FF9900}(aws) "));
}

#[test]
fn test_k8s_marker_uses_the_default_symbol() {
    let kubeconfig = [(
        "KUBECONFIG",
        "/nonexistent/dev-cluster:/nonexistent/prod-cluster",
    )];
    assert!(render(&kubeconfig).contains("%F{#5B8DEF}(󱃾 dev-cluster missing) "));
    assert!(render(&[("KUBECONFIG", "/")]).contains("%F{#5B8DEF}(󱃾) "));

    let mut short = kubeconfig.to_vec();
    short.push(("SLICK_PROMPT_SHORT_CONTEXT", "1"));
    assert!(render(&short).contains("%F{#5B8DEF}(󱃾) "));
}

#[test]
fn test_k8s_marker_symbol_and_color_are_configurable() {
    let prompt = render(&[
        ("KUBECONFIG", "/nonexistent/dev-cluster"),
        ("SLICK_PROMPT_K8S_SYMBOL", "☸"),
        ("SLICK_PROMPT_K8S_COLOR", "33"),
    ]);
    assert!(
        prompt.contains("%F{33}(☸ dev-cluster missing) "),
        "{prompt:?}"
    );
}

#[test]
fn test_k8s_marker_without_a_symbol_keeps_the_text_form() {
    let text = [
        ("KUBECONFIG", "/nonexistent/dev-cluster"),
        ("SLICK_PROMPT_K8S_SYMBOL", ""),
    ];
    assert!(render(&text).contains("%F{#5B8DEF}(k8s dev-cluster missing) "));

    let mut short = text.to_vec();
    short.push(("SLICK_PROMPT_SHORT_CONTEXT", "1"));
    assert!(render(&short).contains("%F{#5B8DEF}(k8s) "));
}

#[test]
fn test_ansible_marker_appears_for_any_ansible_variable() {
    assert!(!render(&[]).contains("󱂚"));
    assert!(render(&[("ANSIBLE_REMOTE_USER", "devops")]).contains("%F{#FF5F5F}(󱂚) "));
    // Empty values and look-alike names do not count.
    assert!(!render(&[("ANSIBLE_REMOTE_USER", "")]).contains("󱂚"));
    assert!(!render(&[("ANSIBLEX", "1"), ("MY_ANSIBLE_VAR", "1")]).contains("󱂚"));
}

#[test]
fn test_ansible_marker_names_the_inventory() {
    let inventory = [("ANSIBLE_INVENTORY", "inventory/hosts-prod.yml,extra.yml")];
    assert!(render(&inventory).contains("%F{#FF5F5F}(󱂚 hosts-prod.yml) "));

    let mut short = inventory.to_vec();
    short.push(("SLICK_PROMPT_SHORT_CONTEXT", "1"));
    assert!(render(&short).contains("%F{#FF5F5F}(󱂚) "));
}

#[test]
fn test_ansible_marker_symbol_and_color_are_configurable() {
    let prompt = render(&[
        ("ANSIBLE_CONFIG", "/etc/ansible.cfg"),
        ("SLICK_PROMPT_ANSIBLE_SYMBOL", ""),
        ("SLICK_PROMPT_ANSIBLE_COLOR", "160"),
    ]);
    assert!(prompt.contains("%F{160}(ansible) "), "{prompt:?}");
}

#[test]
fn test_ansible_marker_sits_between_k8s_and_python() {
    let prompt = render(&[
        ("KUBECONFIG", "/nonexistent/dev"),
        ("ANSIBLE_REMOTE_USER", "devops"),
        ("VIRTUAL_ENV", "/tmp/venvs/project"),
    ]);
    let position = |needle: &str| prompt.find(needle).expect(needle);
    assert!(position("(󱃾 dev missing)") < position("(󱂚)"));
    assert!(position("(󱂚)") < position("(󰌠 project)"));
}

#[test]
fn test_python_marker_uses_the_default_symbol() {
    let venv = [("VIRTUAL_ENV", "/tmp/venvs/project")];
    assert!(render(&venv).contains("%F{#FFD43B}(󰌠 project) "));

    let mut short = venv.to_vec();
    short.push(("SLICK_PROMPT_SHORT_CONTEXT", "1"));
    assert!(render(&short).contains("%F{#FFD43B}(󰌠) "));
}

#[test]
fn test_python_marker_symbol_and_color_are_configurable() {
    let prompt = render(&[
        ("VIRTUAL_ENV", "/tmp/venvs/project"),
        ("SLICK_PROMPT_PYTHON_ENV_SYMBOL", "py"),
        ("SLICK_PROMPT_PYTHON_ENV_COLOR", "42"),
    ]);
    assert!(prompt.contains("%F{42}(py project) "), "{prompt:?}");
}

#[test]
fn test_python_marker_without_a_symbol_keeps_the_text_form() {
    let text = [
        ("VIRTUAL_ENV", "/tmp/venvs/project"),
        ("SLICK_PROMPT_PYTHON_ENV_SYMBOL", ""),
    ];
    assert!(render(&text).contains("%F{#FFD43B}(project) "));

    let mut short = text.to_vec();
    short.push(("SLICK_PROMPT_SHORT_CONTEXT", "1"));
    assert!(render(&short).contains("%F{#FFD43B}(py) "));
}

/// A symbol is configuration, not data: prompt escapes in it are the user's
/// choice, but the detected names next to it must stay literal.
#[test]
fn test_marker_names_are_escaped_next_to_symbols() {
    let prompt = render(&[("AWS_PROFILE", "$(id)%n")]);
    assert!(prompt.contains(r"(󰸏 \$(id)%%n) "), "{prompt:?}");
}

#[test]
fn test_every_context_marker_documents_a_color_and_symbol_pair() {
    let help = common::slick_command()
        .args(["prompt", "--help"])
        .output()
        .expect("slick prompt --help should run");
    let help = String::from_utf8_lossy(&help.stdout).into_owned();
    let readme = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))
        .expect("README.md");
    let envrc =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/envrc")).expect("envrc");

    for item in [
        "AGENT",
        "BAO",
        "ANSIBLE",
        "AWS",
        "DEVPOD",
        "K8S",
        "PYTHON_ENV",
        "SSHPOD",
        "TOOLBOX",
    ] {
        for suffix in ["COLOR", "SYMBOL"] {
            let setting = format!("SLICK_PROMPT_{item}_{suffix}");
            assert_ne!(slick::get_env(&setting), "??", "{setting} is not a setting");
            for (name, text) in [("--help", &help), ("README.md", &readme), ("envrc", &envrc)] {
                assert!(text.contains(&setting), "{name} does not mention {setting}");
            }
        }
    }
}
