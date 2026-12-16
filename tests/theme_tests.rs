//! `SLICK_PROMPT_THEME`: the truecolor defaults and the classic ones.

#![allow(clippy::expect_used)]

mod common;

const DATA: &str = r#"{"action":"","branch":"main","remote":["⇣2"],"staged":false,"status":"M 1","u_name":"nbari","auth_failed":true,"fetch_failed":false}"#;

fn render_with(args: &[&str], envs: &[(&str, &str)]) -> String {
    let mut all = vec!["-k", "main", "-r", "0", "-d", DATA];
    all.extend_from_slice(args);
    render_prompt(&all, envs)
}

/// Renders `slick prompt` with exactly `args`.
fn render_prompt(args: &[&str], envs: &[(&str, &str)]) -> String {
    let mut command = common::slick_command();
    command
        .arg("prompt")
        .args(args)
        .env_clear()
        .env("SLICK_PROMPT_PLAIN", "0")
        .env("SLICK_TEST_TOOLBOXENV_PATH", "/nonexistent/toolboxenv")
        .env("SLICK_TEST_CONTAINERENV_PATH", "/nonexistent/containerenv")
        .env("AWS_PROFILE", "prod")
        .env("KUBECONFIG", "/nonexistent/dev")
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

const CLASSIC: &str = "%F{7}(☁ prod) %F{7}(⎈ dev missing) %F{7}(🅰) %F{7}(🐍 project) %F{8}nbari %F{74}%~ %F{2}\u{e0a0} %F{160}main %F{5}[M 1] %F{6}⇣2 %F{red}🔒";
const MODERN: &str = "%F{#FF9900}(\u{f0e0f} prod) %F{#5B8DEF}(\u{f10fe} dev missing) %F{#FF5F5F}(\u{f109a}) %F{#FFD43B}(\u{f0320} project) %F{#7C8597}nbari %F{#7DBFE8}%~ %F{#A6DA95}\u{e0a0} %F{#E5484D}main %F{#EED49F}~1 %F{#4A5263}| %F{#8BD5CA}⇣2 %F{#FF6B6B}\u{f456}";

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
        prompt.contains("%F{#FF9900}(☁ prod) %F{7}(k dev missing) "),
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

const STASHED: &str = r#"{"branch":"develop","stash":2}"#;

#[test]
fn test_stash_count_follows_theme_setting_and_plain_mode() {
    let stashed = ["-k", "main", "-r", "0", "-d", STASHED];

    let modern = render_prompt(&stashed, &[]);
    assert!(
        modern.contains("develop %F{#F5A97F}\u{f51e}2\n"),
        "{modern:?}"
    );

    // The classic theme renders as 0.27.0 did: no stash count.
    let classic = render_prompt(&stashed, &[("SLICK_PROMPT_THEME", "classic")]);
    assert!(classic.contains("%F{3}develop\n"), "{classic:?}");

    let hidden = render_prompt(&stashed, &[("SLICK_PROMPT_GIT_STASH_SYMBOL", "")]);
    assert!(hidden.contains("develop\n"), "{hidden:?}");

    let custom = render_prompt(
        &stashed,
        &[
            ("SLICK_PROMPT_GIT_STASH_SYMBOL", "S"),
            ("SLICK_PROMPT_GIT_STASH_COLOR", "6"),
        ],
    );
    assert!(custom.contains("%F{6}S2\n"), "{custom:?}");

    let plain = render_prompt(&stashed, &[("SLICK_PROMPT_PLAIN", "1")]);
    assert!(plain.contains(" develop stash:2 "), "{plain:?}");

    // Nothing stashed: nothing shown.
    let none = render_prompt(
        &[
            "-k",
            "main",
            "-r",
            "0",
            "-d",
            r#"{"branch":"develop","stash":0}"#,
        ],
        &[],
    );
    assert!(!none.contains('\u{f51e}'), "{none:?}");
}

#[test]
fn test_exit_status_of_a_failed_command_is_shown_before_the_symbol() {
    let failed = ["-k", "main", "-r", "130", "-d", ""];

    let modern = render_prompt(&failed, &[]);
    assert!(modern.ends_with("\n%F{#FF6B6B}130 $%f\u{a0}"), "{modern:?}");

    let success = render_prompt(&["-k", "main", "-r", "0", "-d", ""], &[]);
    assert!(success.ends_with("\n%F{5}$%f\u{a0}"), "{success:?}");

    // Off: only the color changes, as in 0.27.0 and the classic theme.
    let disabled = render_prompt(&failed, &[("SLICK_PROMPT_EXIT_CODE", "0")]);
    assert!(disabled.ends_with("\n%F{#FF6B6B}$%f\u{a0}"), "{disabled:?}");
    let classic = render_prompt(&failed, &[("SLICK_PROMPT_THEME", "classic")]);
    assert!(classic.ends_with("\n%F{196}$%f\u{a0}"), "{classic:?}");

    let plain = render_prompt(&failed, &[("SLICK_PROMPT_PLAIN", "1")]);
    assert!(plain.ends_with(" 130 $ "), "{plain:?}");

    // Vi command mode colors its symbol; the status stays in the error color.
    let vicmd = render_prompt(&["-k", "vicmd", "-r", "2", "-d", ""], &[]);
    assert!(
        vicmd.contains("\n%F{#EED49F}%F{#FF6B6B}2 %F{#EED49F}"),
        "{vicmd:?}"
    );

    // A finished (transient) line and a value that is not a status show none.
    let transient = render_prompt(&["-k", "main", "-r", "130", "-d", "", "--transient"], &[]);
    assert!(!transient.contains("130"), "{transient:?}");
    let invalid = render_prompt(&["-k", "main", "-r", "%F{1}$(id)", "-d", ""], &[]);
    assert!(invalid.ends_with("\n%F{#FF6B6B}$%f\u{a0}"), "{invalid:?}");
}

const CHANGES: &str =
    r#"{"branch":"develop","status":"UU 1 AM 1 MM 2 M 1 D 3 R 1 T 1 A 2 ?? 4","staged":true}"#;

#[test]
fn test_git_status_is_shown_as_colored_signs_by_default() {
    let changes = ["-k", "main", "-r", "0", "-d", CHANGES];

    // Staged-and-modified files and type changes count as modified.
    let modern = render_prompt(&changes, &[]);
    assert!(
        modern.contains(
            "develop %F{#FF6B6B}\u{d7}1 %F{#EED49F}~5 %F{#A6DA95}+2 %F{#FF6B6B}-3 %F{#7DBFE8}\u{bb}1 %F{#7C8597}?4 %F{#CDD6F4}staged\n"
        ),
        "{modern:?}"
    );

    // The letters style, the classic theme and plain mode keep the old form.
    let letters = "[UU 1 AM 1 MM 2 M 1 D 3 R 1 T 1 A 2 ?? 4]";
    let styled = render_prompt(&changes, &[("SLICK_PROMPT_GIT_STATUS_STYLE", "letters")]);
    assert!(
        styled.contains(&format!("%F{{#C6A0F6}}{letters} %F{{#CDD6F4}}[staged]")),
        "{styled:?}"
    );
    let classic = render_prompt(&changes, &[("SLICK_PROMPT_THEME", "classic")]);
    assert!(
        classic.contains(&format!("%F{{5}}{letters} ")),
        "{classic:?}"
    );
    let plain = render_prompt(&changes, &[("SLICK_PROMPT_PLAIN", "1")]);
    assert!(
        plain.contains(&format!(" develop {letters} [staged] ")),
        "{plain:?}"
    );

    // A kind missing from the color list uses the status color.
    let colors = render_prompt(
        &["-k", "main", "-r", "0", "-d", r#"{"status":"M 1 ?? 2"}"#],
        &[
            ("SLICK_PROMPT_GIT_STATUS_COLORS", "modified=3"),
            ("SLICK_PROMPT_GIT_STATUS_COLOR", "9"),
        ],
    );
    assert!(colors.contains("%F{3}~1 %F{9}?2\n"), "{colors:?}");

    // A status this version does not know is shown as it is, not dropped.
    for unknown in [
        "! 2 M 1",
        "M one",
        "M",
        "ZZ 1",
        "M 0",
        "M 18446744073709551615 MM 1",
    ] {
        let data = format!(r#"{{"status":"{unknown}"}}"#);
        let prompt = render_prompt(&["-k", "main", "-r", "0", "-d", &data], &[]);
        assert!(
            prompt.contains(&format!("%F{{#C6A0F6}}{unknown}\n")),
            "{prompt:?}"
        );
    }
}

/// `text` without terminal escape sequences (`ESC [ ... letter`).
fn strip_ansi(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        if character == '\u{1b}' {
            for escaped in characters.by_ref() {
                if escaped.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            plain.push(character);
        }
    }
    plain
}

/// `just preview` is not part of any other test: a mistake in the script
/// would only show when someone runs it.
#[test]
fn test_preview_script_renders_every_section() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/preview_prompt.zsh");
    for theme in ["", "classic"] {
        let output = common::slick_command_env(std::process::Command::new("zsh"))
            // No startup files: a developer's .zshenv could export settings.
            .args(["-df", script])
            .env("SLICK_PREVIEW_BIN", env!("CARGO_BIN_EXE_slick"))
            .env("SLICK_PROMPT_THEME", theme)
            .output()
            .expect("zsh should run the preview script");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "theme {theme:?}: {stderr}");
        assert!(stderr.is_empty(), "theme {theme:?}: {stderr}");
        for section in [
            "Base",
            "Working tree changes",
            "Stashed changes",
            "Everything",
            "Symbols",
        ] {
            assert!(
                stdout.contains(section),
                "theme {theme:?} lacks {section:?}"
            );
        }
        // The rendered prompts themselves, not only their headings.
        let text = strip_ansi(&stdout);
        let sshpod_prompt = text
            .split_once("SSHPod\n")
            .and_then(|(_, rest)| rest.lines().next())
            .expect("SSHPod preview");
        let sshpod_marker = if theme.is_empty() {
            "(\u{f8000} demo)"
        } else {
            "(sshpod demo)"
        };
        assert!(sshpod_prompt.contains(sshpod_marker), "{sshpod_prompt}");
        assert!(!text.contains("SSHPod (Terminal Hexagon)"));
        let worktree_prompt = text
            .split_once("Linked worktrees (2)\n")
            .and_then(|(_, rest)| rest.lines().next())
            .expect("linked worktree preview");
        assert_eq!(
            worktree_prompt.contains("\u{ec7e}2"),
            theme.is_empty(),
            "{worktree_prompt}"
        );
        let worktree_legend = text
            .lines()
            .find(|line| line.contains("Git linked worktrees"));
        if theme.is_empty() {
            let row = worktree_legend.expect("worktree symbol in the preview legend");
            assert!(row.starts_with('\u{ec7e}'), "{row}");
            assert!(row.ends_with("SLICK_PROMPT_GIT_WORKTREE_SYMBOL"), "{row}");
        } else {
            assert!(worktree_legend.is_none());
        }
        let offline_prompt = text
            .split_once("Git remote unreachable (SSH connection refused)\n")
            .and_then(|(_, rest)| rest.lines().next())
            .expect("unreachable remote preview");
        assert!(offline_prompt.contains(if theme.is_empty() { '󰌙' } else { '⚠' }));
        let toolbox_bao_prompt = text
            .split_once("Toolbx + OpenBao / Vault\n")
            .and_then(|(_, rest)| rest.lines().next())
            .expect("combined Toolbx and OpenBao preview");
        assert!(toolbox_bao_prompt.contains(if theme.is_empty() {
            "(󰦬 codex) (󰒙 vault.prod.example:8200)"
        } else {
            "(▣ codex) (bao vault.prod.example:8200)"
        }));
        for rendered in [
            "develop [UU 1 M 2 A 1 D 3 R 1 ?? 4]",
            if theme.is_empty() {
                "develop \u{d7}1 ~2 +1 -3 \u{bb}1 ?4\n"
            } else {
                "develop [M 3 ?? 2] "
            },
            if theme.is_empty() {
                "develop ~3 ?2 staged \u{f51e}1 | \u{f175}2 \u{f176}1 | \u{f520} 1m15s\n"
            } else {
                "\u{21e3}2 \u{21e1}1 [staged] 1m15s\n"
            },
        ] {
            assert!(
                text.contains(rendered),
                "theme {theme:?} lacks {rendered:?}:\n{text}"
            );
        }
        assert_eq!(
            stdout.contains("Git status: untracked"),
            theme.is_empty(),
            "the symbol list is shown for the default theme only"
        );
    }
}

#[test]
fn test_sshpod_hexagon_preview_renders_the_supplied_glyph_after_the_legend() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/preview_prompt.zsh");
    let glyph = "\u{e000}";
    let output = common::slick_command_env(std::process::Command::new("zsh"))
        .args(["-df", script])
        .env("SLICK_PREVIEW_BIN", env!("CARGO_BIN_EXE_slick"))
        .env("SLICK_PREVIEW_SSHPOD_HEXAGON_SYMBOL", glyph)
        .env("SLICK_PROMPT_PLAIN", "1")
        .output()
        .expect("zsh should run the preview script");
    assert!(output.status.success());
    let text = strip_ansi(&String::from_utf8_lossy(&output.stdout));
    let (examples, prompt) = text
        .split_once("SSHPod (Terminal Hexagon)\n")
        .expect("hexagon preview");
    assert!(examples.contains("Symbols\n"));
    assert!(!examples.contains(glyph));
    assert!(prompt.starts_with(&format!("({glyph} demo)")), "{prompt}");
}

#[test]
fn test_fonts_preview_compares_the_sshpod_glyphs() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/preview_prompt.zsh");
    let output = common::slick_command_env(std::process::Command::new("zsh"))
        .args(["-df", script, "fonts"])
        .env("SLICK_PREVIEW_BIN", env!("CARGO_BIN_EXE_slick"))
        .env("SLICK_PREVIEW_SSHPOD_NAME", "workspace")
        .env("SLICK_PROMPT_PLAIN", "1")
        .output()
        .expect("run the fonts preview");
    assert!(output.status.success());
    let text = strip_ansi(&String::from_utf8_lossy(&output.stdout));
    assert!(text.starts_with("SSHPod (Octicons terminal)\n( workspace)"));
    assert!(text.contains("SSHPod (Terminal Hexagon)\n(\u{f8000} workspace)"));
    assert!(!text.contains("Prompt Preview"));
}

#[test]
fn test_worktree_preview_uses_the_configured_marker() {
    let output = common::slick_command_env(std::process::Command::new("zsh"))
        .args([
            "-df",
            concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/preview_prompt.zsh"),
            "worktree",
        ])
        .env("SLICK_PREVIEW_BIN", env!("CARGO_BIN_EXE_slick"))
        .env("SLICK_PROMPT_GIT_WORKTREE_SYMBOL", "trees:")
        .output()
        .expect("run the worktree preview");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = strip_ansi(&String::from_utf8_lossy(&output.stdout));
    assert!(text.contains("Linked worktrees (2)\n"));
    assert!(text.contains("develop ~10 trees:2"));
    assert!(text.contains(" detached @ a31c42f ~10 trees:2"));
    assert!(!text.contains("Prompt Preview"));
}

#[test]
fn test_offline_preview_uses_the_configured_marker() {
    let output = common::slick_command_env(std::process::Command::new("zsh"))
        .args([
            "-df",
            concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/preview_prompt.zsh"),
            "offline",
        ])
        .env("SLICK_PREVIEW_BIN", env!("CARGO_BIN_EXE_slick"))
        .env("SLICK_PROMPT_GIT_OFFLINE_SYMBOL", "DISCONNECTED")
        .output()
        .expect("run the offline preview");
    assert!(output.status.success());
    let text = strip_ansi(&String::from_utf8_lossy(&output.stdout));
    assert!(text.contains("Git remote unreachable (SSH connection refused)\n"));
    assert!(text.contains("develop ~10 | DISCONNECTED"));
    assert!(!text.contains("Prompt Preview"));
}

#[test]
fn test_live_job_marker_respects_theme_plain_mode_and_opt_out() {
    let counts = ("_SLICK_PROMPT_JOBS", "1:1");
    let marker = "[\u{f4a0} jobs:2 running:1 stopped:1]";
    let text_marker = "[jobs:2 running:1 stopped:1]";
    assert!(render_with(&[], &[counts]).contains(&format!("%F{{#E990A9}}{marker}%f\n")));
    assert!(
        render_with(&[], &[counts, ("SLICK_PROMPT_THEME", "classic")])
            .contains(&format!("%F{{1}}{text_marker}%f\n"))
    );
    assert!(render_with(&[], &[counts, ("SLICK_PROMPT_PLAIN", "1")]).contains(text_marker));
    assert!(!render_with(&[], &[counts, ("SLICK_PROMPT_JOBS", "0")]).contains("jobs:"));
    assert!(!render_with(&["--transient"], &[counts]).contains("jobs:"));
    assert!(
        render_with(
            &[],
            &[
                counts,
                ("SLICK_PROMPT_JOBS_COLOR", "205"),
                ("SLICK_PROMPT_JOBS_SYMBOL", "tasks"),
            ],
        )
        .contains("%F{205}[tasks jobs:2 running:1 stopped:1]%f")
    );
    for value in ["", "0:0", "-1:1", "1:bad", &format!("{}:1", usize::MAX)] {
        assert!(!render_with(&[], &[("_SLICK_PROMPT_JOBS", value)]).contains("jobs:"));
    }
}

#[test]
fn test_jobs_preview_renders_running_and_stopped_jobs() {
    let output = common::slick_command_env(std::process::Command::new("zsh"))
        .args([
            "-df",
            concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/preview_prompt.zsh"),
            "jobs",
        ])
        .env("SLICK_PREVIEW_BIN", env!("CARGO_BIN_EXE_slick"))
        .output()
        .expect("run the jobs preview");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = strip_ansi(&String::from_utf8_lossy(&output.stdout));
    let (idle, active) = text.split_once("One running job\n").expect("jobs preview");
    assert!(idle.starts_with("No background jobs\n"));
    assert!(!idle.contains("jobs:"));
    for marker in [
        "[\u{f4a0} jobs:1 running:1]",
        "[\u{f4a0} jobs:2 running:1 stopped:1]",
        "[\u{f4a0} jobs:1 stopped:1]",
    ] {
        assert!(active.contains(&format!("{marker}\n")), "{active}");
    }
}

#[test]
fn test_git_details_are_grouped_with_separators() {
    let data = "{\"branch\":\"develop\",\"status\":\"M 1 ?? 2\",\"action\":\"rebase\",\"staged\":true,\"stash\":2,\"remote\":[\"\u{f175}2\",\"\u{f176}1\"],\"fetch_failed\":true}";
    let args = ["-k", "main", "-r", "0", "-e", "75", "-d", data];
    let render = |data: &str, elapsed: &str, envs: &[(&str, &str)]| {
        render_prompt(&["-k", "main", "-r", "0", "-e", elapsed, "-d", data], envs)
    };

    // The local tree, the remote, and what is not about git: the elapsed time.
    let modern = render_prompt(&args, &[]);
    assert!(
        modern.contains(
            "develop %F{#EED49F}~1 %F{#7C8597}?2 %F{#EED49F}rebase %F{#CDD6F4}staged %F{#F5A97F}\u{f51e}2 %F{#4A5263}| %F{#8BD5CA}\u{f175}2 \u{f176}1 %F{#EED49F}\u{f0319} %F{#4A5263}| %F{#EED49F}\u{f520} 1m15s\n"
        ),
        "{modern:?}"
    );

    let color = render_prompt(&args, &[("SLICK_PROMPT_SEPARATOR_COLOR", "8")]);
    assert_eq!(color.matches("%F{8}| ").count(), 2, "{color:?}");

    // A separator only stands between two groups that are both shown.
    for (data, elapsed, expected) in [
        (
            r#"{"branch":"develop","linked_worktrees":1,"remote":["⇡2"]}"#,
            "75",
            "develop %F{#8BD5CA}\u{ec7e}1 %F{#4A5263}| %F{#8BD5CA}⇡2 %F{#4A5263}| %F{#EED49F}\u{f520} 1m15s\n",
        ),
        (
            r#"{"branch":"develop","linked_worktrees":1}"#,
            "75",
            "develop %F{#8BD5CA}\u{ec7e}1 %F{#4A5263}| %F{#EED49F}\u{f520} 1m15s\n",
        ),
        (
            r#"{"branch":"develop","status":"M 1"}"#,
            "0",
            "develop %F{#EED49F}~1\n",
        ),
        (
            r#"{"branch":"develop","status":"M 1"}"#,
            "75",
            "develop %F{#EED49F}~1 %F{#4A5263}| %F{#EED49F}\u{f520} 1m15s\n",
        ),
        (
            r#"{"branch":"develop","auth_failed":true}"#,
            "75",
            "develop %F{#FF6B6B}\u{f456} %F{#4A5263}| %F{#EED49F}\u{f520} 1m15s\n",
        ),
        (
            r#"{"branch":"develop"}"#,
            "75",
            "develop %F{#EED49F}\u{f520} 1m15s\n",
        ),
        (r#"{"branch":"develop"}"#, "0", "develop\n"),
    ] {
        let prompt = render(data, elapsed, &[]);
        assert!(prompt.contains(expected), "{data} {elapsed}: {prompt:?}");
    }

    // A fetch-problem symbol set to nothing is no group: no separator
    // before it, after it, or left dangling at the end of the line.
    for (symbol, flag) in [
        ("SLICK_PROMPT_GIT_AUTH_SYMBOL", "auth_failed"),
        ("SLICK_PROMPT_GIT_OFFLINE_SYMBOL", "fetch_failed"),
    ] {
        for (status, elapsed, expected) in [
            (r#""status":"M 1","#, "0", "develop %F{#EED49F}~1\n"),
            (
                r#""status":"M 1","#,
                "75",
                "develop %F{#EED49F}~1 %F{#4A5263}| %F{#EED49F}\u{f520} 1m15s\n",
            ),
            ("", "75", "develop %F{#EED49F}\u{f520} 1m15s\n"),
            ("", "0", "develop\n"),
        ] {
            let data = format!(r#"{{"branch":"develop",{status}"{flag}":true}}"#);
            let prompt = render(&data, elapsed, &[(symbol, "")]);
            assert!(
                prompt.contains(expected),
                "{symbol} {data} {elapsed}: {prompt:?}"
            );
        }
    }

    // The letters style keeps each part on its own, in the 0.27.0 order, and
    // has no separators.
    let letters = render_prompt(&args, &[("SLICK_PROMPT_GIT_STATUS_STYLE", "letters")]);
    assert!(
        letters.contains(
            "develop %F{#C6A0F6}[M 1 ?? 2] %F{#8BD5CA}\u{f175}2 \u{f176}1 %F{#EED49F}rebase %F{#CDD6F4}[staged] %F{#F5A97F}\u{f51e}2 %F{#EED49F}\u{f0319} %F{#EED49F}\u{f520} 1m15s\n"
        ),
        "{letters:?}"
    );
}
