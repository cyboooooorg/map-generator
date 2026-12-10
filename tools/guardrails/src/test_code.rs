//! Which source files are test code: `tests.rs`, `*_tests.rs` and the
//! files of `#[cfg(test)]` modules. Shared by the human-text and the
//! sourced-constants guardrails, which leave test code out (#1239).

use std::fs;
use std::path::{Path, PathBuf};

use syn::visit::{self, Visit};
use syn::{Attribute, ItemMod, Lit};

/// The Rust files under `dir`, sorted by name, each with its source. With
/// `skip_tests`, test code is left out: `tests.rs`, `*_tests.rs`, and the
/// files of `#[cfg(test)]` modules with their submodules (`x.rs`,
/// `x/mod.rs`, a `#[path]` file, under inline modules too). An error
/// when no file is found or one cannot be read, so a check cannot pass on
/// nothing.
pub fn sources(dir: &Path, skip_tests: bool) -> Result<Vec<(PathBuf, String)>, String> {
    let mut sources = Vec::new();
    for entry in walkdir::WalkDir::new(dir)
        .sort_by_file_name()
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
    {
        let name = entry.file_name().to_string_lossy();
        if skip_tests && (name == "tests.rs" || name.ends_with("_tests.rs")) {
            continue;
        }
        let source = fs::read_to_string(entry.path())
            .map_err(|error| format!("{}: {error}", entry.path().display()))?;
        sources.push((entry.into_path(), source));
    }
    if sources.is_empty() {
        return Err(format!("{}: no Rust source scanned", dir.display()));
    }
    if !skip_tests {
        return Ok(sources);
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
    sources.retain(|(path, _)| {
        !test_only
            .iter()
            .any(|(file, children)| path == file || path.starts_with(children))
    });
    Ok(sources)
}

/// Whether an item is test code: `#[test]` or `#[cfg(test)]`.
pub(crate) fn is_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("test")
            || (attr.path().is_ident("cfg")
                && attr
                    .parse_args::<syn::Ident>()
                    .is_ok_and(|ident| ident == "test"))
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_files_are_left_out_only_when_asked() {
        let dir = tempfile::tempdir().unwrap();
        assert!(sources(dir.path(), false).is_err(), "no source");
        // Test-only module files are skipped: from a `lib.rs`, a `mod.rs`
        // (with the `x/mod.rs` form) and an ordinary file, their
        // submodules, a `#[path]` file and the modules of an inline
        // `#[cfg(test)]` module. Modules declared without it are kept.
        let engine = [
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
            ("out.rs", ""),
            ("foo/kept.rs", ""),
        ];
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
            "tests.rs",
            "out_tests.rs",
        ];
        let files = engine
            .into_iter()
            .chain(tests.iter().map(|file| (*file, "")));
        for (file, source) in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, source).unwrap();
        }
        let names = |skip| -> Vec<String> {
            let mut names: Vec<String> = sources(dir.path(), skip)
                .unwrap()
                .into_iter()
                .map(|(path, _)| {
                    let path = path.strip_prefix(dir.path()).unwrap();
                    path.to_string_lossy().into_owned()
                })
                .collect();
            names.sort();
            names
        };
        let mut kept: Vec<&str> = engine.iter().map(|(file, _)| *file).collect();
        kept.sort_unstable();
        assert_eq!(names(true), kept);
        kept.extend(tests);
        kept.sort_unstable();
        assert_eq!(names(false), kept);
    }
}
