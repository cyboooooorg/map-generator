//! The domain emits codes, parameters and cause trees, never human text
//! (CLAUDE.md, Architecture; #1221).
//!
//! A string literal of a domain crate, outside test code, has the shape
//! of a code: no space at all (`terrain.age`, a serde name, a cause key),
//! or a code with its parameters (`science.eos.out-of-range: pressure={}`,
//! `…: mass={}, core={}`), the error format of #812. The first literal of
//! `write!`, `writeln!` and `format!` is checked too, since the `Display`
//! of an error is where text would go. Messages to the developer are left
//! out: `assert!`, `panic!` and the other macros, `.expect(…)`, attributes
//! and doc comments.

use std::fs;
use std::path::Path;

use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, ExprLit, ExprMethodCall, ItemFn, ItemMod, Lit, LitStr, Macro, Token};

/// Literals with a space that are not text, each with its file and why:
/// the list only shrinks (an entry no longer found fails).
pub const ALLOWED: [(&str, &str, &str); 5] = [
    (
        "crates/science/src/radiation/spectrum.rs",
        " k_{t}K",
        "a column key of a pair table's header",
    ),
    (
        "crates/timeline/src/designation.rs",
        "MGS {} A",
        "the star's seed key, a frozen identifier",
    ),
    (
        "crates/timeline/src/designation.rs",
        "MGS {} {}",
        "a planet's seed key, a frozen identifier",
    ),
    (
        "crates/timeline/src/designation.rs",
        "{CATALOGUE} {} A",
        "the star's designation, a name",
    ),
    (
        "crates/timeline/src/designation.rs",
        "{CATALOGUE} {} {}",
        "a planet's designation, a name",
    ),
];

/// Each literal of `source` that is not a code, outside test code.
/// Panics when `source` does not parse: the compiler would reject it first.
pub fn texts(source: &str) -> Vec<String> {
    let file = syn::parse_file(source).expect("source parses");
    let mut finder = Finder::default();
    finder.visit_file(&file);
    finder.found
}

/// Whether `text` has the shape of a code, with or without parameters.
pub fn is_code(text: &str) -> bool {
    let word = |w: &str| {
        !w.is_empty()
            && w.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.-".contains(c))
    };
    if !text.contains(' ') {
        return true;
    }
    let Some((code, params)) = text.split_once(": ") else {
        return false;
    };
    word(code)
        && params.split(", ").all(|param| {
            param
                .split_once('=')
                .is_some_and(|(key, value)| word(key) && !value.contains(' '))
        })
}

/// One line per literal that reads as text in the domain crates under
/// `root`, test files (`tests.rs`, `*_tests.rs`) left out and [`ALLOWED`]
/// literals spared, and per [`ALLOWED`] entry no longer found. An error
/// when a crate has no Rust source or a file cannot be read, so the check
/// cannot pass on nothing.
pub fn domain_texts(root: &Path) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let mut seen = Vec::new();
    for domain in crate::lints::DOMAIN {
        let dir = root.join("crates").join(domain).join("src");
        let mut scanned = 0;
        for entry in walkdir::WalkDir::new(&dir)
            .sort_by_file_name()
            .into_iter()
            .filter_map(Result::ok)
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
        {
            let name = entry.file_name().to_string_lossy();
            if name == "tests.rs" || name.ends_with("_tests.rs") {
                continue;
            }
            scanned += 1;
            let source = fs::read_to_string(entry.path())
                .map_err(|error| format!("{}: {error}", entry.path().display()))?;
            let file = entry.path().strip_prefix(root).unwrap_or(entry.path());
            let file = file.to_string_lossy();
            for text in texts(&source) {
                if ALLOWED.iter().any(|(f, t, _)| *f == file && *t == text) {
                    seen.push((file.to_string(), text));
                } else {
                    found.push(format!("{file}: {text:?}"));
                }
            }
        }
        if scanned == 0 {
            return Err(format!("{}: no Rust source scanned", dir.display()));
        }
    }
    for (file, text, _) in ALLOWED {
        if !seen.iter().any(|(f, t)| f == file && t == text) {
            found.push(format!("{file}: {text:?} is allowed but no longer found"));
        }
    }
    Ok(found)
}

#[derive(Default)]
struct Finder {
    found: Vec<String>,
}

impl Finder {
    fn check(&mut self, lit: &LitStr) {
        let text = lit.value();
        if !is_code(&text) {
            self.found.push(text);
        }
    }
}

fn is_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("test")
            || (attr.path().is_ident("cfg")
                && attr
                    .parse_args::<syn::Ident>()
                    .is_ok_and(|ident| ident == "test"))
    })
}

impl<'ast> Visit<'ast> for Finder {
    fn visit_attribute(&mut self, _: &'ast Attribute) {}

    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        if !is_test(&item.attrs) {
            visit::visit_item_mod(self, item);
        }
    }

    fn visit_item_fn(&mut self, item: &'ast ItemFn) {
        if !is_test(&item.attrs) {
            visit::visit_item_fn(self, item);
        }
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if call.method == "expect" {
            self.visit_expr(&call.receiver);
        } else {
            visit::visit_expr_method_call(self, call);
        }
    }

    fn visit_lit(&mut self, lit: &'ast Lit) {
        if let Lit::Str(lit) = lit {
            self.check(lit);
        }
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        let Some(name) = mac.path.segments.last().map(|s| s.ident.to_string()) else {
            return;
        };
        let at = match name.as_str() {
            "format" => 0,
            "write" | "writeln" => 1,
            _ => return,
        };
        let args = mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated);
        if let Ok(args) = args
            && let Some(Expr::Lit(ExprLit {
                lit: Lit::Str(lit), ..
            })) = args.iter().nth(at)
        {
            self.check(lit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_with_or_without_parameters_are_codes() {
        for code in [
            "",
            "terrain.age",
            "Planet",
            "{}",
            "science.eos.out-of-range: pressure={}",
            "science.giant.out-of-table: mass={}, core={:?}",
        ] {
            assert!(is_code(code), "{code:?}");
        }
        for text in [
            "phases are ordered by pressure",
            "{FILE} line {number}: {:?} is not a valid number",
            "science.eos: the pressure is too high",
            "a.b: key=two words",
        ] {
            assert!(!is_code(text), "{text:?}");
        }
    }

    #[test]
    fn text_is_found_in_literals_and_formats_outside_tests() {
        let source = r#"
            /// Doc text is not output.
            #[expect(clippy::x, reason = "a reason")]
            fn f(w: &mut W) -> Result<(), E> {
                let _ = "a plain sentence";
                let _ = format!("another sentence {}", 1);
                write!(w, "the third one")?;
                assert!(true, "a developer message");
                x.expect("a developer message");
                Err("science.code: value={}".into())
            }
            #[test]
            fn t() { let _ = "test text"; }
            #[cfg(test)]
            mod tests { const T: &str = "test text"; }
        "#;
        assert_eq!(
            texts(source),
            ["a plain sentence", "another sentence {}", "the third one"]
        );
    }
}
