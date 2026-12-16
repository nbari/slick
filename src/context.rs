use crate::{get_env, get_env_var, get_env_var_or};
use std::{
    fs,
    io::Read as _,
    os::unix::fs::OpenOptionsExt as _,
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

fn get_pod_workspace_from_env_vars(
    active: &str,
    workspace_id: &str,
    fallback: &str,
) -> Option<String> {
    if active.is_empty() {
        return None;
    }

    let name = if workspace_id.is_empty() {
        fallback
    } else {
        workspace_id
    };
    Some(name.to_string())
}

fn get_devpod_name() -> Option<String> {
    get_pod_workspace_from_env_vars(
        &get_env_var("DEVPOD"),
        &get_env_var("DEVPOD_WORKSPACE_ID"),
        "devpod",
    )
}

fn get_sshpod_name() -> Option<String> {
    get_pod_workspace_from_env_vars(
        &get_env_var("SSHPOD"),
        &get_env_var("SSHPOD_WORKSPACE_ID"),
        "",
    )
}

pub(crate) fn workspace_marker_active() -> bool {
    get_devpod_name().is_some() || get_sshpod_name().is_some()
}

fn sshpod_marker(short: bool) -> Option<ContextMarker> {
    let name = get_sshpod_name()?;
    let label = if name.is_empty() {
        "sshpod".to_string()
    } else {
        format!("sshpod {name}")
    };
    let color = match get_env("SLICK_PROMPT_SSHPOD_COLOR") {
        "gradient" if short || name.is_empty() || text_symbols_enabled() => "#2DD4BF",
        color => color,
    };
    Some(ContextMarker {
        color: color.to_string(),
        text: format_symbol_marker(
            readable_symbol(get_env("SLICK_PROMPT_SSHPOD_SYMBOL"), ""),
            "sshpod",
            &label,
            short,
        ),
    })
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

/// Picks the value for `agent` from a `name=value,name=value` list, falling
/// back to `default_symbol`.
pub(crate) fn agent_symbol_for<'a>(
    agent: &str,
    symbols: &'a str,
    default_symbol: &'a str,
) -> &'a str {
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
        // The longer symbol first: one may be a prefix of the other.
        let mut symbols = [(behind, "\u{21e3}"), (ahead, "\u{21e1}")];
        symbols.sort_by_key(|(symbol, _)| std::cmp::Reverse(symbol.len()));
        for (symbol, arrow) in symbols {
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

/// Extract only a network host and explicit port. Never use the raw address as a label.
fn bao_target(address: &str) -> Option<String> {
    let uri = address.parse::<http::Uri>().ok()?;
    if !matches!(uri.scheme_str(), Some("http" | "https")) {
        return None;
    }
    let authority = uri.authority()?;
    let host = authority.host();
    let target = authority.as_str().rsplit('@').next()?;
    if host.is_empty() {
        return None;
    }
    match target.strip_prefix(host)? {
        "" => Some(host.to_owned()),
        suffix => {
            let port = suffix.strip_prefix(':')?.parse::<u16>().ok()?;
            Some(format!("{host}:{port}"))
        }
    }
}

fn get_bao_label() -> Option<String> {
    let address = std::env::var_os("BAO_ADDR")
        .filter(|value| !value.is_empty())
        .or_else(|| std::env::var_os("VAULT_ADDR").filter(|value| !value.is_empty()))?;
    Some(
        address
            .to_str()
            .and_then(bao_target)
            .map_or_else(|| "bao".to_string(), |target| format!("bao {target}")),
    )
}

/// A kubeconfig larger than this is not searched for its context.
const KUBECONFIG_MAX_BYTES: u64 = 1024 * 1024;
/// At most this many `KUBECONFIG` entries are opened for one prompt.
const KUBECONFIG_MAX_FILES: usize = 32;
/// Longest context name shown, in characters.
const K8S_CONTEXT_MAX_LEN: usize = 64;

/// What one `KUBECONFIG` entry says about the current context.
#[derive(Debug, PartialEq, Eq)]
enum KubeconfigContext {
    /// The file sets this context.
    Found(String),
    /// The file does not exist.
    Missing,
    /// The file sets no context: the next entry decides.
    Absent,
    /// The file cannot be read as a kubeconfig (not a regular file, no
    /// permission, too large, not UTF-8) or is written in a form this scan
    /// does not read. No context is shown and no later entry is used: a
    /// wrong name is worse than the file name.
    Unknown,
}

/// The value of a YAML scalar written on one line. Only plain, unescaped
/// forms are read; anchors, tags, block scalars, escapes and values that are
/// not strings are `Unknown`.
fn yaml_scalar(raw: &str) -> KubeconfigContext {
    use KubeconfigContext::{Absent, Found, Unknown};

    let raw = raw.trim_matches(BLANKS);
    let Some(first) = raw.chars().next() else {
        return Absent;
    };
    if first == '#' {
        return Absent;
    }
    if first == '"' || first == '\'' {
        let Some((value, rest)) = raw.get(1..).and_then(|body| body.split_once(first)) else {
            return Unknown;
        };
        // After the closing quote only a comment may follow; `''` and `\` are
        // escapes, which are not decoded.
        let comment = rest.trim_start_matches(BLANKS);
        let rest_is_comment =
            comment.is_empty() || (comment.starts_with('#') && comment.len() < rest.len());
        if !rest_is_comment || value.contains('\\') || value.chars().any(char::is_control) {
            return Unknown;
        }
        return if value.is_empty() {
            Absent
        } else {
            Found(value.to_string())
        };
    }

    // An unquoted scalar ends where a comment starts.
    let end = [raw.find(" #"), raw.find("\t#")]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(raw.len());
    let value = raw.get(..end).unwrap_or(raw).trim_end_matches(BLANKS);
    if matches!(value, "null" | "Null" | "NULL" | "~") {
        return Absent;
    }
    let lowercase = value.to_ascii_lowercase();
    // YAML reads these as numbers, dates or booleans, which `kubectl` rejects.
    let digits = lowercase.trim_start_matches(['+', '-']);
    let radix_number = ["0x", "0o", "0b"].iter().any(|prefix| {
        digits
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.chars().all(|c| c.is_ascii_hexdigit() || c == '_'))
    });
    let decimal_number = first.is_ascii_digit()
        && value.matches('.').count() <= 1
        && lowercase
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '_' | '.' | ':' | 'e' | '+' | '-'));
    let not_a_string = radix_number
        || decimal_number
        || value.parse::<f64>().is_ok()
        || matches!(
            lowercase.as_str(),
            "true" | "false" | "yes" | "no" | "on" | "off" | "y" | "n" | ".inf" | ".nan"
        );
    let plain = (first.is_alphanumeric() || matches!(first, '_' | '.' | '/'))
        && !value.contains(": ")
        && !value.ends_with(':')
        && !value.chars().any(char::is_control);
    if plain && !not_a_string {
        Found(value.to_string())
    } else {
        Unknown
    }
}

/// A JSON kubeconfig: only its top-level `current-context` is read.
#[derive(serde::Deserialize)]
struct JsonKubeconfig {
    #[serde(rename = "current-context", default)]
    current_context: Option<String>,
}

fn parse_json_current_context(document: &str) -> KubeconfigContext {
    match serde_json::from_str::<JsonKubeconfig>(document) {
        Ok(JsonKubeconfig {
            current_context: Some(context),
        }) if !context.is_empty() => KubeconfigContext::Found(context),
        Ok(_) => KubeconfigContext::Absent,
        // Not JSON, a value that is not a string, or the key given twice.
        Err(_) => KubeconfigContext::Unknown,
    }
}

const BLANKS: [char; 2] = [' ', '\t'];

/// The text after the quoted scalar that `text` starts with, or `None` when
/// its closing quote is not on this line.
fn after_quoted(text: &str) -> Option<&str> {
    let mut characters = text.char_indices();
    let (_, quote) = characters.next()?;
    while let Some((index, character)) = characters.next() {
        if character == '\\' && quote == '"' {
            characters.next();
        } else if character == quote {
            let rest = text.get(index + character.len_utf8()..)?;
            // `''` is an escaped quote inside single quotes.
            if quote == '\'' && rest.starts_with('\'') {
                characters.next();
            } else {
                return Some(rest);
            }
        }
    }
    None
}

/// Whether the flow collection that `text` starts with ends on this line.
fn flow_closed(text: &str) -> bool {
    let mut depth = 0_usize;
    let mut rest = text;
    while let Some(character) = rest.chars().next() {
        match character {
            '"' | '\'' => {
                let Some(after) = after_quoted(rest) else {
                    return false;
                };
                rest = after;
                continue;
            }
            '{' | '[' => depth = depth.saturating_add(1),
            '}' | ']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return true;
                }
            }
            _ => {}
        }
        rest = rest.get(character.len_utf8()..).unwrap_or_default();
    }
    false
}

/// Whether a line, at any depth, starts a quoted scalar or a flow collection
/// that does not end on it, or ends one. The other lines of such a value may
/// start at the first column, where they would be taken for top-level keys,
/// so a document with one is not read at all.
fn spans_several_lines(line: &str) -> bool {
    let mut text = line.trim_start_matches(BLANKS);
    if text.starts_with(['}', ']']) {
        return true;
    }
    // List item markers.
    while let Some(rest) = text
        .strip_prefix('-')
        .filter(|rest| rest.is_empty() || rest.starts_with(BLANKS))
    {
        text = rest.trim_start_matches(BLANKS);
    }
    // A key and its value, or a lone value.
    for _ in 0..2 {
        // Tags and anchors come before the value they apply to.
        while text.starts_with(['!', '&']) {
            text = text
                .split_once(BLANKS)
                .map_or("", |(_, rest)| rest.trim_start_matches(BLANKS));
        }
        match text.chars().next() {
            Some('"' | '\'') => {
                let Some(after) = after_quoted(text) else {
                    return true;
                };
                // A quoted key: look at its value next.
                let Some(value) = after.trim_start_matches(BLANKS).strip_prefix(':') else {
                    return false;
                };
                text = value.trim_start_matches(BLANKS);
            }
            Some('{' | '[') => return !flow_closed(text),
            _ => {
                let Some((_, value)) = text.split_once(": ").or_else(|| text.split_once(":\t"))
                else {
                    return false;
                };
                text = value.trim_start_matches(BLANKS);
            }
        }
    }
    false
}

/// Splits a top-level `key: value` line into its key and the text after the
/// colon. `None` for anything else: such a line is not a plain mapping entry
/// (an anchor, a tag, an explicit `? key`, a bare word, `key:value`).
fn top_level_entry(line: &str) -> Option<(&str, &str)> {
    let first = line.chars().next()?;
    let (key, rest) = if first == '"' || first == '\'' {
        let (key, rest) = line.get(1..)?.split_once(first)?;
        (!key.contains('\\')).then_some((key, rest))?
    } else {
        let end = line
            .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/')))
            .unwrap_or(line.len());
        (end > 0).then(|| line.split_at(end))?
    };
    let value = rest.trim_start_matches([' ', '\t']).strip_prefix(':')?;
    (value.is_empty() || value.starts_with([' ', '\t'])).then_some((key, value))
}

fn parse_yaml_current_context(document: &str) -> KubeconfigContext {
    use KubeconfigContext::{Absent, Unknown};

    let is_content = |line: &&str| {
        let text = line.trim_start_matches(BLANKS);
        !text.is_empty() && !text.starts_with('#')
    };
    // Only YAML's own blanks are trimmed: other whitespace belongs to a name.
    let mut lines = document
        .lines()
        .map(|line| line.trim_end_matches([' ', '\t', '\r']))
        .filter(is_content);
    let mut result = Absent;
    let mut first = true;
    let mut document_marker = false;
    // A list at the first column belongs to the key above it, if that key
    // has no value of its own.
    let mut list_allowed = false;

    while let Some(line) = lines.next() {
        if first {
            if line == "---" && !document_marker {
                document_marker = true;
                continue;
            }
            first = false;
            // An indented top level is valid YAML, but then no key starts a line.
            if line.starts_with([' ', '\t']) {
                return Unknown;
            }
        }
        if spans_several_lines(line) {
            return Unknown;
        }
        let list_item = line
            .strip_prefix('-')
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(BLANKS));
        if line.starts_with(BLANKS) || (list_allowed && list_item) {
            continue;
        }
        // Anything but `key: value` at the first column: a second document,
        // a directive, a merge key, a stray word, or the end of a value that
        // spans lines.
        let Some((key, raw)) = top_level_entry(line) else {
            return Unknown;
        };
        if key == "<<" {
            return Unknown;
        }
        let value = raw.trim_start_matches(BLANKS);
        list_allowed = value.is_empty() || value.starts_with('#');
        if key != "current-context" {
            continue;
        }
        // An indented next line continues the value or nests under the key.
        let continued = lines
            .clone()
            .next()
            .is_some_and(|next| next.starts_with([' ', '\t']));
        if continued {
            return Unknown;
        }
        // The last duplicate wins, as `kubectl` reads it.
        result = yaml_scalar(raw);
        if result == Unknown {
            return Unknown;
        }
    }
    result
}

/// The `current-context` of a kubeconfig document.
///
/// The prompt needs one value and must stay fast, so YAML is scanned and not
/// parsed: only a `current-context:` key that starts a line is read, with a
/// plain or simply quoted value on the same line, which is how `kubectl`
/// writes it. JSON is parsed. Every other form (flow style, an indented top
/// level, anchors, escapes, several documents) is `Unknown`, and the caller
/// then shows the file name.
fn parse_current_context(kubeconfig: &str) -> KubeconfigContext {
    let document = kubeconfig.trim_start_matches('\u{feff}');
    // kubectl rejects control characters, even in a comment.
    let control =
        |character: char| character.is_control() && !matches!(character, '\n' | '\r' | '\t');
    if document.chars().any(control) {
        KubeconfigContext::Unknown
    } else if document
        .trim_start_matches([' ', '\r', '\n'])
        .starts_with('{')
    {
        parse_json_current_context(document)
    } else {
        parse_yaml_current_context(document)
    }
}

/// Open without waiting on a FIFO and check the file type and size on the open handle.
fn open_kubeconfig(path: &Path) -> std::io::Result<(fs::File, usize)> {
    let mut options = fs::OpenOptions::new();
    options.read(true).custom_flags(libc::O_NONBLOCK);
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() > KUBECONFIG_MAX_BYTES {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let len = usize::try_from(metadata.len()).map_err(|_| std::io::ErrorKind::InvalidInput)?;
    Ok((file, len))
}

fn kubeconfig_context(path: &str) -> KubeconfigContext {
    let (file, len) = match open_kubeconfig(Path::new(path)) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return KubeconfigContext::Missing;
        }
        Err(_) => return KubeconfigContext::Unknown,
    };
    // Keep the read bounded if the file grows or its reported size is inaccurate.
    let mut content = Vec::with_capacity(len + 1);
    let read = file
        .take(KUBECONFIG_MAX_BYTES.saturating_add(1))
        .read_to_end(&mut content);
    let too_large = u64::try_from(content.len()).map_or(true, |len| len > KUBECONFIG_MAX_BYTES);
    if read.is_err() || too_large {
        return KubeconfigContext::Unknown;
    }
    // kubectl rejects a file that is not UTF-8.
    std::str::from_utf8(&content).map_or(KubeconfigContext::Unknown, parse_current_context)
}

/// A context name fit for the prompt: without control, bidirectional
/// formatting or private-use characters, at most `K8S_CONTEXT_MAX_LEN`
/// characters, and shortened unless `full` is set.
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
        .filter(|character| {
            !character.is_control()
                && !matches!(
                    character,
                    '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
                )
                && !has_private_use(character.encode_utf8(&mut [0; 4]))
        })
        .take(K8S_CONTEXT_MAX_LEN)
        .collect();
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_string())
}

/// For generic missing names, the parent directory often identifies the cluster.
fn kubeconfig_file_label(path: &str, missing: bool) -> String {
    let path = Path::new(path);
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return "k8s".to_string();
    };
    let display = if missing
        && matches!(name, "config" | "kubeconfig")
        && let Some(parent) = path.parent().and_then(Path::file_name)
    {
        format!("{}/{name}", parent.to_string_lossy())
    } else {
        name.to_owned()
    };
    let suffix = if missing { " missing" } else { "" };
    display_k8s_context(&display, true).map_or_else(
        || format!("k8s{suffix}"),
        |name| format!("k8s {name}{suffix}"),
    )
}

fn get_k8s_label_from_kubeconfig(kubeconfig: &str, full_context: bool) -> Option<String> {
    if kubeconfig.is_empty() {
        return None;
    }

    let mut paths = kubeconfig
        .split(':')
        .filter(|path| !path.is_empty())
        .take(KUBECONFIG_MAX_FILES)
        .peekable();
    let Some(&first) = paths.peek() else {
        return Some("k8s".to_string());
    };
    let mut first_missing = false;
    for (index, path) in paths.enumerate() {
        match kubeconfig_context(path) {
            KubeconfigContext::Found(context) => {
                if let Some(context) = display_k8s_context(&context, full_context) {
                    return Some(format!("k8s {context}"));
                }
                break;
            }
            KubeconfigContext::Missing => first_missing |= index == 0,
            KubeconfigContext::Absent => {}
            KubeconfigContext::Unknown => break,
        }
    }
    Some(kubeconfig_file_label(first, first_missing))
}

fn get_k8s_label(short: bool) -> Option<String> {
    let kubeconfig = get_env_var("KUBECONFIG");
    if short {
        return (!kubeconfig.is_empty()).then(|| "k8s".to_owned());
    }
    get_k8s_label_from_kubeconfig(&kubeconfig, get_env("SLICK_PROMPT_K8S_FULL_CONTEXT") == "1")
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
        return Path::new("ansible.cfg")
            .is_file()
            .then(|| "ansible".to_string());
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

    if let Some(name) = get_devpod_name() {
        markers.push(ContextMarker {
            color: get_env("SLICK_PROMPT_DEVPOD_COLOR").to_string(),
            text: format_named_marker(
                get_env("SLICK_PROMPT_DEVPOD_SYMBOL"),
                "devpod",
                &name,
                short,
            ),
        });
    }

    markers.extend(sshpod_marker(short));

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

    if let Some(label) = get_bao_label() {
        markers.push(ContextMarker {
            color: get_env("SLICK_PROMPT_BAO_COLOR").to_string(),
            text: format_symbol_marker(
                readable_symbol(get_env("SLICK_PROMPT_BAO_SYMBOL"), ""),
                "bao",
                &label,
                short,
            ),
        });
    }

    if let Some(k8s_label) = get_k8s_label(short) {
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
        K8S_CONTEXT_MAX_LEN, KUBECONFIG_MAX_BYTES, KubeconfigContext, display_k8s_context,
        format_context_marker, get_aws_label_from_env_vars, get_k8s_label_from_kubeconfig,
        get_pod_workspace_from_env_vars, get_toolbox_name_from_paths, parse_current_context,
        parse_pyenv_name, parse_toolbox_name, parse_virtual_env_name, strip_pipenv_hash_suffix,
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
    fn test_bao_target() {
        assert_eq!(
            super::bao_target("https://user:pw@[::1]:443/private?q=secret").as_deref(),
            Some("[::1]:443")
        );
        assert_eq!(
            super::bao_target("http://vault.dev.example").as_deref(),
            Some("vault.dev.example")
        );
        for invalid in [
            "secret",
            "file:///tmp/secret",
            "https://",
            "https://host:invalid",
        ] {
            assert_eq!(super::bao_target(invalid), None);
        }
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
        // A symbol that ends in a digit: the longer symbol is tried first.
        assert_eq!(
            readable_remote_marker("\u{f176}12", "\u{f176}1", "\u{f176}", true),
            "\u{21e1}2"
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
    fn test_get_pod_workspace_uses_id_or_fallback_when_active() {
        for fallback in ["devpod", ""] {
            assert_eq!(
                get_pod_workspace_from_env_vars("true", "hfile", fallback),
                Some("hfile".to_string())
            );
            assert_eq!(
                get_pod_workspace_from_env_vars("true", "", fallback),
                Some(fallback.to_string())
            );
            assert_eq!(get_pod_workspace_from_env_vars("", "hfile", fallback), None);
        }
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
        let found = |name: &str| KubeconfigContext::Found(name.to_string());
        for (kubeconfig, expected) in [
            (
                "apiVersion: v1\ncurrent-context: dev\nkind: Config\n",
                found("dev"),
            ),
            ("---\ncurrent-context: dev\n", found("dev")),
            (" \r\n  {\"current-context\":\"dev\"}", found("dev")),
            ("current-context: \"quoted name\"\n", found("quoted name")),
            ("current-context: 'single'  # note\n", found("single")),
            ("current-context: dev # the dev cluster\n", found("dev")),
            ("current-context: dev\t# tab comment\n", found("dev")),
            ("current-context:   spaced  \r\n", found("spaced")),
            ("current-context : dev\n", found("dev")),
            (
                "current-context: admin@fi-prod-01\n",
                found("admin@fi-prod-01"),
            ),
            (
                "current-context: arn:aws:eks:eu-central-1:123456789012:cluster/prod\n",
                found("arn:aws:eks:eu-central-1:123456789012:cluster/prod"),
            ),
            ("\u{feff}current-context: bom\n", found("bom")),
            // Names that only look like numbers, and balanced flow values.
            ("current-context: 10.0.0.1\n", found("10.0.0.1")),
            ("current-context: 1password\n", found("1password")),
            ("preferences: {}\ncurrent-context: dev\n", found("dev")),
            (
                "clusters:\n- name: bob's\ncurrent-context: dev\n",
                found("dev"),
            ),
            ("\"current-context\": quoted-key\n", found("quoted-key")),
            ("'current-context': dev\n", found("dev")),
            // Quotes and braces that end on their line, or sit in a comment.
            (
                "x:\n  y: \"a \\\" b\" # \"\n  z: 'it''s'\n  w: {a: [1, 2]} # {\ncurrent-context: dev\n",
                found("dev"),
            ),
            (
                "users:\n- name: bob's\n  args: [\"a\", 'b']\ncurrent-context: dev\n",
                found("dev"),
            ),
            (
                "clusters: # all\n- name: a\n  cluster: {}\n- name: b\ncurrent-context: dev\n",
                found("dev"),
            ),
            // A quoted null is a string.
            ("current-context: \"null\"\n", found("null")),
            // The last duplicate wins, as kubectl reads it.
            (
                "current-context: dev\ncurrent-context: prod\n",
                found("prod"),
            ),
            (
                "current-context: dev\ncurrent-context: null\n",
                KubeconfigContext::Absent,
            ),
            // JSON is parsed: only the top-level key counts.
            (
                "{\n  \"current-context\": \"json-ctx\",\n  \"kind\": \"Config\"\n}",
                found("json-ctx"),
            ),
            (
                "{\"kind\":\"Config\",\"current-context\":\"one-line\"}",
                found("one-line"),
            ),
            (
                "{\"preferences\":{\"current-context\":\"nested\"},\"current-context\":\"top\"}",
                found("top"),
            ),
            (
                "{\"preferences\":{\"current-context\":\"nested\"}}",
                KubeconfigContext::Absent,
            ),
            ("{\"current-context\": null}", KubeconfigContext::Absent),
            ("{\"current-context\": \"\"}", KubeconfigContext::Absent),
            // Unset, empty, or only present as a nested key or a longer one.
            ("kind: Config\n", KubeconfigContext::Absent),
            ("current-context: null\n", KubeconfigContext::Absent),
            ("current-context: ~\n", KubeconfigContext::Absent),
            ("current-context: # absent\n", KubeconfigContext::Absent),
            ("current-context: \"\"\n", KubeconfigContext::Absent),
            ("current-context:\n", KubeconfigContext::Absent),
            (
                "current-context:\nkind: Config\n",
                KubeconfigContext::Absent,
            ),
            (
                "contexts:\n- context:\n    current-context: nested\n",
                KubeconfigContext::Absent,
            ),
            ("current-context-backup: old\n", KubeconfigContext::Absent),
            (
                "data: |\n  \"current-context\": inside-a-block\n",
                KubeconfigContext::Absent,
            ),
            ("", KubeconfigContext::Absent),
        ] {
            assert_eq!(
                parse_current_context(kubeconfig),
                expected,
                "{kubeconfig:?}"
            );
        }
    }

    #[test]
    fn test_parse_current_context_refuses_forms_it_cannot_read() {
        // Each of these would give a wrong name, or hide the context from a
        // later file, if it were read as "dev" or as unset.
        for kubeconfig in [
            "current-context: dev\nclusters:\n- name: c\n---\ncurrent-context: prod\n",
            // Escapes, anchors, aliases, tags and block scalars.
            "current-context: \"a\\\"b\"\n",
            "current-context: 'dev''prod'\n",
            "current-context: 'dev' trailing\n",
            "current-context: \"unterminated\n",
            "current-context: &ctx dev\n",
            "current-context: *ctx\n",
            "current-context: !!str dev\n",
            "current-context: |-\n  dev\n",
            "current-context: >\n  dev\n",
            // A value on the next line, or continued there.
            "current-context:\n  dev\n",
            "current-context: dev\n  prod\n",
            // Not a string, or not a mapping entry.
            "current-context: 123\n",
            "current-context: true\n",
            "current-context: 0x1F\n",
            "current-context: 0o7\n",
            "current-context: 1_000\n",
            "current-context: 1e3\n",
            "current-context: .5\n",
            "current-context: 2026-12-06\n",
            "current-context: .inf\n",
            "current-context: Yes\n",
            "current-context: {name: dev}\n",
            "current-context: [dev]\n",
            "current-context: a: b\n",
            "current-context:dev\n",
            "current-context\n",
            // Several documents, a directive, a merge key, an indented top level.
            "current-context: dev\n---\ncurrent-context: prod\n",
            "kind: Config\n---\ncurrent-context: prod\n",
            "---\n---\ncurrent-context: prod\n",
            "current-context: dev\n...\n",
            "%YAML 1.2\n---\ncurrent-context: dev\n",
            "base: &base\n  current-context: dev\n<<: *base\n",
            "  apiVersion: v1\n  current-context: dev\n",
            "---\n  current-context: dev\n",
            // An explicit key, and values that span lines at the first column.
            "? current-context\n: dev\n",
            "x: {\ncurrent-context: dev\n}\n",
            "x: \"\ncurrent-context: dev\n\"\n",
            "x: [\ncurrent-context: dev\n]\n",
            // Not a mapping of plain keys.
            "- a\n- b\n",
            "just a string\n",
            "current-context: dev\n- a\n",
            "current-context: dev\nkind\n",
            "&a current-context: dev\n",
            "!!str current-context: dev\n",
            "[\"current-context\"]",
            // A quoted value or a flow collection, at any depth, that goes on
            // at the first column of a later line.
            "current-context: real\npreferences:\n  note: \"open\ncurrent-context: fake #\"\n",
            "current-context: real\nx:\n  - 'open\ncurrent-context: fake #'\n",
            "current-context: real\nx:\n  y: \"a \\\" b\ncurrent-context: fake #\"\n",
            "current-context: real\nx:\n  y: !!str \"open\ncurrent-context: fake #\"\n",
            "current-context: real\nx:\n  \"k\": {a: [1,\ncurrent-context: fake\n  ]}\n",
            "current-context: real\nx:\n\ty: \"open\ncurrent-context: fake #\"\n",
            // Tab indentation before JSON, a control character, a name in
            // whitespace that is not YAML's.
            " \r\n\t{\"current-context\":\"real\"}",
            "# bell \u{7}\ncurrent-context: dev\n",
            "current-context: \u{a0}prod\u{a0}\n",
            // JSON that is invalid, repeats the key, or gives another type.
            "{\"current-context\": \"dev\"",
            "{\"current-context\":\"dev\",\"current-context\":\"prod\"}",
            "{\"current-context\": 1}",
            "{current-context: dev}",
        ] {
            assert_eq!(
                parse_current_context(kubeconfig),
                KubeconfigContext::Unknown,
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
            ("dev\u{202e}drop\u{202c}", false, Some("devdrop")),
            ("dev\u{e000}\u{f10fe}", false, Some("dev")),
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
    fn test_kubeconfig_size_limit_before_reading() {
        let dir = tempdir().expect("temp dir");
        let path = dir.path().join("config");
        let mut content = b"current-context: prod\n#".to_vec();
        content.resize(usize::try_from(KUBECONFIG_MAX_BYTES).expect("fits"), b'x');
        fs::write(&path, &content).expect("write exact limit");
        let label = || get_k8s_label_from_kubeconfig(path.to_str().expect("UTF-8 path"), false);
        assert_eq!(label().as_deref(), Some("k8s prod"));

        content.push(b'x');
        fs::write(&path, content).expect("write one byte over");
        assert!(super::open_kubeconfig(&path).is_err());
        assert_eq!(label().as_deref(), Some("k8s config"));
    }

    #[test]
    fn test_get_k8s_label_does_not_guess_when_a_file_cannot_be_read() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
        let prod = path("prod");
        fs::write(&prod, "current-context: prod\n").expect("write kubeconfig");

        // Larger than the limit: its end is unseen, so neither a context from
        // its start nor one from a later file is shown.
        let large = path("large");
        let padding = "#".repeat(usize::try_from(KUBECONFIG_MAX_BYTES).expect("fits"));
        fs::write(&large, format!("current-context: dev\n{padding}\n")).expect("write large");
        assert_eq!(
            get_k8s_label_from_kubeconfig(&format!("{large}:{prod}"), false),
            Some("k8s large".to_string())
        );

        // A directory is not a kubeconfig; kubectl fails on it too.
        let directory = path("directory");
        fs::create_dir(&directory).expect("create dir");
        assert_eq!(
            get_k8s_label_from_kubeconfig(&format!("{directory}:{prod}"), false),
            Some("k8s directory".to_string())
        );

        // kubectl rejects a file that is not UTF-8, and so does slick.
        let binary = path("binary");
        fs::write(&binary, b"note: \xff\xfe\ncurrent-context: dev\n").expect("write binary");
        assert_eq!(
            get_k8s_label_from_kubeconfig(&format!("{binary}:{prod}"), false),
            Some("k8s binary".to_string())
        );

        // A form the scan does not read is not taken for "no context": the
        // context of a later file would be the wrong one.
        let indented = path("indented");
        fs::write(&indented, "  current-context: dev\n").expect("write indented");
        assert_eq!(
            get_k8s_label_from_kubeconfig(&format!("{indented}:{prod}"), false),
            Some("k8s indented".to_string())
        );

        // Entries are used as written: a trailing space names another file.
        assert_eq!(
            get_k8s_label_from_kubeconfig(&format!("{prod} :{prod}"), false),
            Some("k8s prod".to_string())
        );
    }

    #[test]
    fn test_get_k8s_label_does_not_block_on_a_fifo() {
        let dir = tempfile::tempdir().expect("temp dir");
        let fifo = dir.path().join("fifo");
        let made = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("run mkfifo");
        assert!(made.success());
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&fifo, &link).expect("symlink");

        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let labels = [&fifo, &link]
                .map(|path| get_k8s_label_from_kubeconfig(&path.to_string_lossy(), false));
            let _ = sender.send(labels);
        });
        let labels = receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("reading a FIFO named in KUBECONFIG must not block");
        assert_eq!(
            labels,
            [Some("k8s fifo".to_string()), Some("k8s link".to_string())]
        );
    }

    #[test]
    fn test_get_k8s_label_uses_first_kubeconfig_basename() {
        assert_eq!(
            get_k8s_label_from_kubeconfig("/nonexistent/dev:/nonexistent/prod", false),
            Some("k8s dev missing".to_string())
        );
    }

    #[test]
    fn test_get_k8s_label_falls_back_when_first_entry_is_empty() {
        assert_eq!(
            get_k8s_label_from_kubeconfig(":/nonexistent/prod", false),
            Some("k8s prod missing".to_string())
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
