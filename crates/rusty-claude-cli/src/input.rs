use std::borrow::Cow;
use std::cell::RefCell;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

use rustyline::completion::{Completer, Pair};
use rustyline::error::ReadlineError;
use rustyline::highlight::{CmdKind, Highlighter};
use rustyline::hint::Hinter;
use rustyline::history::DefaultHistory;
use rustyline::validate::Validator;
use rustyline::{
    Cmd, CompletionType, Config, Context, EditMode, Editor, Helper, KeyCode, KeyEvent, Modifiers,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadOutcome {
    Submit(String),
    Cancel,
    Exit,
}

struct SlashCommandHelper {
    completions: Vec<String>,
    current_line: RefCell<String>,
}

impl SlashCommandHelper {
    fn new(completions: Vec<String>) -> Self {
        Self {
            completions,
            current_line: RefCell::new(String::new()),
        }
    }

    fn reset_current_line(&self) {
        self.current_line.borrow_mut().clear();
    }

    fn current_line(&self) -> String {
        self.current_line.borrow().clone()
    }

    fn set_current_line(&self, line: &str) {
        let mut current = self.current_line.borrow_mut();
        current.clear();
        current.push_str(line);
    }
}

impl Completer for SlashCommandHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        let Some(context) = completion_context(line, pos) else {
            return Ok((0, Vec::new()));
        };

        let matches = completion_candidates(self, &context)
            .into_iter()
            .map(|candidate| Pair {
                display: candidate.display,
                replacement: candidate.replacement,
            })
            .collect();

        Ok((context.start(), matches))
    }
}

impl Hinter for SlashCommandHelper {
    type Hint = String;

    fn hint(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> Option<String> {
        let context = completion_context(line, pos)?;
        let mut matches = completion_candidates(self, &context).into_iter();
        let first = matches.next()?;
        let typed = context.typed_prefix();
        if matches.next().is_some()
            || first.replacement == typed
            || !first.replacement.starts_with(typed)
        {
            return None;
        }

        Some(first.replacement[typed.len()..].to_string())
    }
}

impl Highlighter for SlashCommandHelper {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        self.set_current_line(line);
        Cow::Borrowed(line)
    }

    fn highlight_char(&self, line: &str, _pos: usize, _kind: CmdKind) -> bool {
        self.set_current_line(line);
        false
    }
}

impl Validator for SlashCommandHelper {}
impl Helper for SlashCommandHelper {}

pub struct LineEditor {
    prompt: String,
    editor: Editor<SlashCommandHelper, DefaultHistory>,
}

impl LineEditor {
    #[must_use]
    pub fn new(prompt: impl Into<String>, completions: Vec<String>) -> Self {
        let config = Config::builder()
            .completion_type(CompletionType::List)
            .edit_mode(EditMode::Emacs)
            .build();
        let mut editor = Editor::<SlashCommandHelper, DefaultHistory>::with_config(config)
            .expect("rustyline editor should initialize");
        editor.set_helper(Some(SlashCommandHelper::new(completions)));
        editor.bind_sequence(KeyEvent(KeyCode::Tab, Modifiers::NONE), Cmd::Complete);
        editor.bind_sequence(KeyEvent(KeyCode::Char('J'), Modifiers::CTRL), Cmd::Newline);
        editor.bind_sequence(KeyEvent(KeyCode::Enter, Modifiers::SHIFT), Cmd::Newline);

        Self {
            prompt: prompt.into(),
            editor,
        }
    }

    pub fn push_history(&mut self, entry: impl Into<String>) {
        let entry = entry.into();
        if entry.trim().is_empty() {
            return;
        }

        let _ = self.editor.add_history_entry(entry);
    }

    pub fn read_line(&mut self) -> io::Result<ReadOutcome> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return self.read_line_fallback();
        }

        if let Some(helper) = self.editor.helper_mut() {
            helper.reset_current_line();
        }

        match self.editor.readline(&self.prompt) {
            Ok(line) => Ok(ReadOutcome::Submit(line)),
            Err(ReadlineError::Interrupted) => {
                let has_input = !self.current_line().is_empty();
                self.finish_interrupted_read()?;
                if has_input {
                    Ok(ReadOutcome::Cancel)
                } else {
                    Ok(ReadOutcome::Exit)
                }
            }
            Err(ReadlineError::Eof) => {
                self.finish_interrupted_read()?;
                Ok(ReadOutcome::Exit)
            }
            Err(error) => Err(io::Error::other(error)),
        }
    }

    fn current_line(&self) -> String {
        self.editor
            .helper()
            .map_or_else(String::new, SlashCommandHelper::current_line)
    }

    fn finish_interrupted_read(&mut self) -> io::Result<()> {
        if let Some(helper) = self.editor.helper_mut() {
            helper.reset_current_line();
        }
        let mut stdout = io::stdout();
        writeln!(stdout)
    }

    fn read_line_fallback(&self) -> io::Result<ReadOutcome> {
        let mut stdout = io::stdout();
        write!(stdout, "{}", self.prompt)?;
        stdout.flush()?;

        let mut buffer = String::new();
        let bytes_read = io::stdin().read_line(&mut buffer)?;
        if bytes_read == 0 {
            return Ok(ReadOutcome::Exit);
        }

        while matches!(buffer.chars().last(), Some('\n' | '\r')) {
            buffer.pop();
        }
        Ok(ReadOutcome::Submit(buffer))
    }
}

struct SlashCompletionContext<'a> {
    start: usize,
    prefix: &'a str,
    scope: SlashCompletionScope,
}

struct MentionCompletionContext<'a> {
    start: usize,
    typed: &'a str,
    path_prefix: &'a str,
    quote: Option<char>,
}

enum CompletionContext<'a> {
    Slash(SlashCompletionContext<'a>),
    Mention(MentionCompletionContext<'a>),
}

impl CompletionContext<'_> {
    fn start(&self) -> usize {
        match self {
            Self::Slash(context) => context.start,
            Self::Mention(context) => context.start,
        }
    }

    fn typed_prefix(&self) -> &str {
        match self {
            Self::Slash(context) => context.prefix,
            Self::Mention(context) => context.typed,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlashCompletionScope {
    Root,
    Static(&'static [&'static str]),
    CwdPath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PathCompletionScope {
    DirectoriesOnly,
    FilesAndDirectories,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CompletionCandidate {
    display: String,
    replacement: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PathCompletionCandidate {
    value: String,
    is_dir: bool,
}

const MODEL_ARGUMENT_CANDIDATES: &[&str] = &["glm-4.7", "glm-5", "glm-4.5-air"];
const CONFIG_ARGUMENT_CANDIDATES: &[&str] = &["env", "hooks", "model", "plugins"];
const SESSION_ARGUMENT_CANDIDATES: &[&str] = &["list", "switch"];
const PLUGINS_ARGUMENT_CANDIDATES: &[&str] = &[
    "list",
    "install",
    "enable",
    "disable",
    "uninstall",
    "update",
];
const PERMISSIONS_ARGUMENT_CANDIDATES: &[&str] = &[
    "read-only",
    "workspace-write",
    "danger-full-access",
];
const CLEAR_ARGUMENT_CANDIDATES: &[&str] = &["--confirm"];

fn completion_context(line: &str, pos: usize) -> Option<CompletionContext<'_>> {
    mention_completion_context(line, pos)
        .map(CompletionContext::Mention)
        .or_else(|| slash_completion_context(line, pos).map(CompletionContext::Slash))
}

fn slash_completion_context(line: &str, pos: usize) -> Option<SlashCompletionContext<'_>> {
    if pos != line.len() {
        return None;
    }

    let prefix = &line[..pos];
    if !prefix.starts_with('/') {
        return None;
    }

    if !prefix.contains(char::is_whitespace) {
        return Some(SlashCompletionContext {
            start: 0,
            prefix,
            scope: SlashCompletionScope::Root,
        });
    }

    let command_end = prefix.find(char::is_whitespace)?;
    let command = &prefix[..command_end];
    let rest = &prefix[command_end..];
    let argument_start = rest
        .char_indices()
        .find_map(|(offset, ch)| (!ch.is_whitespace()).then_some(command_end + offset))
        .unwrap_or(pos);

    if matches!(command, "/cwd" | "/cd") {
        return Some(SlashCompletionContext {
            start: argument_start,
            prefix: &prefix[argument_start..],
            scope: SlashCompletionScope::CwdPath,
        });
    }

    let mut parts = prefix.split_whitespace();
    let command = parts.next()?;
    let has_trailing_space = prefix.ends_with(char::is_whitespace);
    let argument_prefix = if has_trailing_space {
        ""
    } else {
        parts.next_back().unwrap_or("")
    };
    let start = pos.saturating_sub(argument_prefix.len());
    let scope = match command {
        "/model" => SlashCompletionScope::Static(MODEL_ARGUMENT_CANDIDATES),
        "/config" => SlashCompletionScope::Static(CONFIG_ARGUMENT_CANDIDATES),
        "/session" => SlashCompletionScope::Static(SESSION_ARGUMENT_CANDIDATES),
        "/plugins" | "/plugin" | "/marketplace" => {
            SlashCompletionScope::Static(PLUGINS_ARGUMENT_CANDIDATES)
        }
        "/permissions" => SlashCompletionScope::Static(PERMISSIONS_ARGUMENT_CANDIDATES),
        "/clear" => SlashCompletionScope::Static(CLEAR_ARGUMENT_CANDIDATES),
        _ => return None,
    };

    Some(SlashCompletionContext {
        start,
        prefix: argument_prefix,
        scope,
    })
}

fn completion_candidates(
    helper: &SlashCommandHelper,
    context: &CompletionContext<'_>,
) -> Vec<CompletionCandidate> {
    match context {
        CompletionContext::Slash(context) => slash_completion_candidates(helper, context),
        CompletionContext::Mention(context) => mention_completion_candidates(context),
    }
}

fn slash_completion_candidates(
    helper: &SlashCommandHelper,
    context: &SlashCompletionContext<'_>,
) -> Vec<CompletionCandidate> {
    match context.scope {
        SlashCompletionScope::Root => helper
            .completions
            .iter()
            .filter(|candidate| candidate.starts_with(context.prefix))
            .map(|candidate| CompletionCandidate {
                display: candidate.clone(),
                replacement: candidate.clone(),
            })
            .collect(),
        SlashCompletionScope::Static(candidates) => candidates
            .iter()
            .filter(|candidate| candidate.starts_with(context.prefix))
            .map(|candidate| CompletionCandidate {
                display: (*candidate).to_string(),
                replacement: (*candidate).to_string(),
            })
            .collect(),
        SlashCompletionScope::CwdPath => cwd_path_candidates(context.prefix)
            .into_iter()
            .map(|candidate| CompletionCandidate {
                display: candidate.clone(),
                replacement: candidate,
            })
            .collect(),
    }
}

fn cwd_path_candidates(prefix: &str) -> Vec<String> {
    path_completion_candidates(prefix, PathCompletionScope::DirectoriesOnly)
        .into_iter()
        .map(|candidate| candidate.value)
        .collect()
}

fn mention_completion_context(line: &str, pos: usize) -> Option<MentionCompletionContext<'_>> {
    if pos != line.len() {
        return None;
    }

    let prefix = &line[..pos];
    let chars = prefix.char_indices().collect::<Vec<_>>();
    let mut index = 0;

    while index < chars.len() {
        let (start_byte, current) = chars[index];
        if current != '@' {
            index += 1;
            continue;
        }
        if index > 0 && !chars[index - 1].1.is_whitespace() {
            index += 1;
            continue;
        }

        let Some((_, next_char)) = chars.get(index + 1) else {
            return Some(MentionCompletionContext {
                start: start_byte + current.len_utf8(),
                typed: "",
                path_prefix: "",
                quote: None,
            });
        };

        if next_char.is_whitespace() {
            index += 1;
            continue;
        }

        if matches!(*next_char, '"' | '\'') {
            let quote = *next_char;
            let content_start = chars
                .get(index + 2)
                .map(|(offset, _)| *offset)
                .unwrap_or(prefix.len());
            let mut end_index = index + 2;
            while end_index < chars.len() && chars[end_index].1 != quote {
                end_index += 1;
            }

            if end_index < chars.len() {
                index = end_index + 1;
                continue;
            }

            return Some(MentionCompletionContext {
                start: start_byte + current.len_utf8(),
                typed: &prefix[start_byte + current.len_utf8()..],
                path_prefix: &prefix[content_start..],
                quote: Some(quote),
            });
        }

        let content_start = chars[index + 1].0;
        let mut end_index = index + 1;
        while end_index < chars.len() && !chars[end_index].1.is_whitespace() {
            end_index += 1;
        }

        if end_index < chars.len() {
            index = end_index;
            continue;
        }

        return Some(MentionCompletionContext {
            start: start_byte + current.len_utf8(),
            typed: &prefix[start_byte + current.len_utf8()..],
            path_prefix: &prefix[content_start..],
            quote: None,
        });
    }

    None
}

fn mention_completion_candidates(context: &MentionCompletionContext<'_>) -> Vec<CompletionCandidate> {
    path_completion_candidates(context.path_prefix, PathCompletionScope::FilesAndDirectories)
        .into_iter()
        .map(|candidate| {
            let replacement = format_mention_replacement(&candidate, context.quote);
            CompletionCandidate {
                display: format!("@{replacement}"),
                replacement,
            }
        })
        .collect()
}

fn path_completion_candidates(
    prefix: &str,
    scope: PathCompletionScope,
) -> Vec<PathCompletionCandidate> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let has_trailing_separator = prefix.ends_with(['\\', '/']);
    let raw_path = PathBuf::from(prefix);
    let raw_path_ref = Path::new(prefix);
    let is_absolute = raw_path_ref.is_absolute();

    let (search_dir, replacement_base, name_prefix) = if prefix.trim().is_empty() {
        (cwd.clone(), PathBuf::new(), String::new())
    } else if has_trailing_separator {
        (
            resolve_completion_path(&raw_path, &cwd),
            raw_path,
            String::new(),
        )
    } else {
        let parent = raw_path_ref
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let search_dir = if parent.as_os_str().is_empty() {
            cwd.clone()
        } else {
            resolve_completion_path(&parent, &cwd)
        };
        let name_prefix = raw_path_ref
            .file_name()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_default();
        (search_dir, parent, name_prefix)
    };

    let mut matches = fs::read_dir(&search_dir)
        .ok()
        .into_iter()
        .flat_map(|entries| entries.flatten())
        .filter_map(|entry| {
            let entry_type = entry.file_type().ok()?;
            let is_dir = entry_type.is_dir();
            if matches!(scope, PathCompletionScope::DirectoriesOnly) && !is_dir {
                return None;
            }

            let name = entry.file_name().to_string_lossy().into_owned();
            if !name
                .to_lowercase()
                .starts_with(&name_prefix.to_lowercase())
            {
                return None;
            }

            let mut value = if is_absolute {
                entry.path()
            } else if replacement_base.as_os_str().is_empty() {
                PathBuf::from(&name)
            } else {
                replacement_base.join(&name)
            }
            .display()
            .to_string();
            if is_dir {
                value.push(std::path::MAIN_SEPARATOR);
            }

            Some(PathCompletionCandidate { value, is_dir })
        })
        .collect::<Vec<_>>();

    matches.sort_by(|left, right| left.value.cmp(&right.value));
    matches
}

fn format_mention_replacement(candidate: &PathCompletionCandidate, quote: Option<char>) -> String {
    match quote {
        Some(quote) => format!("{quote}{}{quote}", candidate.value),
        None if candidate.value.contains(char::is_whitespace) => format!("\"{}\"", candidate.value),
        None => candidate.value.clone(),
    }
}

fn resolve_completion_path(path: &Path, cwd: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        mention_completion_context, slash_completion_context, LineEditor, SlashCommandHelper,
        SlashCompletionScope,
    };
    use rustyline::completion::Completer;
    use rustyline::highlight::Highlighter;
    use rustyline::hint::Hinter;
    use rustyline::history::{DefaultHistory, History};
    use rustyline::Context;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TestDir {
        path: PathBuf,
    }

    impl TestDir {
        fn new() -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("time should move forward")
                .as_nanos();
            let path = std::env::temp_dir().join(format!("claw-input-{unique}"));
            fs::create_dir_all(&path).expect("temp dir should be created");
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn extracts_root_slash_command_context() {
        let context = slash_completion_context("/he", 3).expect("context");
        assert_eq!(context.start, 0);
        assert_eq!(context.prefix, "/he");
        assert!(matches!(context.scope, SlashCompletionScope::Root));
    }

    #[test]
    fn extracts_argument_completion_context() {
        let context = slash_completion_context("/model gl", 9).expect("context");
        assert_eq!(context.prefix, "gl");
        assert_eq!(context.start, 7);
        assert!(matches!(
            context.scope,
            SlashCompletionScope::Static(candidates) if candidates.contains(&"glm-4.7")
        ));
    }

    #[test]
    fn extracts_argument_completion_after_trailing_space() {
        let context = slash_completion_context("/config ", 8).expect("context");
        assert_eq!(context.prefix, "");
        assert_eq!(context.start, 8);
        assert!(matches!(
            context.scope,
            SlashCompletionScope::Static(candidates) if candidates.contains(&"env")
        ));
    }

    #[test]
    fn keeps_full_path_prefix_for_cwd_completion() {
        let line = "/cwd E:\\projects\\clinic";
        let context = slash_completion_context(line, line.len()).expect("context");
        assert_eq!(context.prefix, "E:\\projects\\clinic");
        assert_eq!(context.start, 5);
        assert!(matches!(context.scope, SlashCompletionScope::CwdPath));
    }

    #[test]
    fn extracts_unquoted_mention_context() {
        let line = "analyze @src/ind";
        let context = mention_completion_context(line, line.len()).expect("context");

        assert_eq!(context.start, 9);
        assert_eq!(context.typed, "src/ind");
        assert_eq!(context.path_prefix, "src/ind");
        assert_eq!(context.quote, None);
    }

    #[test]
    fn extracts_quoted_mention_context() {
        let line = "analyze @\"E:\\project files\\ind";
        let context = mention_completion_context(line, line.len()).expect("context");

        assert_eq!(context.start, 9);
        assert_eq!(context.typed, "\"E:\\project files\\ind");
        assert_eq!(context.path_prefix, "E:\\project files\\ind");
        assert_eq!(context.quote, Some('"'));
    }

    #[test]
    fn ignores_non_slash_inputs() {
        assert!(slash_completion_context("hello", 5).is_none());
        assert!(slash_completion_context("/help", 2).is_none());
    }

    #[test]
    fn completes_matching_slash_commands() {
        let helper = SlashCommandHelper::new(vec![
            "/help".to_string(),
            "/hello".to_string(),
            "/status".to_string(),
        ]);
        let history = DefaultHistory::new();
        let ctx = Context::new(&history);
        let (start, matches) = helper
            .complete("/he", 3, &ctx)
            .expect("completion should work");

        assert_eq!(start, 0);
        assert_eq!(
            matches
                .into_iter()
                .map(|candidate| candidate.replacement)
                .collect::<Vec<_>>(),
            vec!["/help".to_string(), "/hello".to_string()]
        );
    }

    #[test]
    fn completes_model_arguments() {
        let helper = SlashCommandHelper::new(vec!["/model".to_string()]);
        let history = DefaultHistory::new();
        let ctx = Context::new(&history);
        let (start, matches) = helper
            .complete("/model gl", 9, &ctx)
            .expect("completion should work");

        assert_eq!(start, 7);
        assert_eq!(
            matches
                .into_iter()
                .map(|candidate| candidate.replacement)
                .collect::<Vec<_>>(),
            vec![
                "glm-4.7".to_string(),
                "glm-5".to_string(),
                "glm-4.5-air".to_string()
            ]
        );
    }

    #[test]
    fn completes_config_arguments_after_space() {
        let helper = SlashCommandHelper::new(vec!["/config".to_string()]);
        let history = DefaultHistory::new();
        let ctx = Context::new(&history);
        let (start, matches) = helper
            .complete("/config ", 8, &ctx)
            .expect("completion should work");

        assert_eq!(start, 8);
        assert_eq!(
            matches
                .into_iter()
                .map(|candidate| candidate.replacement)
                .collect::<Vec<_>>(),
            vec![
                "env".to_string(),
                "hooks".to_string(),
                "model".to_string(),
                "plugins".to_string()
            ]
        );
    }

    #[test]
    fn ignores_non_slash_command_completion_requests() {
        let helper = SlashCommandHelper::new(vec!["/help".to_string()]);
        let history = DefaultHistory::new();
        let ctx = Context::new(&history);
        let (_, matches) = helper
            .complete("hello", 5, &ctx)
            .expect("completion should work");

        assert!(matches.is_empty());
    }

    #[test]
    fn completes_unquoted_mentioned_file_paths() {
        let test_dir = TestDir::new();
        fs::write(test_dir.path().join("index.html"), "<html />").expect("file should be written");
        let input = format!("@{}", test_dir.path().join("ind").display());
        let helper = SlashCommandHelper::new(Vec::new());
        let history = DefaultHistory::new();
        let ctx = Context::new(&history);

        let (start, matches) = helper
            .complete(&input, input.len(), &ctx)
            .expect("completion should work");

        assert_eq!(start, 1);
        assert_eq!(
            matches
                .into_iter()
                .map(|candidate| candidate.replacement)
                .collect::<Vec<_>>(),
            vec![test_dir.path().join("index.html").display().to_string()]
        );
    }

    #[test]
    fn completes_quoted_mentioned_file_paths_with_spaces() {
        let test_dir = TestDir::new();
        fs::write(test_dir.path().join("my report.txt"), "content").expect("file should be written");
        let input = format!("@\"{}", test_dir.path().join("my").display());
        let helper = SlashCommandHelper::new(Vec::new());
        let history = DefaultHistory::new();
        let ctx = Context::new(&history);

        let (start, matches) = helper
            .complete(&input, input.len(), &ctx)
            .expect("completion should work");

        assert_eq!(start, 1);
        assert_eq!(
            matches
                .into_iter()
                .map(|candidate| candidate.replacement)
                .collect::<Vec<_>>(),
            vec![format!(
                "\"{}\"",
                test_dir.path().join("my report.txt").display()
            )]
        );
    }

    #[test]
    fn tracks_current_buffer_through_highlighter() {
        let helper = SlashCommandHelper::new(Vec::new());
        let _ = helper.highlight("draft", 5);

        assert_eq!(helper.current_line(), "draft");
    }

    #[test]
    fn push_history_ignores_blank_entries() {
        let mut editor = LineEditor::new("> ", vec!["/help".to_string()]);
        editor.push_history("   ");
        editor.push_history("/help");

        assert_eq!(editor.editor.history().len(), 1);
    }

    #[test]
    fn shows_hint_for_unique_slash_completion() {
        let helper = SlashCommandHelper::new(vec!["/status".to_string()]);
        let history = DefaultHistory::new();
        let ctx = Context::new(&history);

        assert_eq!(helper.hint("/st", 3, &ctx), Some("atus".to_string()));
    }
}
