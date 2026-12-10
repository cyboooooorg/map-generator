//! The domain emits codes, parameters and cause trees, never human text
//! (CLAUDE.md, Architecture; #1221).
//!
//! A string literal of a domain crate, outside test code, has the shape
//! of a code: no space at all (`terrain.age`, a serde name, a cause key),
//! or a code with its parameters (`science.eos.out-of-range: pressure={}`,
//! `…: mass={}, core={}`), the error format of #812. Every string literal
//! inside a macro is checked too (`write!`, `format!`, the `contract_enum!`
//! codes…). Messages to the developer are left out: [`DEVELOPER_MACROS`],
//! `.expect(…)`, `.expect_err(…)`, attributes and doc comments.

use std::fs;
use std::path::{Path, PathBuf};

use syn::buffer::Cursor;
use syn::parse::ParseStream;
use syn::visit::{self, Visit};
use syn::{
    Attribute, ExprMethodCall, ImplItemFn, ItemConst, ItemFn, ItemImpl, ItemMod, ItemStatic, Lit,
    LitStr, Macro,
};

/// Macros whose text is for the developer, never emitted.
pub const DEVELOPER_MACROS: [&str; 11] = [
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "panic",
    "unreachable",
    "todo",
    "unimplemented",
    "macro_rules",
];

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
/// `root`, test files (`tests.rs`, `*_tests.rs`, and the files of
/// `#[cfg(test)]` modules, see [`test_modules`]) left out and [`ALLOWED`]
/// literals spared, and per [`ALLOWED`] entry no longer found. An error
/// when a crate has no Rust source or a file cannot be read, so the check
/// cannot pass on nothing.
pub fn domain_texts(root: &Path) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let mut seen = Vec::new();
    for domain in crate::lints::DOMAIN {
        let dir = root.join("crates").join(domain).join("src");
        let mut sources = Vec::new();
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
            let source = fs::read_to_string(entry.path())
                .map_err(|error| format!("{}: {error}", entry.path().display()))?;
            sources.push((entry.into_path(), source));
        }
        if sources.is_empty() {
            return Err(format!("{}: no Rust source scanned", dir.display()));
        }
        // A test module's file, and the directory of its submodules.
        let test_only: Vec<(PathBuf, PathBuf)> = sources
            .iter()
            .flat_map(|(path, source)| test_modules(path, source))
            .map(|file| {
                let children = if file.ends_with("mod.rs") {
                    file.parent().unwrap_or(Path::new("")).to_path_buf()
                } else {
                    file.with_extension("")
                };
                (file, children)
            })
            .collect();
        for (path, source) in &sources {
            if test_only
                .iter()
                .any(|(file, children)| path == file || path.starts_with(children))
            {
                continue;
            }
            let file = path.strip_prefix(root).unwrap_or(path);
            let file = file.to_string_lossy();
            for text in texts(source) {
                if ALLOWED.iter().any(|(f, t, _)| *f == file && *t == text) {
                    seen.push((file.to_string(), text));
                } else {
                    found.push(format!("{file}: {text:?}"));
                }
            }
        }
    }
    for (file, text, _) in ALLOWED {
        if !seen.iter().any(|(f, t)| f == file && t == text) {
            found.push(format!("{file}: {text:?} is allowed but no longer found"));
        }
    }
    Ok(found)
}

/// The files of the test-only modules `file` declares: `mod x;` under
/// `#[cfg(test)]` or inside an inline `#[cfg(test)]` module, as `x.rs`
/// (whose directory `x/` holds its submodules) or `x/mod.rs`, or the file a
/// `#[path = "…"]` names; inline modules nest the path as rustc does.
// shortcut: rustc treats a `#[path]`-loaded file as a `mod.rs` for its own
// `mod x;`; here it is an ordinary file, so a test module it declares is
// looked for one level too deep and scanned (a loud false failure, never a
// skip). None of the domain's `#[path]` files declares a module.
fn test_modules(file: &Path, source: &str) -> Vec<PathBuf> {
    let dir = file.parent().unwrap_or(Path::new(""));
    let owns_dir = matches!(
        file.file_name().and_then(|name| name.to_str()),
        Some("lib.rs" | "main.rs" | "mod.rs")
    );
    let base = if owns_dir {
        dir.to_path_buf()
    } else {
        dir.join(file.file_stem().unwrap_or_default())
    };
    let mut finder = TestMods {
        dir: dir.to_path_buf(),
        base,
        inline: Vec::new(),
        in_test: false,
        found: Vec::new(),
    };
    finder.visit_file(&syn::parse_file(source).expect("source parses"));
    finder.found
}

struct TestMods {
    /// The declaring file's directory, where a top-level `#[path]` starts.
    dir: PathBuf,
    /// Where the declaring file's child modules live.
    base: PathBuf,
    /// The inline modules around the current item.
    inline: Vec<String>,
    /// Whether one of them is `#[cfg(test)]`.
    in_test: bool,
    found: Vec<PathBuf>,
}

impl<'ast> Visit<'ast> for TestMods {
    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        let test = self.in_test || is_test(&item.attrs);
        let mut at = self.base.clone();
        at.extend(&self.inline);
        if item.content.is_some() {
            let outer = std::mem::replace(&mut self.in_test, test);
            self.inline.push(item.ident.to_string());
            visit::visit_item_mod(self, item);
            self.inline.pop();
            self.in_test = outer;
            return;
        }
        if !test {
            return;
        }
        let path = item.attrs.iter().find_map(|attr| match &attr.meta {
            syn::Meta::NameValue(meta) if meta.path.is_ident("path") => match &meta.value {
                syn::Expr::Lit(syn::ExprLit {
                    lit: Lit::Str(lit), ..
                }) => Some(lit.value()),
                _ => None,
            },
            _ => None,
        });
        if let Some(path) = path {
            // Top level: next to the file; in an inline module: under it.
            let start = if self.inline.is_empty() {
                &self.dir
            } else {
                &at
            };
            self.found.push(start.join(path));
            return;
        }
        let module = at.join(item.ident.to_string());
        let file = module.with_extension("rs");
        self.found.push(if file.exists() {
            file
        } else {
            module.join("mod.rs")
        });
    }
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

    fn visit_impl_item_fn(&mut self, item: &'ast ImplItemFn) {
        if !is_test(&item.attrs) {
            visit::visit_impl_item_fn(self, item);
        }
    }

    fn visit_item_impl(&mut self, item: &'ast ItemImpl) {
        if !is_test(&item.attrs) {
            visit::visit_item_impl(self, item);
        }
    }

    fn visit_item_const(&mut self, item: &'ast ItemConst) {
        if !is_test(&item.attrs) {
            visit::visit_item_const(self, item);
        }
    }

    fn visit_item_static(&mut self, item: &'ast ItemStatic) {
        if !is_test(&item.attrs) {
            visit::visit_item_static(self, item);
        }
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if call.method == "expect" || call.method == "expect_err" {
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
        let name = mac.path.segments.last().map(|s| s.ident.to_string());
        if name.is_some_and(|name| DEVELOPER_MACROS.contains(&name.as_str())) {
            return;
        }
        let mut literals = Vec::new();
        // Walking raw tokens cannot fail: a body is a token stream.
        let _ = mac.parse_body_with(|input: ParseStream| {
            input.step(|cursor| Ok(((), string_literals(*cursor, &mut literals))))
        });
        for lit in &literals {
            self.check(lit);
        }
    }
}

/// Every string literal of the tokens from `cursor`, groups included;
/// returns the end of the tokens.
fn string_literals<'a>(mut cursor: Cursor<'a>, out: &mut Vec<LitStr>) -> Cursor<'a> {
    loop {
        // An attribute (`#[doc = "…"]` from a `///` in a macro) is no output.
        if let Some((punct, next)) = cursor.punct()
            && punct.as_char() == '#'
            && let Some((_, _, _, after)) = next.any_group()
        {
            cursor = after;
        } else if let Some((inside, _, _, next)) = cursor.any_group() {
            string_literals(inside, out);
            cursor = next;
        } else if let Some((literal, next)) = cursor.literal() {
            if let Lit::Str(lit) = Lit::new(literal) {
                out.push(lit);
            }
            cursor = next;
        } else if let Some((_, next)) = cursor.token_tree() {
            cursor = next;
        } else {
            return cursor;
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
                x.expect_err("a developer message");
                let _ = vec![Some("a fourth one")];
                Err("science.code: value={}".into())
            }
            #[test]
            fn t() { let _ = "test text"; }
            #[cfg(test)]
            mod tests { const T: &str = "test text"; }
            #[cfg(test)]
            const U: &str = "test text";
            impl S {
                #[cfg(test)]
                fn t() { let _ = "test text"; }
            }
            contract_enum! { Kind { /// Doc text is not output.
                Molten => "partly molten" } }
        "#;
        assert_eq!(
            texts(source),
            [
                "a plain sentence",
                "another sentence {}",
                "the third one",
                "a fourth one",
                "partly molten"
            ]
        );
    }

    #[test]
    fn domain_texts_refuses_nothing_and_reports_stale_allowed_entries() {
        let root = tempfile::tempdir().unwrap();
        assert!(domain_texts(root.path()).is_err(), "no source");
        for domain in crate::lints::DOMAIN {
            let src = root.path().join("crates").join(domain).join("src");
            fs::create_dir_all(&src).unwrap();
            fs::write(src.join("lib.rs"), "").unwrap();
            fs::write(src.join("tests.rs"), "const T: &str = \"test text\";").unwrap();
        }
        assert_eq!(domain_texts(root.path()).unwrap().len(), ALLOWED.len());
        fs::write(
            root.path().join("crates/timeline/src/designation.rs"),
            "fn f() -> String { format!(\"MGS {} A\", 1) }\nconst E: &str = \"a sentence\";",
        )
        .unwrap();
        // Test-only module files are skipped: from a `lib.rs`, a `mod.rs`
        // (with the `x/mod.rs` form) and an ordinary file, their
        // submodules, a `#[path]` file and the modules of an inline
        // `#[cfg(test)]` module. Modules declared without it are scanned.
        let world = root.path().join("crates/world/src");
        let files: [(&str, &str); 5] = [
            (
                "lib.rs",
                "#[cfg(test)]\nmod helper;\n#[cfg(test)]\n#[path = \"far.rs\"]\nmod near;\n\
                 mod out;\nmod planet;\nmod foo;",
            ),
            ("planet/mod.rs", "#[cfg(test)]\nmod t;"),
            (
                "foo.rs",
                "#[cfg(test)]\nmod u;\nmod a { #[cfg(test)] mod v; }\n\
                 #[cfg(test)]\nmod w { mod x; }\nmod y { #[cfg(test)] #[path = \"z.rs\"] mod z; }",
            ),
            ("out.rs", "const E: &str = \"out text\";"),
            ("foo/kept.rs", "const E: &str = \"kept text\";"),
        ];
        for (file, source) in files {
            fs::create_dir_all(world.join(file).parent().unwrap()).unwrap();
            fs::write(world.join(file), source).unwrap();
        }
        let tests = [
            "helper.rs",
            "helper/inner.rs",
            "far.rs",
            "planet/t/mod.rs",
            "planet/t/deep.rs",
            "foo/u.rs",
            "foo/a/v.rs",
            "foo/w/x.rs",
            "foo/y/z.rs",
        ];
        for file in tests {
            fs::create_dir_all(world.join(file).parent().unwrap()).unwrap();
            fs::write(world.join(file), "const T: &str = \"test text\";").unwrap();
        }
        let mut expected = vec![
            "crates/timeline/src/designation.rs: \"a sentence\"".to_owned(),
            "crates/world/src/foo/kept.rs: \"kept text\"".to_owned(),
            "crates/world/src/out.rs: \"out text\"".to_owned(),
        ];
        expected.extend(
            ALLOWED
                .iter()
                .filter(|(_, text, _)| *text != "MGS {} A")
                .map(|(file, text, _)| format!("{file}: {text:?} is allowed but no longer found")),
        );
        assert_eq!(domain_texts(root.path()).unwrap(), expected);
    }
}
