use crate::{get_env, get_env_var, get_env_var_or};
use std::{
    fs,
    io::Read as _,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextMarker {
    pub color: String,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PythonEnvSource {
    VirtualEnv { pipenv_active: bool },
    Pyenv,
}

#[must_use]
pub fn format_context_marker(symbol: &str, name: &str) -> String {
    if symbol.is_empty() {
        format!("({name})")
    } else {
        format!("({symbol} {name})")
    }
}

/// Formats a marker whose label starts with a fixed word, such as `aws prod`.
///
/// With a symbol the word is replaced by it: `(󰸏 prod)`, or `(󰸏)` when short or
/// when there is no detail. An empty symbol keeps the text form: `(aws prod)`,
/// or `(aws)` when short.
fn format_symbol_marker(symbol: &str, word: &str, label: &str, short: bool) -> String {
    if symbol.is_empty() {
        return if short {
            format!("({word})")
        } else {
            format!("({label})")
        };
    }

    let detail = label.strip_prefix(word).unwrap_or(label);
    let detail = detail.strip_prefix(' ').unwrap_or(detail);
    if short || detail.is_empty() {
        format!("({symbol})")
    } else {
        format!("({symbol} {detail})")
    }
}

/// `(project)`, or `(󰌠 project)` with a symbol; short form `(py)` or `(󰌠)`.
fn format_python_marker(symbol: &str, name: &str, short: bool) -> String {
    match (symbol.is_empty(), short) {
        (true, true) => "(py)".to_string(),
        (true, false) => format!("({name})"),
        (false, true) => format!("({symbol})"),
        (false, false) => format!("({symbol} {name})"),
    }
}

fn toolbox_env_path() -> PathBuf {
    PathBuf::from(get_env_var_or(
        "SLICK_TEST_TOOLBOXENV_PATH",
        "/run/.toolboxenv",
    ))
}

fn container_env_path() -> PathBuf {
    PathBuf::from(get_env_var_or(
        "SLICK_TEST_CONTAINERENV_PATH",
        "/run/.containerenv",
    ))
}

fn parse_toolbox_name(containerenv: &str) -> Option<String> {
    containerenv.lines().find_map(|line| {
        line.strip_prefix("name=\"")
            .and_then(|name| name.strip_suffix('"'))
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
    })
}

fn get_toolbox_name_from_paths(toolboxenv_path: &Path, containerenv_path: &Path) -> Option<String> {
    if !toolboxenv_path.exists() {
        return None;
    }

    let containerenv = fs::read_to_string(containerenv_path).ok()?;
    parse_toolbox_name(&containerenv)
}

fn get_toolbox_name() -> Option<String> {
    get_toolbox_name_from_paths(&toolbox_env_path(), &container_env_path())
}

fn get_devpod_name_from_env_vars(devpod: &str, workspace_id: &str) -> Option<String> {
    if devpod.is_empty() {
        return None;
    }

    if workspace_id.is_empty() {
        Some("devpod".to_string())
    } else {
        Some(workspace_id.to_string())
    }
}

fn get_devpod_name() -> Option<String> {
    get_devpod_name_from_env_vars(&get_env_var("DEVPOD"), &get_env_var("DEVPOD_WORKSPACE_ID"))
}

fn strip_pipenv_hash_suffix(name: &str) -> &str {
    let Some((prefix, suffix)) = name.rsplit_once('-') else {
        return name;
    };

    if suffix.len() == 8 && suffix.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        prefix
    } else {
        name
    }
}

fn parse_virtual_env_name(virtual_env: &str, pipenv_active: bool) -> Option<String> {
    let name = virtual_env
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())?;

    if pipenv_active {
        Some(strip_pipenv_hash_suffix(name).to_string())
    } else {
        Some(name.to_string())
    }
}

fn parse_pyenv_name(pyenv_version: &str) -> Option<String> {
    pyenv_version
        .split(':')
        .map(str::trim)
        .find(|version| !version.is_empty() && *version != "system")
        .map(|version| version.rsplit('/').next().unwrap_or(version).to_string())
}

fn get_python_env() -> Option<(String, PythonEnvSource)> {
    let pipenv_active = !get_env_var("PIPENV_ACTIVE").is_empty();

    let virtual_env_prompt = get_env_var("VIRTUAL_ENV_PROMPT");
    if !virtual_env_prompt.is_empty() {
        return Some((
            virtual_env_prompt,
            PythonEnvSource::VirtualEnv { pipenv_active },
        ));
    }

    let virtual_env = get_env_var("VIRTUAL_ENV");
    if !virtual_env.is_empty() {
        return parse_virtual_env_name(&virtual_env, pipenv_active)
            .map(|name| (name, PythonEnvSource::VirtualEnv { pipenv_active }));
    }

    parse_pyenv_name(&get_env_var("PYENV_VERSION")).map(|name| (name, PythonEnvSource::Pyenv))
}

#[must_use]
pub fn get_python_env_color(source: PythonEnvSource) -> String {
    let python_env_color = get_env_var("SLICK_PROMPT_PYTHON_ENV_COLOR");
    if !python_env_color.is_empty() {
        return python_env_color;
    }

    match source {
        PythonEnvSource::VirtualEnv {
            pipenv_active: true,
        } => get_env_var_or(
            "PIPENV_ACTIVE_COLOR",
            get_env("SLICK_PROMPT_PYTHON_ENV_COLOR"),
        ),
        PythonEnvSource::VirtualEnv {
            pipenv_active: false,
        }
        | PythonEnvSource::Pyenv => get_env("SLICK_PROMPT_PYTHON_ENV_COLOR").to_string(),
    }
}

const AGENT_NAME_MAX_LEN: usize = 24;

/// Keeps an agent name short and free of anything that could disturb the prompt.
fn sanitize_agent_name(name: &str) -> Option<String> {
    let cleaned: String = name
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '.'))
        .take(AGENT_NAME_MAX_LEN)
        .collect::<String>()
        .to_ascii_lowercase();
    (!cleaned.is_empty()).then_some(cleaned)
}

/// `AI_AGENT` looks like `claude-code_2-1-337_agent`: the tool name comes first.
fn agent_name_from_ai_agent(ai_agent: &str) -> Option<String> {
    let name = ai_agent.split('_').next().unwrap_or_default();
    let name = name.strip_suffix("-code").unwrap_or(name);
    sanitize_agent_name(name)
}

/// Works out which coding agent, if any, started this shell.
///
/// `SLICK_PROMPT_AGENT` wins (`0`/`false`/`no`/`off` hides the marker). After
/// that the order is fixed: Codex, Claude Code, then the generic `AI_AGENT`.
/// Agents inherit each other's environment, so nested sessions carry several
/// of these at once; Codex started from Claude Code shows `codex`, and the
/// opposite nesting needs `SLICK_PROMPT_AGENT` to name the inner tool.
fn get_agent_name_from_env_vars(
    explicit: &str,
    codex_session: &str,
    codex_thread: &str,
    claude_code: &str,
    ai_agent: &str,
) -> Option<String> {
    if !explicit.is_empty() {
        if matches!(explicit, "0" | "false" | "no" | "off") {
            return None;
        }
        return Some(sanitize_agent_name(explicit).unwrap_or_else(unnamed_agent));
    }
    if !codex_session.is_empty() || !codex_thread.is_empty() {
        return Some("codex".to_string());
    }
    if !claude_code.is_empty() {
        return Some("claude".to_string());
    }
    if ai_agent.is_empty() {
        return None;
    }
    Some(agent_name_from_ai_agent(ai_agent).unwrap_or_else(unnamed_agent))
}

/// Name used when a variable says an agent is present but yields no usable
/// name. Presence alone decides plain mode, and `slick.zsh` applies the same
/// "any of these variables is non-empty" rule, so the two never disagree.
fn unnamed_agent() -> String {
    "agent".to_string()
}

/// The coding agent that started this shell, if one can be detected.
#[must_use]
pub fn get_agent_name() -> Option<String> {
    // Lossy on purpose: a value that is not valid UTF-8 still means an agent
    // is present, which is all `slick.zsh` checks.
    let lossy = |name: &str| {
        std::env::var_os(name)
            .map_or_else(String::new, |value| value.to_string_lossy().into_owned())
    };
    get_agent_name_from_env_vars(
        &lossy("SLICK_PROMPT_AGENT"),
        &lossy("CODEX_SESSION_ID"),
        &lossy("CODEX_THREAD_ID"),
        &lossy("CLAUDECODE"),
        &lossy("AI_AGENT"),
    )
}

/// Picks the symbol for `agent` from a `name=symbol,name=symbol` list, falling
/// back to `default_symbol`.
fn agent_symbol_for<'a>(agent: &str, symbols: &'a str, default_symbol: &'a str) -> &'a str {
    symbols
        .split(',')
        .filter_map(|entry| entry.split_once('='))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case(agent))
        .map_or(default_symbol, |(_, symbol)| symbol.trim())
}

/// Set by plain mode: symbols made of private-use (icon font) characters are
/// then replaced by words, because a program reading the terminal cannot tell
/// what such a glyph depicts.
static TEXT_SYMBOLS: AtomicBool = AtomicBool::new(false);

/// Turns the replacement of icon-font symbols by words on or off.
pub fn use_text_symbols(enabled: bool) {
    TEXT_SYMBOLS.store(enabled, Ordering::Relaxed);
}

/// Whether `symbol` contains a private-use character, as icon fonts such as
/// Nerd Fonts use for their glyphs.
#[must_use]
pub fn has_private_use(symbol: &str) -> bool {
    symbol.chars().any(|character| {
        matches!(
            character,
            '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{10_0000}'..='\u{10_fffd}'
        )
    })
}

/// Returns `fallback` in place of an icon-font `symbol` when `text` is set.
#[must_use]
pub fn symbol_or_fallback<'a>(symbol: &'a str, fallback: &'a str, text: bool) -> &'a str {
    if text && has_private_use(symbol) {
        fallback
    } else {
        symbol
    }
}

/// The symbol to print: `symbol`, or `fallback` when plain mode asked for
/// words and `symbol` is an icon-font glyph.
#[must_use]
pub fn readable_symbol<'a>(symbol: &'a str, fallback: &'a str) -> &'a str {
    symbol_or_fallback(symbol, fallback, text_symbols_enabled())
}

/// An ahead/behind marker such as `<symbol>2`, with an icon-font `ahead` or
/// `behind` symbol replaced by the built-in arrow when `text` is set.
///
/// The marker is built by `slick precmd`; the replacement happens where the
/// prompt is rendered, so it does not depend on how that process was started.
#[must_use]
pub fn readable_remote_marker(marker: &str, ahead: &str, behind: &str, text: bool) -> String {
    if text {
        for (symbol, arrow) in [(behind, "\u{21e3}"), (ahead, "\u{21e1}")] {
            // The rest must be the count, so that one symbol being a prefix
            // of the other cannot select the wrong arrow.
            if has_private_use(symbol)
                && let Some(count) = marker.strip_prefix(symbol)
                && !count.is_empty()
                && count.bytes().all(|byte| byte.is_ascii_digit())
            {
                return format!("{arrow}{count}");
            }
        }
    }
    marker.to_string()
}

/// Whether plain mode asked for words in place of icon-font symbols.
#[must_use]
pub fn text_symbols_enabled() -> bool {
    TEXT_SYMBOLS.load(Ordering::Relaxed)
}

/// Formats a marker that has no text form of its own, such as the Toolbx one:
/// `(<symbol> name)`, or `(word name)` when the symbol has to be a word.
fn format_named_marker(symbol: &str, word: &str, name: &str, short: bool) -> String {
    if readable_symbol(symbol, "") == symbol {
        if short {
            format!("({symbol})")
        } else {
            format_context_marker(symbol, name)
        }
    } else {
        format_symbol_marker("", word, &format!("{word} {name}"), short)
    }
}

/// Whether the prompt should be rendered without colours or escape codes.
///
/// `1`/`true`/`yes`/`on` forces it, `0`/`false`/`no`/`off` forbids it, and any
/// other value (the default `auto`) follows agent detection.
#[must_use]
pub fn plain_mode_enabled(setting: &str, agent_detected: bool) -> bool {
    match setting {
        "1" | "true" | "yes" | "on" => true,
        "0" | "false" | "no" | "off" => false,
        _ => agent_detected,
    }
}

fn get_aws_label_from_env_vars(
    profile: &str,
    region: &str,
    default_region: &str,
    access_key: &str,
    secret_key: &str,
    session_token: &str,
) -> Option<String> {
    if !profile.is_empty() {
        return Some(format!("aws {profile}"));
    }

    if !region.is_empty() {
        return Some(format!("aws {region}"));
    }

    if !default_region.is_empty() {
        return Some(format!("aws {default_region}"));
    }

    if !access_key.is_empty() || !secret_key.is_empty() || !session_token.is_empty() {
        return Some("aws".to_string());
    }

    None
}

fn get_aws_label() -> Option<String> {
    get_aws_label_from_env_vars(
        &get_env_var("AWS_PROFILE"),
        &get_env_var("AWS_REGION"),
        &get_env_var("AWS_DEFAULT_REGION"),
        &get_env_var("AWS_ACCESS_KEY_ID"),
        &get_env_var("AWS_SECRET_ACCESS_KEY"),
        &get_env_var("AWS_SESSION_TOKEN"),
    )
}

/// Kubeconfig files larger than this are not read for their context.
const KUBECONFIG_MAX_BYTES: u64 = 1024 * 1024;
/// Longest context name shown, in characters.
const K8S_CONTEXT_MAX_LEN: usize = 64;

/// The `current-context` of a kubeconfig document, YAML or JSON.
///
/// Only the top-level key is looked for, with a line scan: the prompt needs
/// one value and must stay fast, so the file is not parsed as YAML.
fn parse_current_context(kubeconfig: &str) -> Option<String> {
    kubeconfig.lines().find_map(|line| {
        let value = line
            .strip_prefix("current-context:")
            .or_else(|| line.trim_start().strip_prefix("\"current-context\":"))?
            .trim()
            .trim_end_matches(',')
            .trim_end();
        let value = match value.as_bytes() {
            [quote @ (b'"' | b'\''), ..] => {
                let quote = char::from(*quote);
                value.get(1..)?.split(quote).next()?
            }
            // An unquoted YAML scalar ends where a comment starts.
            _ => value.split(" #").next()?.trim_end(),
        };
        (!value.is_empty()).then(|| value.to_string())
    })
}

/// The context `kubectl` would use: the first `current-context` set by a file
/// listed in `KUBECONFIG`. Missing, unreadable and oversized files are skipped.
fn current_k8s_context(kubeconfig: &str) -> Option<String> {
    kubeconfig
        .split(':')
        .filter(|path| !path.trim().is_empty())
        .find_map(|path| {
            let file = fs::File::open(path.trim()).ok()?;
            let mut content = String::new();
            file.take(KUBECONFIG_MAX_BYTES)
                .read_to_string(&mut content)
                .ok()?;
            parse_current_context(&content)
        })
}

/// A context name fit for the prompt: without control characters, at most
/// `K8S_CONTEXT_MAX_LEN` characters, and shortened unless `full` is set.
///
/// Shortening keeps the cluster name of an EKS ARN
/// (`arn:aws:eks:region:account:cluster/name`) and otherwise cuts at the
/// first dot, so `dev-01-api.example.ts.net` becomes `dev-01-api`.
fn display_k8s_context(context: &str, full: bool) -> Option<String> {
    let shortened = if full {
        context
    } else if let Some((arn, cluster)) = context.rsplit_once(":cluster/")
        && arn.starts_with("arn:")
        && !cluster.is_empty()
    {
        cluster
    } else {
        match context.split_once('.') {
            Some((host, _)) if !host.is_empty() => host,
            _ => context,
        }
    };
    let name: String = shortened
        .chars()
        .filter(|character| !character.is_control())
        .take(K8S_CONTEXT_MAX_LEN)
        .collect();
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_string())
}

/// Kubernetes label for `KUBECONFIG`: `k8s <current context>`, or when no
/// listed file sets one, `k8s <file name of the first entry>`.
fn get_k8s_label_from_kubeconfig(kubeconfig: &str, full_context: bool) -> Option<String> {
    if kubeconfig.is_empty() {
        return None;
    }

    if let Some(context) = current_k8s_context(kubeconfig)
        .and_then(|context| display_k8s_context(&context, full_context))
    {
        return Some(format!("k8s {context}"));
    }

    let first_path = kubeconfig.split(':').next().unwrap_or_default().trim();
    if first_path.is_empty() {
        return Some("k8s".to_string());
    }

    let name = Path::new(first_path)
        .file_name()
        .and_then(|segment| segment.to_str())
        .filter(|segment| !segment.is_empty());

    Some(name.map_or_else(|| "k8s".to_string(), |segment| format!("k8s {segment}")))
}

fn get_k8s_label() -> Option<String> {
    get_k8s_label_from_kubeconfig(
        &get_env_var("KUBECONFIG"),
        get_env("SLICK_PROMPT_K8S_FULL_CONTEXT") == "1",
    )
}

/// Ansible label from the environment: `ansible <inventory>` when
/// `ANSIBLE_INVENTORY` names one (basename of the first entry), plain
/// `ansible` when any other `ANSIBLE_*` variable is set.
fn get_ansible_label_from_env_vars(inventory: &str, any_ansible_var: bool) -> Option<String> {
    let first_entry = inventory.split(',').next().unwrap_or_default().trim();
    let name = Path::new(first_entry)
        .file_name()
        .and_then(|segment| segment.to_str())
        .filter(|segment| !segment.is_empty());

    name.map_or_else(
        || any_ansible_var.then(|| "ansible".to_string()),
        |name| Some(format!("ansible {name}")),
    )
}

fn get_ansible_label() -> Option<String> {
    let any_ansible_var = std::env::vars_os()
        .any(|(name, value)| !value.is_empty() && name.as_encoded_bytes().starts_with(b"ANSIBLE_"));
    if !any_ansible_var {
        return None;
    }
    get_ansible_label_from_env_vars(&get_env_var("ANSIBLE_INVENTORY"), any_ansible_var)
}

#[must_use]
pub fn collect_context_markers(short: bool) -> Vec<ContextMarker> {
    let mut markers = Vec::with_capacity(7);

    if let Some(agent_name) = get_agent_name() {
        let symbol = readable_symbol(
            agent_symbol_for(
                &agent_name,
                get_env("SLICK_PROMPT_AGENT_SYMBOLS"),
                get_env("SLICK_PROMPT_AGENT_SYMBOL"),
            ),
            "",
        );
        markers.push(ContextMarker {
            color: get_env("SLICK_PROMPT_AGENT_COLOR").to_string(),
            text: if short && !symbol.is_empty() {
                format!("({symbol})")
            } else {
                format_context_marker(symbol, &agent_name)
            },
        });
    }

    if let Some(toolbox_name) = get_toolbox_name() {
        markers.push(ContextMarker {
            color: get_env("SLICK_PROMPT_TOOLBOX_COLOR").to_string(),
            text: format_named_marker(
                get_env("SLICK_PROMPT_TOOLBOX_SYMBOL"),
                "toolbox",
                &toolbox_name,
                short,
            ),
        });
    }

    if let Some(devpod_name) = get_devpod_name() {
        markers.push(ContextMarker {
            color: get_env("SLICK_PROMPT_DEVPOD_COLOR").to_string(),
            text: format_named_marker(
                get_env("SLICK_PROMPT_DEVPOD_SYMBOL"),
                "devpod",
                &devpod_name,
                short,
            ),
        });
    }

    if let Some(aws_label) = get_aws_label() {
        markers.push(ContextMarker {
            color: get_env("SLICK_PROMPT_AWS_COLOR").to_string(),
            text: format_symbol_marker(
                readable_symbol(get_env("SLICK_PROMPT_AWS_SYMBOL"), ""),
                "aws",
                &aws_label,
                short,
            ),
        });
    }

    if let Some(k8s_label) = get_k8s_label() {
        markers.push(ContextMarker {
            color: get_env("SLICK_PROMPT_K8S_COLOR").to_string(),
            text: format_symbol_marker(
                readable_symbol(get_env("SLICK_PROMPT_K8S_SYMBOL"), ""),
                "k8s",
                &k8s_label,
                short,
            ),
        });
    }

    if let Some(ansible_label) = get_ansible_label() {
        markers.push(ContextMarker {
            color: get_env("SLICK_PROMPT_ANSIBLE_COLOR").to_string(),
            text: format_symbol_marker(
                readable_symbol(get_env("SLICK_PROMPT_ANSIBLE_SYMBOL"), ""),
                "ansible",
                &ansible_label,
                short,
            ),
        });
    }

    if let Some((python_env, source)) = get_python_env() {
        markers.push(ContextMarker {
            color: get_python_env_color(source),
            text: format_python_marker(
                readable_symbol(get_env("SLICK_PROMPT_PYTHON_ENV_SYMBOL"), ""),
                &python_env,
                short,
            ),
        });
    }

    markers
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::{
        K8S_CONTEXT_MAX_LEN, display_k8s_context, format_context_marker,
        get_aws_label_from_env_vars, get_devpod_name_from_env_vars, get_k8s_label_from_kubeconfig,
        get_toolbox_name_from_paths, parse_current_context, parse_pyenv_name, parse_toolbox_name,
        parse_virtual_env_name, strip_pipenv_hash_suffix,
    };
    use super::{
        agent_name_from_ai_agent, agent_symbol_for, format_python_marker, format_symbol_marker,
        get_agent_name_from_env_vars, get_ansible_label_from_env_vars, has_private_use,
        plain_mode_enabled, readable_remote_marker, sanitize_agent_name, symbol_or_fallback,
    };
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_agent_name_from_ai_agent_takes_the_tool_name() {
        assert_eq!(
            agent_name_from_ai_agent("claude-code_2-1-337_agent"),
            Some("claude".to_string())
        );
        assert_eq!(
            agent_name_from_ai_agent("gemini_1-0_agent"),
            Some("gemini".to_string())
        );
        assert_eq!(agent_name_from_ai_agent("Aider"), Some("aider".to_string()));
        assert_eq!(agent_name_from_ai_agent(""), None);
        assert_eq!(agent_name_from_ai_agent("_x"), None);
    }

    #[test]
    fn test_sanitize_agent_name_drops_prompt_metacharacters() {
        assert_eq!(
            sanitize_agent_name("$(id)%F{1}`x`"),
            Some("idf1x".to_string())
        );
        assert_eq!(sanitize_agent_name("%$`\\ "), None);
        assert_eq!(
            sanitize_agent_name(&"a".repeat(100)).map(|name| name.len()),
            Some(24)
        );
    }

    #[test]
    fn test_agent_detection_precedence() {
        let detect = get_agent_name_from_env_vars;
        assert_eq!(detect("", "", "", "", ""), None);
        assert_eq!(detect("", "", "", "1", ""), Some("claude".to_string()));
        assert_eq!(detect("", "abc", "", "", ""), Some("codex".to_string()));
        assert_eq!(detect("", "", "abc", "", ""), Some("codex".to_string()));
        // Codex started from Claude Code inherits its variables: innermost wins.
        assert_eq!(
            detect("", "abc", "", "1", "claude-code_2_agent"),
            Some("codex".to_string())
        );
        assert_eq!(
            detect("", "", "", "", "gemini_1_agent"),
            Some("gemini".to_string())
        );
        assert_eq!(
            detect("Custom", "abc", "", "1", "x_1"),
            Some("custom".to_string())
        );
        // Present but nameless still counts as an agent, as slick.zsh assumes.
        assert_eq!(detect("!!!", "", "", "", ""), Some("agent".to_string()));
        assert_eq!(detect("", "", "", "", "_runner"), Some("agent".to_string()));
    }

    #[test]
    fn test_agent_detection_can_be_switched_off() {
        for value in ["0", "false", "no", "off"] {
            assert_eq!(
                get_agent_name_from_env_vars(value, "abc", "", "1", "x_1"),
                None
            );
        }
    }

    #[test]
    fn test_agent_symbol_for_uses_the_per_agent_map() {
        let map = "claude=✳, Codex = ◎ ,broken,=x";
        assert_eq!(agent_symbol_for("claude", map, "🤖"), "✳");
        assert_eq!(agent_symbol_for("codex", map, "🤖"), "◎");
        assert_eq!(agent_symbol_for("gemini", map, "🤖"), "🤖");
        assert_eq!(agent_symbol_for("claude", "", "🤖"), "🤖");
    }

    #[test]
    fn test_format_symbol_marker_replaces_the_word_with_the_symbol() {
        assert_eq!(
            format_symbol_marker("󰸏", "aws", "aws prod", false),
            "(󰸏 prod)"
        );
        assert_eq!(format_symbol_marker("󰸏", "aws", "aws", false), "(󰸏)");
        assert_eq!(format_symbol_marker("󰸏", "aws", "aws prod", true), "(󰸏)");
        assert_eq!(
            format_symbol_marker("󱃾", "k8s", "k8s dev", false),
            "(󱃾 dev)"
        );
        // Only the one separator is removed; leading spaces in the name stay.
        assert_eq!(
            format_symbol_marker("󱃾", "k8s", "k8s   dev", false),
            "(󱃾   dev)"
        );
        // A detail that merely starts with the word is kept intact.
        assert_eq!(
            format_symbol_marker("󰸏", "aws", "aws aws-prod", false),
            "(󰸏 aws-prod)"
        );
    }

    #[test]
    fn test_format_symbol_marker_without_a_symbol_keeps_the_text_form() {
        assert_eq!(
            format_symbol_marker("", "aws", "aws prod", false),
            "(aws prod)"
        );
        assert_eq!(format_symbol_marker("", "aws", "aws", false), "(aws)");
        assert_eq!(format_symbol_marker("", "k8s", "k8s dev", true), "(k8s)");
    }

    #[test]
    fn test_ansible_label() {
        let label = get_ansible_label_from_env_vars;
        assert_eq!(label("", false), None);
        assert_eq!(label("", true), Some("ansible".to_string()));
        assert_eq!(
            label("inventory/hosts-prod.yml,other.yml", true),
            Some("ansible hosts-prod.yml".to_string())
        );
        // An inline host list ("host1,") has no file name worth showing twice.
        assert_eq!(label(" , ", true), Some("ansible".to_string()));
    }

    #[test]
    fn test_format_python_marker() {
        assert_eq!(format_python_marker("", "project", false), "(project)");
        assert_eq!(format_python_marker("", "project", true), "(py)");
        assert_eq!(format_python_marker("󰌠", "project", false), "(󰌠 project)");
        assert_eq!(format_python_marker("󰌠", "project", true), "(󰌠)");
    }

    #[test]
    fn test_plain_mode_setting() {
        for on in ["1", "true", "yes", "on"] {
            assert!(plain_mode_enabled(on, false));
        }
        for off in ["0", "false", "no", "off"] {
            assert!(!plain_mode_enabled(off, true));
        }
        for auto in ["auto", "", "garbage"] {
            assert!(plain_mode_enabled(auto, true));
            assert!(!plain_mode_enabled(auto, false));
        }
    }

    #[test]
    fn test_parse_toolbox_name_returns_container_name() {
        let containerenv = "engine=\"podman\"\nname=\"codex\"\nid=\"abc\"\n";
        assert_eq!(parse_toolbox_name(containerenv), Some("codex".to_string()));
    }

    #[test]
    fn test_parse_toolbox_name_returns_none_when_name_is_missing() {
        let containerenv = "engine=\"podman\"\nimage=\"fedora-toolbox:43\"\n";
        assert_eq!(parse_toolbox_name(containerenv), None);
    }

    #[test]
    fn test_get_toolbox_name_from_paths_requires_toolboxenv_file() {
        let tempdir = tempdir().expect("tempdir should be created");
        let containerenv_path = tempdir.path().join(".containerenv");
        fs::write(&containerenv_path, "name=\"codex\"\n").expect("containerenv should be written");

        let missing_toolboxenv = tempdir.path().join(".toolboxenv");
        assert_eq!(
            get_toolbox_name_from_paths(&missing_toolboxenv, &containerenv_path),
            None
        );
    }

    #[test]
    fn test_get_toolbox_name_from_paths_returns_name_for_toolbox() {
        let tempdir = tempdir().expect("tempdir should be created");
        let toolboxenv_path = tempdir.path().join(".toolboxenv");
        let containerenv_path = tempdir.path().join(".containerenv");

        fs::write(&toolboxenv_path, "").expect("toolboxenv should be written");
        fs::write(&containerenv_path, "engine=\"podman\"\nname=\"codex\"\n")
            .expect("containerenv should be written");

        assert_eq!(
            get_toolbox_name_from_paths(&toolboxenv_path, &containerenv_path),
            Some("codex".to_string())
        );
    }

    #[test]
    fn test_has_private_use_detects_icon_font_glyphs() {
        for glyph in ["\u{e0a0}", "\u{f487}", "\u{f10fe}", "a\u{100000}"] {
            assert!(has_private_use(glyph), "{glyph:?}");
        }
        for text in ["", "aws", "\u{2601}", "\u{1f916}", "\u{21e1}"] {
            assert!(!has_private_use(text), "{text:?}");
        }
    }

    #[test]
    fn test_symbol_or_fallback_only_replaces_icon_font_glyphs_in_text_mode() {
        assert_eq!(
            symbol_or_fallback("\u{f456}", "auth-failed", true),
            "auth-failed"
        );
        assert_eq!(
            symbol_or_fallback("\u{f456}", "auth-failed", false),
            "\u{f456}"
        );
        assert_eq!(
            symbol_or_fallback("\u{1f512}", "auth-failed", true),
            "\u{1f512}"
        );
        assert_eq!(symbol_or_fallback("", "auth-failed", true), "");
    }

    #[test]
    fn test_readable_remote_marker_swaps_icon_font_arrows_in_text_mode() {
        let (ahead, behind) = ("\u{f176}", "\u{f175}");
        assert_eq!(
            readable_remote_marker("\u{f176}3", ahead, behind, true),
            "\u{21e1}3"
        );
        assert_eq!(
            readable_remote_marker("\u{f175}12", ahead, behind, true),
            "\u{21e3}12"
        );
        assert_eq!(
            readable_remote_marker("\u{f176}3", ahead, behind, false),
            "\u{f176}3"
        );
        // One symbol may be a prefix of the other.
        let (long, short) = ("\u{f176}\u{f177}", "\u{f176}");
        assert_eq!(
            readable_remote_marker("\u{f176}\u{f177}3", long, short, true),
            "\u{21e1}3"
        );
        assert_eq!(
            readable_remote_marker("\u{f176}2", long, short, true),
            "\u{21e3}2"
        );
        assert_eq!(
            readable_remote_marker("\u{f176}+3", "\u{f176}+", short, true),
            "\u{21e1}3"
        );
        // Ordinary arrows and markers built with other settings are left alone.
        assert_eq!(readable_remote_marker("+3", "+", "-", true), "+3");
        assert_eq!(
            readable_remote_marker("\u{e0b0}3", ahead, behind, true),
            "\u{e0b0}3"
        );
    }

    #[test]
    fn test_format_context_marker_with_symbol() {
        assert_eq!(format_context_marker("▣", "codex"), "(▣ codex)");
    }

    #[test]
    fn test_format_context_marker_without_symbol() {
        assert_eq!(format_context_marker("", "codex"), "(codex)");
    }

    #[test]
    fn test_get_devpod_name_returns_workspace_id() {
        assert_eq!(
            get_devpod_name_from_env_vars("true", "hfile"),
            Some("hfile".to_string())
        );
    }

    #[test]
    fn test_get_devpod_name_falls_back_to_devpod() {
        assert_eq!(
            get_devpod_name_from_env_vars("true", ""),
            Some("devpod".to_string())
        );
    }

    #[test]
    fn test_get_devpod_name_returns_none_when_unset() {
        assert_eq!(get_devpod_name_from_env_vars("", "hfile"), None);
    }

    #[test]
    fn test_parse_virtual_env_name_returns_last_path_segment() {
        assert_eq!(
            parse_virtual_env_name("/tmp/venvs/project", false),
            Some("project".to_string())
        );
    }

    #[test]
    fn test_parse_virtual_env_name_strips_pipenv_hash() {
        assert_eq!(
            parse_virtual_env_name("/tmp/venvs/project-a1b2c3d4", true),
            Some("project".to_string())
        );
    }

    #[test]
    fn test_strip_pipenv_hash_suffix_preserves_internal_hyphens() {
        assert_eq!(strip_pipenv_hash_suffix("my-app-a1b2c3d4"), "my-app");
    }

    #[test]
    fn test_strip_pipenv_hash_suffix_keeps_custom_names() {
        assert_eq!(strip_pipenv_hash_suffix("custom-env"), "custom-env");
    }

    #[test]
    fn test_parse_virtual_env_name_keeps_non_pipenv_hyphenated_name() {
        assert_eq!(
            parse_virtual_env_name("/tmp/venvs/custom-env", false),
            Some("custom-env".to_string())
        );
    }

    #[test]
    fn test_parse_pyenv_name_handles_virtualenv_style_names() {
        assert_eq!(
            parse_pyenv_name("3.12.1/envs/project"),
            Some("project".to_string())
        );
    }

    #[test]
    fn test_parse_pyenv_name_handles_multiple_versions() {
        assert_eq!(
            parse_pyenv_name("3.12.1:system"),
            Some("3.12.1".to_string())
        );
    }

    #[test]
    fn test_parse_pyenv_name_skips_system_when_real_env_exists() {
        assert_eq!(
            parse_pyenv_name("system:3.12.1/envs/project"),
            Some("project".to_string())
        );
    }

    #[test]
    fn test_parse_pyenv_name_returns_none_for_system_only() {
        assert_eq!(parse_pyenv_name("system"), None);
    }

    #[test]
    fn test_parse_pyenv_name_ignores_empty_entries_and_whitespace() {
        assert_eq!(
            parse_pyenv_name(" : system : 3.11.8 "),
            Some("3.11.8".to_string())
        );
    }

    #[test]
    fn test_get_aws_label_prefers_profile() {
        assert_eq!(
            get_aws_label_from_env_vars("prod", "eu-central-1", "", "", "", ""),
            Some("aws prod".to_string())
        );
    }

    #[test]
    fn test_get_aws_label_falls_back_to_region() {
        assert_eq!(
            get_aws_label_from_env_vars("", "eu-central-1", "", "", "", ""),
            Some("aws eu-central-1".to_string())
        );
    }

    #[test]
    fn test_get_aws_label_falls_back_to_default_region() {
        assert_eq!(
            get_aws_label_from_env_vars("", "", "us-east-1", "", "", ""),
            Some("aws us-east-1".to_string())
        );
    }

    #[test]
    fn test_get_aws_label_falls_back_to_generic_marker() {
        assert_eq!(
            get_aws_label_from_env_vars("", "", "", "AKIA...", "secret", ""),
            Some("aws".to_string())
        );
    }

    #[test]
    fn test_get_aws_label_returns_none_when_unset() {
        assert_eq!(get_aws_label_from_env_vars("", "", "", "", "", ""), None);
    }

    #[test]
    fn test_parse_current_context_reads_the_top_level_key() {
        for (kubeconfig, expected) in [
            (
                "apiVersion: v1\ncurrent-context: dev\nkind: Config\n",
                Some("dev"),
            ),
            ("current-context: \"quoted name\"\n", Some("quoted name")),
            ("current-context: 'single'  # note\n", Some("single")),
            ("current-context: dev # the dev cluster\n", Some("dev")),
            ("current-context:   spaced  \r\n", Some("spaced")),
            (
                "{\n  \"current-context\": \"json-ctx\",\n  \"kind\": \"Config\"\n}",
                Some("json-ctx"),
            ),
            // Unset, empty, or only present as a nested key or a longer one.
            ("kind: Config\n", None),
            ("current-context: \"\"\n", None),
            ("current-context:\n", None),
            ("contexts:\n- context:\n    current-context: nested\n", None),
            ("current-context-backup: old\n", None),
            ("", None),
        ] {
            assert_eq!(
                parse_current_context(kubeconfig).as_deref(),
                expected,
                "{kubeconfig:?}"
            );
        }
    }

    #[test]
    fn test_display_k8s_context_shortens_long_names() {
        for (context, full, expected) in [
            ("dev", false, Some("dev")),
            ("uk-dev-01-api.example.ts.net", false, Some("uk-dev-01-api")),
            (
                "uk-dev-01-api.example.ts.net",
                true,
                Some("uk-dev-01-api.example.ts.net"),
            ),
            (
                "arn:aws:eks:eu-central-1:123456789012:cluster/prod",
                false,
                Some("prod"),
            ),
            (
                "arn:aws:eks:eu-central-1:123456789012:cluster/prod",
                true,
                Some("arn:aws:eks:eu-central-1:123456789012:cluster/prod"),
            ),
            ("admin@fi-prod-01", false, Some("admin@fi-prod-01")),
            (".hidden", false, Some(".hidden")),
            ("a\u{1b}[31mb\u{7}", false, Some("a[31mb")),
            ("\u{1b}", false, None),
        ] {
            assert_eq!(
                display_k8s_context(context, full).as_deref(),
                expected,
                "{context:?}"
            );
        }
        let long = "x".repeat(200);
        assert_eq!(
            display_k8s_context(&long, true).map(|name| name.len()),
            Some(K8S_CONTEXT_MAX_LEN)
        );
    }

    #[test]
    fn test_get_k8s_label_prefers_the_current_context() {
        let dir = tempfile::tempdir().expect("temp dir");
        let write = |name: &str, content: &str| {
            let path = dir.path().join(name);
            fs::write(&path, content).expect("write kubeconfig");
            path.to_string_lossy().into_owned()
        };
        let without = write("no-context", "kind: Config\n");
        let dev = write("kubeconfig", "current-context: dev.example.net\n");
        let prod = write("other", "current-context: prod\n");
        let missing = dir.path().join("missing").to_string_lossy().into_owned();

        // The first file that sets a context wins, as with kubectl.
        assert_eq!(
            get_k8s_label_from_kubeconfig(&format!("{missing}:{without}:{dev}:{prod}"), false),
            Some("k8s dev".to_string())
        );
        assert_eq!(
            get_k8s_label_from_kubeconfig(&dev, true),
            Some("k8s dev.example.net".to_string())
        );
        // No context anywhere: the file name of the first entry, as before.
        assert_eq!(
            get_k8s_label_from_kubeconfig(&format!("{without}:{missing}"), false),
            Some("k8s no-context".to_string())
        );
    }

    #[test]
    fn test_get_k8s_label_uses_first_kubeconfig_basename() {
        assert_eq!(
            get_k8s_label_from_kubeconfig("/nonexistent/dev:/nonexistent/prod", false),
            Some("k8s dev".to_string())
        );
    }

    #[test]
    fn test_get_k8s_label_falls_back_when_first_entry_is_empty() {
        assert_eq!(
            get_k8s_label_from_kubeconfig(":/nonexistent/prod", false),
            Some("k8s".to_string())
        );
    }

    #[test]
    fn test_get_k8s_label_falls_back_when_basename_is_missing() {
        assert_eq!(
            get_k8s_label_from_kubeconfig("/", false),
            Some("k8s".to_string())
        );
    }

    #[test]
    fn test_get_k8s_label_returns_none_when_unset() {
        assert_eq!(get_k8s_label_from_kubeconfig("", false), None);
    }
}
