//! Embedded, display-only syntax scopes. No file loading or language detection.
use crate::transcript::Cancellation;
use crate::{Foreground, Theme};
use std::{cell::RefCell, collections::VecDeque, mem::size_of, ops::Range, sync::OnceLock};
use syntect::parsing::{ParseState, ScopeStack, SyntaxSet};

const MAX_BYTES: usize = 32 * 1024;
const MAX_LINE_BYTES: usize = 2048;
const MAX_LINES: usize = 256;
const MAX_TOKENS: usize = 16_384;
const MAX_CACHE_BYTES: usize = 2 * 1024 * 1024;
const MAX_CACHE_ENTRIES: usize = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Class {
    #[default]
    Plain,
    Keyword,
    String,
    Number,
    Comment,
    Function,
    Type,
    Variable,
    Operator,
    Punctuation,
    Addition,
    Deletion,
}

impl Class {
    pub(super) fn sgr(self, theme: &Theme) -> &str {
        match (theme, self) {
            (Theme::Custom(palette), class) => &palette.syntax_sgr[class as usize],
            (Theme::Colors(colors), class) => colors.foreground_codes(match class {
                Self::Plain => Foreground::MdCodeBlock,
                Self::Keyword => Foreground::SyntaxKeyword,
                Self::String => Foreground::SyntaxString,
                Self::Number => Foreground::SyntaxNumber,
                Self::Comment => Foreground::SyntaxComment,
                Self::Function => Foreground::SyntaxFunction,
                Self::Type => Foreground::SyntaxType,
                Self::Variable => Foreground::SyntaxVariable,
                Self::Operator => Foreground::SyntaxOperator,
                Self::Punctuation => Foreground::SyntaxPunctuation,
                Self::Addition => Foreground::ToolDiffAdded,
                Self::Deletion => Foreground::ToolDiffRemoved,
            }),
            (Theme::Dark, Self::Plain | Self::Type) => "38;2;136;192;208",
            (Theme::Dark, Self::Keyword) => "38;2;180;142;173",
            (Theme::Dark, Self::String | Self::Addition) => "38;2;163;190;140",
            (Theme::Dark, Self::Number | Self::Operator) => "38;2;235;203;139",
            (Theme::Dark, Self::Comment | Self::Punctuation) => "38;2;129;143;162",
            (Theme::Dark, Self::Function) => "38;2;143;188;187",
            (Theme::Dark, Self::Variable) => "38;2;216;222;233",
            (Theme::Dark, Self::Deletion) => "38;2;191;97;106",
            (Theme::Light, Self::Plain | Self::Type) => "38;2;0;92;127",
            (Theme::Light, Self::Keyword) => "38;2;111;66;153",
            (Theme::Light, Self::String | Self::Addition) => "38;2;24;107;48",
            (Theme::Light, Self::Number | Self::Operator) => "38;2;133;77;14",
            (Theme::Light, Self::Comment | Self::Punctuation) => "38;2;87;96;106",
            (Theme::Light, Self::Function) => "38;2;0;80;164",
            (Theme::Light, Self::Variable) => "38;2;36;41;47",
            (Theme::Light, Self::Deletion) => "38;2;164;14;38",
            (Theme::Terminal, class) => match class {
                Self::Plain | Self::Type => "36",
                Self::Keyword => "35",
                Self::String | Self::Addition => "32",
                Self::Number | Self::Operator => "33",
                Self::Comment | Self::Punctuation => "90",
                Self::Function => "34",
                Self::Variable => "37",
                Self::Deletion => "31",
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Token {
    pub range: Range<usize>,
    pub class: Class,
}

struct Entry {
    language: String,
    code: String,
    tokens: Option<Vec<Token>>,
    bytes: usize,
}

#[derive(Default)]
struct Highlighter {
    entries: VecDeque<Entry>,
    bytes: usize,
    #[cfg(test)]
    parses: usize,
}

// Syntect lazily compiles patterns within the set. Share those patterns across
// the render worker and synchronous callers while keeping block caches local.
static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();

thread_local! {
    static HIGHLIGHTER: RefCell<Highlighter> = RefCell::new(Highlighter::default());
}

/// Unknown labels, unsupported or oversized blocks keep their original style.
/// Returning scopes, rather than terminal text, keeps escape authority here.
pub(super) fn highlight(code: &str, language: &str) -> Option<Vec<Token>> {
    if !eligible(code, language) {
        return None;
    }
    HIGHLIGHTER.with_borrow_mut(|highlighter| highlighter.highlight(code, language))
}

pub(super) fn highlight_cancellable(
    code: &str,
    language: &str,
    cancellation: Option<&Cancellation>,
) -> Option<Vec<Token>> {
    let Some(cancellation) = cancellation else {
        return highlight(code, language);
    };
    if cancellation.cancelled() || !eligible(code, language) {
        return None;
    }
    HIGHLIGHTER
        .with_borrow_mut(|highlighter| highlighter.compute(code, language, Some(cancellation)))
}

fn eligible(code: &str, language: &str) -> bool {
    !code.is_empty()
        && code.len() <= MAX_BYTES
        && !language.is_empty()
        && language.len() <= 64
        && language
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_+-#.".contains(&c))
        && code.lines().take(MAX_LINES + 1).count() <= MAX_LINES
        && code.lines().all(|line| line.len() <= MAX_LINE_BYTES)
}

impl Highlighter {
    fn highlight(&mut self, code: &str, language: &str) -> Option<Vec<Token>> {
        self.compute(code, language, None)
    }
    fn compute(
        &mut self,
        code: &str,
        language: &str,
        cancellation: Option<&Cancellation>,
    ) -> Option<Vec<Token>> {
        let language = language.to_ascii_lowercase();
        if let Some(index) = self
            .entries
            .iter()
            .position(|entry| entry.language == language && entry.code == code)
        {
            let entry = self.entries.remove(index)?;
            let tokens = entry.tokens.clone();
            self.entries.push_back(entry);
            return tokens;
        }
        #[cfg(test)]
        {
            self.parses += 1;
        }
        let syntaxes = SYNTAXES.get_or_init(two_face::syntax::extra_newlines);
        let tokens = parse(syntaxes, code, &language, cancellation);
        // A superseded parse must not become a negative language-cache entry.
        if cancellation.is_some_and(Cancellation::cancelled) {
            return None;
        }
        let bytes = size_of::<Entry>()
            + code.len()
            + language.len()
            + tokens
                .as_ref()
                .map_or(0, |tokens| tokens.capacity() * size_of::<Token>());
        while self.entries.len() >= MAX_CACHE_ENTRIES || self.bytes + bytes > MAX_CACHE_BYTES {
            let Some(entry) = self.entries.pop_front() else {
                break;
            };
            self.bytes -= entry.bytes;
        }
        if bytes <= MAX_CACHE_BYTES {
            self.entries.push_back(Entry {
                language,
                code: code.into(),
                tokens: tokens.clone(),
                bytes,
            });
            self.bytes += bytes;
        }
        tokens
    }
}

fn parse(
    syntaxes: &SyntaxSet,
    code: &str,
    language: &str,
    cancellation: Option<&Cancellation>,
) -> Option<Vec<Token>> {
    let language = match language {
        "python3" | "py3" => "python",
        "shell" | "shellscript" | "console" => "sh",
        "node" | "nodejs" => "js",
        "csharp" => "cs",
        "c++" => "cpp",
        "yml" => "yaml",
        "docker" => "dockerfile",
        other => other,
    };
    let syntax = syntaxes.find_syntax_by_token(language)?;
    if syntax.name == "Plain Text" {
        return None;
    }
    let mut parser = ParseState::new(syntax);
    let mut scopes = ScopeStack::new();
    let mut tokens = Vec::<Token>::new();
    let mut offset = 0;
    for line in code.split_inclusive('\n') {
        if cancellation.is_some_and(Cancellation::cancelled) {
            return None;
        }
        let operations = parser.parse_line(line, syntaxes).ok()?;
        let mut previous = 0;
        for (at, operation) in operations {
            line.get(previous..at)?;
            push(&mut tokens, offset + previous..offset + at, class(&scopes))?;
            scopes.apply(&operation).ok()?;
            if scopes.as_slice().len() > 256 {
                return None;
            }
            previous = at;
        }
        line.get(previous..)?;
        push(
            &mut tokens,
            offset + previous..offset + line.len(),
            class(&scopes),
        )?;
        offset += line.len();
    }
    Some(tokens)
}

fn push(tokens: &mut Vec<Token>, range: Range<usize>, class: Class) -> Option<()> {
    if range.is_empty() {
        return Some(());
    }
    if let Some(last) = tokens.last_mut()
        && last.class == class
        && last.range.end == range.start
    {
        last.range.end = range.end;
        return Some(());
    }
    if tokens.len() >= MAX_TOKENS {
        return None;
    }
    tokens.push(Token { range, class });
    Some(())
}

fn class(scopes: &ScopeStack) -> Class {
    for scope in scopes.as_slice().iter().rev() {
        let name = scope.build_string();
        // String/comment punctuation inherits its containing scope's class.
        if name.starts_with("punctuation.definition.string")
            || name.starts_with("punctuation.definition.comment")
        {
            continue;
        }
        let class = if name.starts_with("comment") {
            Class::Comment
        } else if name.starts_with("string") || name.starts_with("constant.character") {
            Class::String
        } else if name.starts_with("constant.numeric") || name.starts_with("constant.language") {
            Class::Number
        } else if name.starts_with("keyword.operator") {
            Class::Operator
        } else if name.starts_with("keyword") || name.starts_with("storage") {
            Class::Keyword
        } else if name.starts_with("entity.name.function") || name.starts_with("support.function") {
            Class::Function
        } else if name.starts_with("entity.name.type")
            || name.starts_with("entity.name.class")
            || name.starts_with("entity.name.struct")
            || name.starts_with("entity.name.enum")
            || name.starts_with("support.type")
            || name.starts_with("support.class")
        {
            Class::Type
        } else if name.starts_with("variable") || name.starts_with("entity.other.attribute-name") {
            Class::Variable
        } else if name.starts_with("markup.inserted") {
            Class::Addition
        } else if name.starts_with("markup.deleted") {
            Class::Deletion
        } else if name.starts_with("punctuation") {
            Class::Punctuation
        } else {
            continue;
        };
        return class;
    }
    Class::Plain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_embedded_grammars_parse_normal_sample_lines() {
        let syntaxes = two_face::syntax::extra_newlines();
        assert_eq!(syntaxes.syntaxes().len(), 213);
        for syntax in syntaxes.syntaxes() {
            let mut parser = ParseState::new(syntax);
            let mut scopes = ScopeStack::new();
            for line in ["// example\n", "name = \"photo\";\n", "return 42;\n"] {
                for (at, operation) in parser.parse_line(line, &syntaxes).unwrap() {
                    assert!(line.is_char_boundary(at), "{}", syntax.name);
                    scopes.apply(&operation).unwrap();
                }
            }
        }
    }

    fn annotated(code: &str, language: &str) -> Vec<(String, Class)> {
        highlight(code, language)
            .unwrap()
            .into_iter()
            .map(|token| (code[token.range].into(), token.class))
            .collect()
    }

    #[test]
    fn labelled_languages_retain_every_byte_and_multiline_state() {
        let cases = [
            (
                "rust",
                "fn main() { /* first\nsecond */ let s = \"界🦀\"; }",
            ),
            (
                "python3",
                "def greet():\n    s = '''first\nsecond'''\n    return 42 # hi",
            ),
            (
                "typescript",
                "interface Photo { name: string }\nconst p: Photo = {name: 'hi'};",
            ),
            ("tsx", "const x = <Photo name=\"hi\" />;"),
            ("javascript", "const x = `a ${1 + 2}`; // done"),
            ("json", "{\"name\":\"界\",\"count\":42,\"ok\":true}"),
            ("bash", "#!/bin/sh\necho \"$HOME\" # a comment"),
            ("toml", "[library]\nname = \"photos\"\ncount = 42"),
            ("yaml", "library:\n  name: \"photos\"\n  count: 42"),
            ("dockerfile", "FROM scratch\nCOPY ./photos /photos"),
            ("sql", "SELECT name FROM photos WHERE count > 42; -- hi"),
            ("cpp", "#include <string>\nint main() { return 42; }"),
            ("cs", "public class Photo { string Name = \"hi\"; }"),
            ("go", "package main\nfunc main() { println(42) }"),
            ("diff", "--- old\n+++ new\n@@ -1 +1 @@\n-old\n+new"),
        ];
        for (language, code) in cases {
            let tokens = annotated(code, language);
            assert_eq!(
                tokens
                    .iter()
                    .map(|(text, _)| text.as_str())
                    .collect::<String>(),
                code,
                "{language}"
            );
            assert!(
                tokens.iter().any(|(_, class)| *class != Class::Plain),
                "{language}"
            );
        }
        let tokens = annotated("/* first\nsecond */\nlet s = \"界🦀\";", "rust");
        assert!(
            tokens
                .iter()
                .any(|(text, class)| text.contains("second") && *class == Class::Comment)
        );
        assert!(
            tokens
                .iter()
                .any(|(text, class)| text.contains("界🦀") && *class == Class::String)
        );
    }

    #[test]
    fn unknown_plain_and_oversized_inputs_do_not_guess_languages() {
        for language in [
            "",
            "not-a-language",
            "text",
            "plaintext",
            "rust title",
            "../../rust",
        ] {
            assert!(highlight("let x = 42;", language).is_none(), "{language}");
        }
        assert!(highlight(&"x".repeat(MAX_LINE_BYTES + 1), "rust").is_none());
        assert!(highlight(&"x\n".repeat(MAX_LINES + 1), "rust").is_none());
        assert!(highlight(&"x\n".repeat(MAX_BYTES), "rust").is_none());
    }

    #[test]
    fn cache_reuses_complete_inputs_and_keeps_both_bounds() {
        let mut cache = Highlighter::default();
        let code = "fn main() { let x = 42; }";
        assert_eq!(cache.highlight(code, "rust"), cache.highlight(code, "RUST"));
        assert_eq!(cache.parses, 1);
        assert!(cache.highlight(code, "unknown").is_none());
        assert!(cache.highlight(code, "unknown").is_none());
        assert_eq!(cache.parses, 2);
        for index in 0..MAX_CACHE_ENTRIES + 8 {
            cache.highlight(&format!("let x = {index};"), "rust");
            assert!(cache.entries.len() <= MAX_CACHE_ENTRIES && cache.bytes <= MAX_CACHE_BYTES);
        }
        for index in 0..80 {
            cache.highlight(
                &format!(
                    "// {index}\n{}",
                    format!("// {}\n", "x".repeat(2_000)).repeat(15)
                ),
                "unknown",
            );
            assert!(cache.entries.len() <= MAX_CACHE_ENTRIES && cache.bytes <= MAX_CACHE_BYTES);
        }
    }
}
