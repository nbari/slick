//! `SLICK_PROMPT_THEME`: the truecolor defaults and the classic ones.

#![allow(clippy::expect_used)]

use std::process::Command;

const DATA: &str = r#"{"action":"","branch":"main","remote":["⇣2"],"staged":false,"status":"M 1","u_name":"nbari","auth_failed":true,"fetch_failed":false}"#;

fn render_with(args: &[&str], envs: &[(&str, &str)]) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_slick"));
    command
        .args(["prompt", "-k", "main", "-r", "0", "-d", DATA])
        .args(args)
        .env_clear()
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_TEST_TOOLBOXENV_PATH", "/nonexistent/toolboxenv")
        .env("SLICK_TEST_CONTAINERENV_PATH", "/nonexistent/containerenv")
        .env("AWS_PROFILE", "prod")
        .env("KUBECONFIG", "/tmp/dev")
        .env("ANSIBLE_REMOTE_USER", "devops")
        .env("VIRTUAL_ENV", "/tmp/project");
    for (key, value) in envs {
        command.env(key, value);
    }
    let output = command.output().expect("slick prompt should run");
    assert!(output.status.success(), "slick prompt should succeed");
    String::from_utf8(output.stdout).expect("prompt is UTF-8")
}

fn render(envs: &[(&str, &str)]) -> String {
    render_with(&[], envs)
}

const CLASSIC: &str = "%F{7}(☁ prod) %F{7}(⎈ dev) %F{7}(🅰) %F{7}(🐍 project) %F{8}nbari %F{74}%~ %F{2}\u{e0a0} %F{160}main %F{5}[M 1] %F{6}⇣2 %F{red}🔒";
const MODERN: &str = "%F{#FF9900}(\u{f0e0f} prod) %F{#5B8DEF}(\u{f10fe} dev) %F{#FF5F5F}(\u{f109a}) %F{#FFD43B}(\u{f0320} project) %F{#7C8597}nbari %F{#7DBFE8}%~ %F{#A6DA95}\u{e0a0} %F{#E5484D}main %F{#C6A0F6}[M 1] %F{#8BD5CA}⇣2 %F{#FF6B6B}\u{f456}";

#[test]
fn test_default_theme_uses_truecolor_and_nerd_font_symbols() {
    for envs in [vec![], vec![("SLICK_PROMPT_THEME", "unknown")]] {
        let prompt = render(&envs);
        assert!(prompt.contains(MODERN), "{envs:?} -> {prompt:?}");
    }
}

#[test]
fn test_classic_theme_restores_the_previous_defaults() {
    for theme in ["classic", "Classic", "CLASSIC"] {
        let prompt = render(&[("SLICK_PROMPT_THEME", theme)]);
        assert!(prompt.contains(CLASSIC), "{theme} -> {prompt:?}");
        assert!(!prompt.contains("%F{#"), "{theme} -> {prompt:?}");
    }
}

#[test]
fn test_classic_theme_keeps_explicit_settings() {
    let prompt = render(&[
        ("SLICK_PROMPT_THEME", "classic"),
        ("SLICK_PROMPT_AWS_COLOR", "#FF9900"),
        ("SLICK_PROMPT_K8S_SYMBOL", "k"),
    ]);
    assert!(
        prompt.contains("%F{#FF9900}(☁ prod) %F{7}(k dev) "),
        "{prompt:?}"
    );
}

#[test]
fn test_classic_theme_covers_the_transient_timestamp() {
    let args = ["--transient", "--transient-timestamp", "12:00:00"];
    let modern = render_with(&args, &[]);
    assert!(modern.contains("%F{#7C8597}12:00:00 "), "{modern:?}");

    let classic = render_with(&args, &[("SLICK_PROMPT_THEME", "classic")]);
    assert!(classic.contains("%F{8}12:00:00 "), "{classic:?}");
    assert!(!classic.contains("%F{#"), "{classic:?}");
}

#[test]
fn test_elapsed_time_symbol_follows_theme_setting_and_plain_mode() {
    let slow = ["-e", "75"];

    let modern = render_with(&slow, &[]);
    assert!(modern.contains("%F{#EED49F}\u{f520} 1m15s"), "{modern:?}");

    let classic = render_with(&slow, &[("SLICK_PROMPT_THEME", "classic")]);
    assert!(classic.contains("%F{3}1m15s"), "{classic:?}");

    let disabled = render_with(&slow, &[("SLICK_PROMPT_TIME_ELAPSED_SYMBOL", "")]);
    assert!(disabled.contains("%F{#EED49F}1m15s"), "{disabled:?}");

    let custom = render_with(&slow, &[("SLICK_PROMPT_TIME_ELAPSED_SYMBOL", "took")]);
    assert!(custom.contains("%F{#EED49F}took 1m15s"), "{custom:?}");

    let plain = render_with(&slow, &[("SLICK_PROMPT_PLAIN", "1")]);
    assert!(plain.contains(" 1m15s "), "{plain:?}");
    assert!(!plain.contains('\u{f520}'), "{plain:?}");

    // Fast commands show neither the symbol nor a duration.
    let fast = render_with(&["-e", "1"], &[]);
    assert!(!fast.contains('\u{f520}'), "{fast:?}");
}
