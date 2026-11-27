//! Hunks that only add or remove imports (`use`, `using`, `import`…).

use crate::diff::{Hunk, LineKind};

/// How a language writes imports.
#[derive(Clone, Copy)]
enum Syntax {
    Rust,
    CSharp,
    JavaScript,
    Python,
    Go,
    /// Java, Kotlin, Scala, Swift: `import a.b.C` on one line.
    Plain,
}

fn syntax(ext: &str) -> Option<Syntax> {
    Some(match ext {
        "rs" => Syntax::Rust,
        "cs" => Syntax::CSharp,
        "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts" | "svelte" | "vue" => Syntax::JavaScript,
        "py" | "pyi" => Syntax::Python,
        "go" => Syntax::Go,
        "java" | "kt" | "kts" | "scala" | "swift" => Syntax::Plain,
        _ => return None,
    })
}

/// Where a line stands: a whole import, the start of one that goes on, or anything else.
#[derive(PartialEq)]
enum Line {
    Import,
    Opens,
    Other,
}

fn classify(syntax: Syntax, t: &str) -> Line {
    let one_or_more = |done: bool| if done { Line::Import } else { Line::Opens };
    match syntax {
        Syntax::Rust => {
            let rest = t.strip_prefix("pub ").or_else(|| t.strip_prefix("pub(crate) ")).unwrap_or(t);
            if rest.starts_with("use ") || rest.starts_with("extern crate ") { one_or_more(t.ends_with(';')) } else { Line::Other }
        }
        Syntax::CSharp => {
            let rest = t.strip_prefix("global ").unwrap_or(t);
            if rest.starts_with("using ") && !rest.contains('(') && rest.ends_with(';') { Line::Import } else { Line::Other }
        }
        Syntax::JavaScript => {
            let from = t.contains(" from ") || t.starts_with("import '") || t.starts_with("import \"");
            if t.starts_with("import ") || (t.starts_with("export ") && t.contains(" from ")) { one_or_more(from || t.ends_with(';')) } else { Line::Other }
        }
        Syntax::Python => {
            if t.starts_with("import ") || (t.starts_with("from ") && t.contains(" import ")) { one_or_more(!t.ends_with('(')) } else { Line::Other }
        }
        Syntax::Go => {
            if t == "import (" { Line::Opens } else if t.starts_with("import ") { Line::Import } else { Line::Other }
        }
        Syntax::Plain => if t.starts_with("import ") { Line::Import } else { Line::Other },
    }
}

/// Whether `t` ends an import that went on over several lines.
fn closes(syntax: Syntax, t: &str) -> bool {
    match syntax {
        Syntax::Rust => t.ends_with(';'),
        Syntax::JavaScript => t.contains("from ") || t.ends_with(';'),
        Syntax::Python | Syntax::Go => t.starts_with(')'),
        Syntax::CSharp | Syntax::Plain => true,
    }
}

/// True when every changed line of the hunk is part of an import (or blank), and there is one.
pub fn is_imports_only(h: &Hunk) -> bool {
    let Some(syntax) = h.path.extension().and_then(syntax) else { return false };
    let mut inside = false;
    let mut any = false;
    for l in &h.lines {
        let t = l.text.trim();
        let import = if inside {
            inside = !closes(syntax, t);
            true
        } else {
            match classify(syntax, t) {
                Line::Import => true,
                Line::Opens => {
                    inside = true;
                    true
                }
                Line::Other => false,
            }
        };
        if l.kind != LineKind::Context && !t.is_empty() {
            if !import {
                return false;
            }
            any = true;
        }
    }
    any
}

#[cfg(test)]
mod tests {
    use super::super::test_hunk;
    use super::*;

    #[test]
    fn rust_use_lines_including_multi_line_ones() {
        let h = test_hunk("src/a.rs", &[" use std::fmt;", "+use crate::x::{", "+    A,", "+    B,", "+};", "-pub use old::Thing;"]);
        assert!(is_imports_only(&h));
    }

    #[test]
    fn code_next_to_imports_is_not_imports_only() {
        let h = test_hunk("src/a.rs", &["+use std::fmt;", "+", "+fn f() {}"]);
        assert!(!is_imports_only(&h));
    }

    #[test]
    fn csharp_using_but_not_a_using_statement() {
        assert!(is_imports_only(&test_hunk("A.cs", &["+using System.Linq;", "+global using Foo;"])));
        assert!(!is_imports_only(&test_hunk("A.cs", &["+using (var f = Open());"])));
    }

    #[test]
    fn typescript_multi_line_import() {
        let h = test_hunk("a.ts", &["+import {", "+  a,", "+  b,", "+} from './x';", "+export * from './y';"]);
        assert!(is_imports_only(&h));
    }

    #[test]
    fn python_and_go_imports() {
        assert!(is_imports_only(&test_hunk("a.py", &["+from x import (", "+    a,", "+)", "+import os"])));
        assert!(is_imports_only(&test_hunk("a.go", &[" import (", "+\t\"fmt\"", " )"])));
    }

    #[test]
    fn unknown_languages_and_blank_only_hunks_are_not_imports() {
        assert!(!is_imports_only(&test_hunk("a.txt", &["+import x"])));
        assert!(!is_imports_only(&test_hunk("a.rs", &["+"])));
    }
}
