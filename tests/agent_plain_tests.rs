//! Agent marker and plain mode, checked on the rendered prompt.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::process::Command;

const DATA: &str = r#"{"action":"","branch":"main","remote":["⇣2"],"staged":false,"status":"M 1","u_name":"nbari","auth_failed":false,"fetch_failed":false}"#;
/// Renders the prompt with a clean agent environment plus `envs`.
fn render_with(args: &[&str], envs: &[(&str, &str)]) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_slick"));
    // Start from an empty environment so the developer's own prompt settings,
    // virtualenv, AWS profile or container cannot leak into the assertions.
    command
        .args(["prompt", "-k", "main", "-r", "0", "-d", DATA])
        .args(args)
        .env_clear()
        .env("SLICK_PROMPT_SHORT_CONTEXT", "0")
        .env("SLICK_TEST_TOOLBOXENV_PATH", "/nonexistent/toolboxenv")
        .env("SLICK_TEST_CONTAINERENV_PATH", "/nonexistent/containerenv");
    for (key, value) in envs {
        command.env(key, value);
    }
    let output = command.output().expect("slick prompt should run");
    assert!(output.status.success(), "slick prompt should succeed");
    String::from_utf8(output.stdout).expect("prompt is UTF-8")
}

fn is_root() -> bool {
    // SAFETY: geteuid has no preconditions and cannot fail.
    unsafe { libc::geteuid() == 0 }
}

/// The default prompt symbol for whoever runs the tests.
fn prompt_symbol() -> &'static str {
    if is_root() { "#" } else { "$" }
}

fn render(envs: &[(&str, &str)]) -> String {
    render_with(&[], envs)
}

#[test]
fn test_no_agent_means_no_marker_and_a_coloured_prompt() {
    let prompt = render(&[]);

    assert!(!prompt.contains("🤖"), "{prompt:?}");
    assert!(prompt.contains("%F{"), "{prompt:?}");
    assert!(prompt.contains('\n'), "{prompt:?}");
    assert!(
        prompt.ends_with(&format!("{}%f\u{a0}", prompt_symbol())),
        "{prompt:?}"
    );
}

#[test]
fn test_agent_marker_for_each_detected_tool() {
    for (envs, name) in [
        (vec![("CLAUDECODE", "1")], "claude"),
        (vec![("CODEX_SESSION_ID", "abc")], "codex"),
        (vec![("CODEX_THREAD_ID", "abc")], "codex"),
        (vec![("AI_AGENT", "claude-code_2-1-337_agent")], "claude"),
        (vec![("AI_AGENT", "gemini_1-0_agent")], "gemini"),
        (vec![("SLICK_PROMPT_AGENT", "Aider")], "aider"),
        // Codex started from Claude Code: the innermost tool is shown.
        (
            vec![
                ("CODEX_SESSION_ID", "abc"),
                ("CLAUDECODE", "1"),
                ("AI_AGENT", "claude-code_2_agent"),
            ],
            "codex",
        ),
    ] {
        let mut envs = envs;
        envs.push(("SLICK_PROMPT_PLAIN", "0"));
        let prompt = render(&envs);
        assert!(
            prompt.contains(&format!("%F{{#A9B1D6}}(🤖 {name}) ")),
            "{envs:?} -> {prompt:?}"
        );
    }
}

#[test]
fn test_agent_marker_comes_first_and_can_be_customised() {
    let base = [("CLAUDECODE", "1"), ("SLICK_PROMPT_PLAIN", "0")];

    let prompt = render(&base);
    let marker = prompt.find("(🤖 claude)").expect("marker");
    assert!(
        prompt.contains("%F{#A9B1D6}(🤖 claude) %F{#7C8597}nbari "),
        "marker should sit right before the git user name: {prompt:?}"
    );
    assert!(
        marker < prompt.find("nbari").expect("user name"),
        "{prompt:?}"
    );

    let mut envs = base.to_vec();
    envs.push(("SLICK_PROMPT_SHORT_CONTEXT", "1"));
    assert!(render(&envs).contains("%F{#A9B1D6}(🤖) "));

    let mut envs = base.to_vec();
    envs.push(("SLICK_PROMPT_AGENT_SYMBOLS", "claude=✳,codex=◎"));
    envs.push(("SLICK_PROMPT_AGENT_COLOR", "42"));
    assert!(render(&envs).contains("%F{42}(✳ claude) "));

    let mut envs = base.to_vec();
    envs.push(("SLICK_PROMPT_AGENT_SYMBOL", ""));
    let prompt = render(&envs);
    assert!(prompt.contains("%F{#A9B1D6}(claude) "), "{prompt:?}");

    // Without a symbol the short form still has something to show.
    envs.push(("SLICK_PROMPT_SHORT_CONTEXT", "1"));
    assert!(render(&envs).contains("%F{#A9B1D6}(claude) "));
}

#[test]
fn test_agent_marker_can_be_switched_off() {
    for off in ["0", "false", "no", "off"] {
        let prompt = render(&[("CLAUDECODE", "1"), ("SLICK_PROMPT_AGENT", off)]);
        assert!(!prompt.contains("🤖"), "AGENT={off}: {prompt:?}");
        assert!(
            prompt.contains("%F{"),
            "AGENT={off} must also leave plain mode off"
        );
    }
}

/// `slick.zsh` turns the transient prompt off whenever one of these variables
/// is non-empty, so the binary must go plain in exactly the same cases.
#[test]
fn test_nameless_agent_values_still_count_as_an_agent() {
    for envs in [
        [("AI_AGENT", "_runner")],
        [("SLICK_PROMPT_AGENT", "!!!")],
        [("CLAUDECODE", "0")],
    ] {
        let prompt = render(&envs);
        assert_is_plain(&prompt);
        assert!(prompt.contains("(🤖 "), "{envs:?} -> {prompt:?}");
    }
    assert!(render(&[("AI_AGENT", "_runner")]).contains("(🤖 agent)"));
}

#[test]
fn test_plain_mode_strips_styling_from_configured_symbols() {
    let prompt = render(&[
        ("SLICK_PROMPT_PLAIN", "1"),
        ("SLICK_PROMPT_SYMBOL", "%K{red}%B$%b%k"),
        ("SLICK_PROMPT_GIT_BRANCH_SYMBOL", "\x1b[31m\r"),
    ]);
    assert_is_plain(&prompt);
    assert!(!prompt.contains("%K"), "{prompt:?}");
    assert!(!prompt.contains('\r'), "{prompt:?}");
}

#[test]
fn test_agent_name_cannot_inject_prompt_sequences() {
    let prompt = render(&[
        ("SLICK_PROMPT_AGENT", "$(id)`x`%F{1}%n\\"),
        ("SLICK_PROMPT_PLAIN", "0"),
    ]);
    assert!(prompt.contains("(🤖 idxf1n) "), "{prompt:?}");
}

fn assert_is_plain(prompt: &str) {
    assert!(!prompt.contains("%F{"), "colour left in {prompt:?}");
    assert!(!prompt.contains("%f"), "colour reset left in {prompt:?}");
    assert!(!prompt.contains('\x1b'), "escape left in {prompt:?}");
    assert!(!prompt.contains("%{"), "raw sequence left in {prompt:?}");
    assert!(!prompt.contains('\n'), "newline left in {prompt:?}");
    assert!(
        !prompt.contains('\u{a0}'),
        "non-breaking space left in {prompt:?}"
    );
    assert!(
        prompt.ends_with(&format!("{} ", prompt_symbol())),
        "{prompt:?}"
    );
    assert!(!prompt.ends_with("  "), "{prompt:?}");
}

#[test]
fn test_plain_mode_is_automatic_for_agents() {
    for envs in [
        vec![("CLAUDECODE", "1")],
        vec![("CODEX_SESSION_ID", "abc")],
        vec![("AI_AGENT", "gemini_1_agent")],
        vec![("SLICK_PROMPT_AGENT", "aider")],
        vec![("CLAUDECODE", "1"), ("SLICK_PROMPT_PLAIN", "auto")],
        vec![("CLAUDECODE", "1"), ("SLICK_PROMPT_PLAIN", "garbage")],
    ] {
        assert_is_plain(&render(&envs));
    }
}

#[test]
fn test_plain_mode_keeps_the_prompt_content() {
    let prompt = render(&[("CLAUDECODE", "1"), ("SLICK_PROMPT_GIT_BRANCH_SYMBOL", "")]);

    assert_is_plain(&prompt);
    let identity = if is_root() { "%n " } else { "" };
    assert_eq!(
        prompt,
        format!(
            "{identity}(🤖 claude) nbari %~ main [M 1] ⇣2 {} ",
            prompt_symbol()
        )
    );
}

#[test]
fn test_plain_mode_can_be_forced_without_an_agent() {
    for on in ["1", "true", "yes", "on"] {
        let prompt = render(&[("SLICK_PROMPT_PLAIN", on)]);
        assert_is_plain(&prompt);
        assert!(!prompt.contains("🤖"), "{prompt:?}");
    }
}

#[test]
fn test_plain_mode_can_be_refused_with_an_agent() {
    for off in ["0", "false", "no", "off"] {
        let prompt = render(&[("CLAUDECODE", "1"), ("SLICK_PROMPT_PLAIN", off)]);
        assert!(prompt.contains("%F{#A9B1D6}(🤖 claude) "), "{prompt:?}");
        assert!(
            prompt.ends_with(&format!("{}%f\u{a0}", prompt_symbol())),
            "{prompt:?}"
        );
    }
}

#[test]
fn test_plain_mode_ignores_the_transient_form() {
    let envs = [("SLICK_PROMPT_PLAIN", "1")];
    let full = render(&envs);
    let transient = render_with(
        &[
            "--transient",
            "--transient-timestamp",
            "2026-12-05T22:00:00+01:00",
        ],
        &envs,
    );

    assert_eq!(full, transient);
    assert!(!transient.contains("2026-12-05"), "{transient:?}");
}

#[test]
fn test_plain_mode_keeps_elapsed_time_and_mode_symbols() {
    let envs = [("SLICK_PROMPT_PLAIN", "1")];

    let slow = render_with(&["-e", "75"], &envs);
    assert!(slow.contains("1m15s"), "{slow:?}");
    assert_is_plain(&slow);

    let command_mode = Command::new(env!("CARGO_BIN_EXE_slick"))
        .args(["prompt", "-k", "vicmd", "-r", "1", "-d", DATA])
        .env_clear()
        .env("SLICK_PROMPT_PLAIN", "1")
        .output()
        .expect("slick prompt should run");
    let command_mode = String::from_utf8(command_mode.stdout).expect("UTF-8");
    assert!(command_mode.ends_with("> "), "{command_mode:?}");
}

#[test]
fn test_plain_mode_respects_a_custom_trailing_space() {
    let prompt = render(&[
        ("SLICK_PROMPT_PLAIN", "1"),
        ("SLICK_PROMPT_NON_BREAKING_SPACE", " "),
    ]);
    assert_is_plain(&prompt);
}

fn has_icon_font_glyph(text: &str) -> bool {
    text.chars().any(|character| {
        matches!(
            character,
            '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{10_0000}'..='\u{10_fffd}'
        )
    })
}

#[test]
fn test_plain_mode_replaces_icon_font_symbols_with_words() {
    let envs = [
        ("SLICK_PROMPT_PLAIN", "1"),
        ("DEVPOD", "true"),
        ("DEVPOD_WORKSPACE_ID", "hfile"),
        ("AWS_PROFILE", "prod"),
        ("KUBECONFIG", "/tmp/dev-cluster"),
        ("ANSIBLE_REMOTE_USER", "devops"),
        ("VIRTUAL_ENV", "/tmp/project"),
    ];
    let prompt = render(&envs);

    assert_is_plain(&prompt);
    assert!(!has_icon_font_glyph(&prompt), "{prompt:?}");
    assert!(
        prompt.contains(
            "(devpod hfile) (aws prod) (k8s dev-cluster) (ansible) (project) nbari %~ main [M 1]"
        ),
        "{prompt:?}"
    );

    let mut short = envs.to_vec();
    short.push(("SLICK_PROMPT_SHORT_CONTEXT", "1"));
    let prompt = render(&short);
    assert!(!has_icon_font_glyph(&prompt), "{prompt:?}");
    assert!(
        prompt.contains("(devpod) (aws) (k8s) (ansible) (py) "),
        "{prompt:?}"
    );
}

#[test]
fn test_plain_mode_keeps_symbols_that_are_not_icon_font_glyphs() {
    let prompt = render(&[
        ("SLICK_PROMPT_PLAIN", "1"),
        ("AWS_PROFILE", "prod"),
        ("SLICK_PROMPT_AWS_SYMBOL", "☁"),
        ("SLICK_PROMPT_GIT_BRANCH_SYMBOL", "git:"),
    ]);

    assert!(prompt.contains("(☁ prod) "), "{prompt:?}");
    assert!(prompt.contains("git: main"), "{prompt:?}");
}

#[test]
fn test_plain_mode_names_the_remote_status_instead_of_an_icon() {
    for (field, word) in [("auth_failed", "auth-failed"), ("fetch_failed", "offline")] {
        let data = DATA.replace(&format!("\"{field}\":false"), &format!("\"{field}\":true"));
        let render_data = |plain: &str| {
            let output = Command::new(env!("CARGO_BIN_EXE_slick"))
                .args(["prompt", "-k", "main", "-r", "0", "-d", &data])
                .env_clear()
                .env("SLICK_PROMPT_PLAIN", plain)
                .output()
                .expect("slick prompt should run");
            String::from_utf8(output.stdout).expect("prompt is UTF-8")
        };

        let plain = render_data("1");
        assert!(plain.contains(&format!(" {word} ")), "{plain:?}");
        assert!(!has_icon_font_glyph(&plain), "{plain:?}");

        let coloured = render_data("0");
        assert!(!coloured.contains(word), "{coloured:?}");
        assert!(has_icon_font_glyph(&coloured), "{coloured:?}");
    }
}

#[test]
fn test_plain_mode_replaces_icon_font_prompt_symbols() {
    let plain = [
        ("SLICK_PROMPT_PLAIN", "1"),
        ("SLICK_PROMPT_SYMBOL", "\u{e0b0}"),
        ("SLICK_PROMPT_ROOT_SYMBOL", "\u{e0b0}"),
        ("SLICK_PROMPT_VICMD_SYMBOL", "\u{e0b2}"),
    ];
    let prompt = render(&plain);
    assert!(!has_icon_font_glyph(&prompt), "{prompt:?}");
    assert!(
        prompt.ends_with(&format!("{} ", prompt_symbol())),
        "{prompt:?}"
    );

    let command_mode = Command::new(env!("CARGO_BIN_EXE_slick"))
        .args(["prompt", "-k", "vicmd", "-r", "0", "-d", DATA])
        .env_clear()
        .envs(plain)
        .output()
        .expect("slick prompt should run");
    let command_mode = String::from_utf8(command_mode.stdout).expect("UTF-8");
    assert!(!has_icon_font_glyph(&command_mode), "{command_mode:?}");
    assert!(command_mode.ends_with("> "), "{command_mode:?}");

    // Ordinary symbols are kept, and the coloured prompt keeps the glyph.
    let ordinary = render(&[
        ("SLICK_PROMPT_PLAIN", "1"),
        ("SLICK_PROMPT_SYMBOL", "❯"),
        ("SLICK_PROMPT_ROOT_SYMBOL", "❯"),
    ]);
    assert!(ordinary.ends_with("❯ "), "{ordinary:?}");
    let mut coloured = plain.to_vec();
    coloured.push(("SLICK_PROMPT_PLAIN", "0"));
    assert!(has_icon_font_glyph(&render(&coloured)));
}

#[test]
fn test_plain_mode_replaces_icon_font_arrows_wherever_the_data_came_from() {
    // The markers arrive already built by `slick precmd`, here with glyphs.
    let data = DATA.replace("⇣2", "\u{f175}2\",\"\u{f176}1");
    let render_data = |plain: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_slick"))
            .args(["prompt", "-k", "main", "-r", "0", "-d", &data])
            .env_clear()
            .env("SLICK_PROMPT_PLAIN", plain)
            .env("SLICK_PROMPT_GIT_REMOTE_AHEAD", "\u{f176}")
            .env("SLICK_PROMPT_GIT_REMOTE_BEHIND", "\u{f175}")
            .output()
            .expect("slick prompt should run");
        String::from_utf8(output.stdout).expect("prompt is UTF-8")
    };

    let plain = render_data("1");
    assert!(plain.contains("[M 1] ⇣2 ⇡1 "), "{plain:?}");
    assert!(!has_icon_font_glyph(&plain), "{plain:?}");

    let coloured = render_data("0");
    assert!(coloured.contains("\u{f175}2 \u{f176}1"), "{coloured:?}");
}
