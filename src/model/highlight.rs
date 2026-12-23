//! Code, coloured by a rough reading of it. A message doesn't say what language its
//! code is in, so one reading serves most of them: C-like ones, Rust, Python, shell,
//! SQL, JSON, YAML. Words that are keywords anywhere are keywords everywhere.

use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Keyword,
    String,
    Number,
    Comment,
    /// A name starting with a capital (a type, a class, an enum's case).
    Type,
}

const KEYWORDS: &[&str] = &[
    // Rust
    "as",
    "async",
    "await",
    "break",
    "const",
    "continue",
    "crate",
    "dyn",
    "else",
    "enum",
    "extern",
    "false",
    "fn",
    "for",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "pub",
    "ref",
    "return",
    "self",
    "Self",
    "static",
    "struct",
    "super",
    "trait",
    "true",
    "type",
    "unsafe",
    "use",
    "where",
    "while",
    "Some",
    "None",
    "Ok",
    "Err",
    // C, Java, C#, Go, JavaScript, TypeScript
    "abstract",
    "boolean",
    "case",
    "catch",
    "char",
    "class",
    "default",
    "delete",
    "do",
    "double",
    "export",
    "extends",
    "final",
    "finally",
    "float",
    "func",
    "function",
    "go",
    "goto",
    "implements",
    "import",
    "instanceof",
    "int",
    "interface",
    "long",
    "new",
    "null",
    "nil",
    "package",
    "private",
    "protected",
    "public",
    "string",
    "switch",
    "this",
    "throw",
    "throws",
    "try",
    "typeof",
    "undefined",
    "var",
    "void",
    "volatile",
    "yield",
    "bool",
    "byte",
    "chan",
    "defer",
    "range",
    "select",
    "readonly",
    "namespace",
    "override",
    "virtual",
    "sizeof",
    "typedef",
    "unsigned",
    "include",
    "define",
    // Python
    "and",
    "def",
    "del",
    "elif",
    "except",
    "from",
    "global",
    "is",
    "lambda",
    "nonlocal",
    "not",
    "or",
    "pass",
    "raise",
    "with",
    "True",
    "False",
    // Shell
    "then",
    "fi",
    "esac",
    "done",
    "echo",
    "local",
    "function",
];

/// SQL's keywords, matched in any case.
const SQL: &[&str] = &[
    "select",
    "from",
    "where",
    "insert",
    "into",
    "values",
    "update",
    "set",
    "delete",
    "create",
    "table",
    "alter",
    "drop",
    "join",
    "left",
    "right",
    "inner",
    "outer",
    "on",
    "group",
    "order",
    "by",
    "having",
    "limit",
    "offset",
    "and",
    "or",
    "not",
    "null",
    "as",
    "distinct",
    "union",
    "all",
    "case",
    "when",
    "then",
    "else",
    "end",
    "index",
    "primary",
    "key",
    "foreign",
    "references",
    "default",
    "exists",
    "in",
    "is",
    "like",
    "between",
    "asc",
    "desc",
    "with",
    "returning",
];

fn ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `code` in pieces, each with how it's coloured; the pieces cover all of it.
pub fn spans(code: &str) -> Vec<(Range<usize>, Kind)> {
    let chars: Vec<(usize, char)> = code.char_indices().collect();
    let at = |i: usize| chars.get(i).map(|&(_, c)| c);
    let byte = |i: usize| chars.get(i).map_or(code.len(), |&(b, _)| b);
    // SQL in capitals reads as SQL: its keywords then count in any case.
    let sql = code.split(|c: char| !ident(c)).filter(|w| ["SELECT", "INSERT", "UPDATE", "CREATE", "WHERE"].contains(w)).count() > 0;
    let mut out: Vec<(Range<usize>, Kind)> = Vec::new();
    let mut push = |from: usize, to: usize, kind: Kind| {
        if from >= to {
            return;
        }
        match out.last_mut() {
            Some((range, k)) if *k == kind && range.end == from => range.end = to,
            _ => out.push((from..to, kind)),
        }
    };
    let line_end = |i: usize| (i..chars.len()).find(|&j| at(j) == Some('\n')).unwrap_or(chars.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i].1;
        let prev = i.checked_sub(1).and_then(at);
        let next = at(i + 1);
        let after_space = prev.is_none_or(char::is_whitespace);
        // Comments: // and /* */, # (not #include or #[attr]), -- in SQL.
        let line_comment = (c == '/' && next == Some('/'))
            || (c == '#' && next.is_none_or(|n| n == ' ' || n == '!' || n == '\n'))
            || (c == '-' && next == Some('-') && after_space && at(i + 2).is_none_or(|n| n == ' ' || n == '\n'));
        if line_comment {
            let end = line_end(i);
            push(byte(i), byte(end), Kind::Comment);
            i = end;
            continue;
        }
        if c == '/' && next == Some('*') {
            let end = (i + 2..chars.len()).find(|&j| at(j) == Some('*') && at(j + 1) == Some('/')).map_or(chars.len(), |j| j + 2);
            push(byte(i), byte(end), Kind::Comment);
            i = end;
            continue;
        }
        // A lifetime ('a) isn't a string: no quote closes it right after its name.
        if c == '\'' && next.is_some_and(ident_start) {
            let name_end = (i + 1..chars.len()).find(|&j| !at(j).is_some_and(ident)).unwrap_or(chars.len());
            if at(name_end) != Some('\'') {
                push(byte(i), byte(name_end), Kind::Plain);
                i = name_end;
                continue;
            }
        }
        if c == '"' || c == '\'' || c == '`' {
            // Python's """ and ''' go over lines, as do JavaScript's `…`; others end with theirs.
            let triple = at(i + 1) == Some(c) && at(i + 2) == Some(c);
            let (open, multiline) = if triple { (3, true) } else { (1, c == '`') };
            let mut j = i + open;
            let end = loop {
                match at(j) {
                    None => break chars.len(),
                    Some('\\') => j += 2,
                    Some('\n') if !multiline => break j,
                    Some(q) if q == c && (!triple || (at(j + 1) == Some(c) && at(j + 2) == Some(c))) => break j + open,
                    Some(_) => j += 1,
                }
            };
            let end = end.min(chars.len());
            push(byte(i), byte(end), Kind::String);
            i = end;
            continue;
        }
        if c.is_ascii_digit() && !prev.is_some_and(ident) {
            let mut j = i + 1;
            while let Some(n) = at(j) {
                let decimal = n == '.' && at(j + 1).is_some_and(|d| d.is_ascii_digit());
                if !(ident(n) || decimal) {
                    break;
                }
                j += 1;
            }
            push(byte(i), byte(j), Kind::Number);
            i = j;
            continue;
        }
        if ident_start(c) && !prev.is_some_and(ident) {
            let end = (i..chars.len()).find(|&j| !at(j).is_some_and(ident)).unwrap_or(chars.len());
            let word = &code[byte(i)..byte(end)];
            // A member (x.new, Vec::new) is no keyword, whatever its name.
            let member = prev == Some('.') || (prev == Some(':') && i >= 2 && at(i - 2) == Some(':'));
            let kind = if member {
                Kind::Plain
            } else if KEYWORDS.contains(&word) || (sql && SQL.contains(&word.to_ascii_lowercase().as_str())) {
                Kind::Keyword
            } else if word.starts_with(|c: char| c.is_ascii_uppercase()) && word.chars().any(|c| c.is_ascii_lowercase()) {
                Kind::Type
            } else {
                Kind::Plain
            };
            push(byte(i), byte(end), kind);
            i = end;
            continue;
        }
        push(byte(i), byte(i + 1), Kind::Plain);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(code: &str) -> Vec<(&str, Kind)> {
        spans(code).into_iter().filter(|(_, k)| *k != Kind::Plain).map(|(r, k)| (&code[r], k)).collect()
    }

    #[test]
    fn rust_reads_as_rust() {
        let code = "fn main() {\n    let s: &'a str = \"hi \\\"x\\\"\"; // done\n    Vec::new(42);\n}";
        assert_eq!(
            kinds(code),
            vec![
                ("fn", Kind::Keyword),
                ("let", Kind::Keyword),
                ("\"hi \\\"x\\\"\"", Kind::String),
                ("// done", Kind::Comment),
                ("Vec", Kind::Type),
                ("42", Kind::Number),
            ]
        );
    }

    #[test]
    fn python_shell_and_sql() {
        assert_eq!(
            kinds("def f(x):  # twice\n    return x * 2"),
            vec![("def", Kind::Keyword), ("# twice", Kind::Comment), ("return", Kind::Keyword), ("2", Kind::Number)]
        );
        assert_eq!(
            kinds("SELECT id FROM users -- all\nwhere x = 'a'"),
            vec![
                ("SELECT", Kind::Keyword),
                ("FROM", Kind::Keyword),
                ("-- all", Kind::Comment),
                ("where", Kind::Keyword),
                ("'a'", Kind::String)
            ]
        );
        // #include and #[derive] aren't comments; a char is a string, a lifetime isn't.
        assert_eq!(kinds("#include <x.h>"), vec![("include", Kind::Keyword)]);
        assert_eq!(kinds("#[derive(Debug)]"), vec![("Debug", Kind::Type)]);
        assert_eq!(kinds("'x' 'a"), vec![("'x'", Kind::String)]);
    }

    #[test]
    fn pieces_cover_the_code() {
        let code = "a /* b */ \"c\n d";
        let pieces = spans(code);
        assert_eq!(pieces.first().map(|(r, _)| r.start), Some(0));
        assert!(pieces.windows(2).all(|w| w[0].0.end == w[1].0.start));
        assert_eq!(pieces.last().map(|(r, _)| r.end), Some(code.len()));
    }
}
