//! Every decimal number written inside an expression of `science`,
//! `system` and `world` is sourced, calibrated or a definition too (No
//! invented data, rule 3; #1261): [`crate::constants`] reads only named
//! constants and `let` bindings.

use syn::visit::{self, Visit};
use syn::{Attribute, ImplItemConst, ItemConst, ItemMod, ItemStatic};

use crate::constants::PREFIXES;

/// Absolute values a float literal may take in an expression with no
/// comment: plain mathematical numbers (halves, quarters, small factors,
/// powers of ten), not physical data.
pub const TRIVIAL: [f64; 10] = [0.0, 0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 10.0, 100.0, 1000.0];

/// The float literals of `source` written in an expression, outside
/// `const` and `static` items (which [`crate::constants`] checks), outside
/// [`TRIVIAL`] and with no line comment holding one of [`PREFIXES`]
/// after them on their line, or in the block of line comments (doc
/// comments do not count) right above their line or above the statement
/// that holds them, as `path line N: value`. A macro call's arguments are
/// read as expressions when they parse as a list or an array (#1292).
/// Test code (`#[cfg(test)]` modules, `#[test]` functions) is skipped;
/// test files are left out by the caller. Panics when `source` does not
/// parse: the compiler would reject it first.
pub fn unexplained(source: &str) -> Vec<String> {
    let file = syn::parse_file(source).expect("source parses");
    let lines: Vec<&str> = source.lines().collect();
    let mut finder = Finder {
        lines: &lines,
        path: Vec::new(),
        statements: Vec::new(),
        found: Vec::new(),
    };
    finder.visit_file(&file);
    finder.found
}

struct Finder<'a> {
    lines: &'a [&'a str],
    path: Vec<String>,
    /// The first line of each statement the visitor is inside.
    statements: Vec<usize>,
    found: Vec<String>,
}

/// `[tokens]`, with the tokens' own spans kept for the comment lookup.
fn quote_array(tokens: &proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let group = proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, tokens.clone());
    proc_macro2::TokenTree::Group(group).into()
}

/// Whether `text` holds one of [`PREFIXES`].
fn prefixed(text: &str) -> bool {
    PREFIXES.iter().any(|prefix| text.contains(prefix))
}

impl Finder<'_> {
    fn line(&self, n: usize) -> &str {
        self.lines.get(n.wrapping_sub(1)).copied().unwrap_or("")
    }

    /// Whether the block of line comments (not doc comments) right above
    /// line `n` (1-based) carries a prefixed comment.
    fn above(&self, n: usize) -> bool {
        (1..n)
            .rev()
            .map(|k| self.line(k).trim_start())
            .take_while(|text| text.starts_with("//"))
            .filter(|text| !text.starts_with("///") && !text.starts_with("//!"))
            .any(prefixed)
    }

    /// Whether the literal ending at `end` is explained: a prefixed line
    /// comment after it on its line (a `//` in a string before it does
    /// not count), above its line, or above its innermost statement.
    fn explained(&self, start: proc_macro2::LineColumn, end: proc_macro2::LineColumn) -> bool {
        let after = self.line(end.line).get(end.column..).unwrap_or("");
        after.find("//").is_some_and(|at| prefixed(&after[at..]))
            || self.above(start.line)
            || self.statements.last().is_some_and(|&n| self.above(n))
    }
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_item_const(&mut self, _: &'ast ItemConst) {}
    fn visit_item_static(&mut self, _: &'ast ItemStatic) {}
    fn visit_impl_item_const(&mut self, _: &'ast ImplItemConst) {}
    fn visit_trait_item_const(&mut self, _: &'ast syn::TraitItemConst) {}
    fn visit_attribute(&mut self, _: &'ast Attribute) {}

    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        if crate::test_code::is_test(&item.attrs) {
            return;
        }
        self.path.push(item.ident.to_string());
        visit::visit_item_mod(self, item);
        self.path.pop();
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        if crate::test_code::is_test(&item.attrs) {
            return;
        }
        self.path.push(item.sig.ident.to_string());
        visit::visit_item_fn(self, item);
        self.path.pop();
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        if crate::test_code::is_test(&item.attrs) {
            return;
        }
        self.path.push(item.sig.ident.to_string());
        visit::visit_impl_item_fn(self, item);
        self.path.pop();
    }

    fn visit_stmt(&mut self, stmt: &'ast syn::Stmt) {
        use syn::spanned::Spanned;
        self.statements.push(stmt.span().start().line);
        visit::visit_stmt(self, stmt);
        self.statements.pop();
    }

    /// A macro call's arguments are tokens to `syn`: read them as a list
    /// of expressions (`assert!`, `format!`, `vec![a, b]`) or as an array
    /// (`vec![a; n]`) and visit those; a body that is neither is skipped.
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        use syn::parse::Parser;
        use syn::punctuated::Punctuated;
        let list = Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
        if let Ok(args) = list.parse2(mac.tokens.clone()) {
            args.iter().for_each(|arg| self.visit_expr(arg));
        } else {
            let tokens = &mac.tokens;
            if let Ok(array) = syn::parse2::<syn::Expr>(quote_array(tokens)) {
                self.visit_expr(&array);
            }
        }
    }

    fn visit_lit_float(&mut self, lit: &'ast syn::LitFloat) {
        let value = lit.base10_digits();
        let trivial = value
            .parse::<f64>()
            .is_ok_and(|x| TRIVIAL.contains(&x.abs()));
        let (start, end) = (lit.span().start(), lit.span().end());
        if !trivial && !self.explained(start, end) {
            self.found.push(format!(
                "{} line {}: {value}",
                self.path.join("::"),
                start.line
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::unexplained;

    #[test]
    fn a_bare_literal_in_an_expression_is_reported() {
        let found = unexplained("fn f(x: f64) -> f64 { (-(x / 0.13).powi(2)).exp() }");
        assert_eq!(found, ["f line 1: 0.13"]);
    }

    #[test]
    fn a_prefixed_comment_on_the_line_or_above_explains_it() {
        let source = "fn f(x: f64) -> f64 {\n    \
            // Definition: the Taylor term of order 3.\n    \
            x * x * x / 6.0 + x / 7.0 // Source: Smith 2001.\n}";
        assert!(unexplained(source).is_empty());
    }

    #[test]
    fn a_prefix_anywhere_in_the_comment_block_above_explains_it() {
        let source = "fn f(x: f64) -> f64 {\n    \
            // Definition: a sixth, the cubic\n    \
            // Taylor term's.\n    x / 6.0\n}";
        assert!(unexplained(source).is_empty());
    }

    #[test]
    fn a_comment_past_a_code_line_does_not() {
        let source = "fn f(x: f64) -> f64 {\n    // Definition: a sixth.\n    \
            let y = x;\n    y / 6.0\n}";
        assert_eq!(unexplained(source), ["f line 4: 6.0"]);
    }

    #[test]
    fn a_comment_without_a_prefix_does_not() {
        let source = "fn f(x: f64) -> f64 {\n    // a sixth\n    x / 6.0\n}";
        assert_eq!(unexplained(source), ["f line 3: 6.0"]);
    }

    #[test]
    fn trivial_values_are_skipped() {
        let source = "fn f(x: f64) -> f64 { x * 0.5 - 2.0 + 1e3 - -0.25 }";
        assert!(unexplained(source).is_empty());
    }

    #[test]
    fn constants_are_left_to_the_constants_check() {
        assert!(unexplained("const K: f64 = 0.13;\nfn f() -> f64 { K }").is_empty());
    }

    #[test]
    fn test_code_is_skipped() {
        let source = "#[cfg(test)]\nmod tests { fn g() -> f64 { 0.13 } }\n\
            #[test]\nfn t() { let _ = 0.13; }\n\
            struct S;\nimpl S {\n    #[cfg(test)]\n    fn h() -> f64 { 0.13 }\n}";
        assert!(unexplained(source).is_empty());
    }

    #[test]
    fn a_comment_above_the_statement_explains_a_later_line() {
        let source = "fn f(x: f64) -> f64 {\n    \
            // Definition: the cuts of the series.\n    \
            let y = if x < 1e-8 {\n        x\n    } else if x < 1e-2 {\n        \
            2.0 * x\n    } else {\n        x\n    };\n    y\n}";
        assert!(unexplained(source).is_empty());
    }

    #[test]
    fn a_doc_comment_does_not_explain() {
        let source = "/// Definition: a sixth.\nfn f(x: f64) -> f64 {\n    x / 6.0\n}";
        assert_eq!(unexplained(source), ["f line 3: 6.0"]);
    }

    #[test]
    fn a_double_slash_in_a_string_before_the_literal_does_not_explain() {
        let source = "fn f(x: f64) -> (&'static str, f64) {\n    \
            (\"// Source: none\", x / 6.0)\n}";
        assert_eq!(unexplained(source), ["f line 2: 6.0"]);
    }

    #[test]
    fn suffixed_and_exponent_forms_are_read() {
        let source = "fn f(x: f32) -> f32 {\n    x * 0.13f32 + 1e-7\n}";
        assert_eq!(unexplained(source), ["f line 2: 0.13", "f line 2: 1e-7"]);
    }

    #[test]
    fn literals_in_macro_calls_are_read() {
        let source = "fn f(x: f64) -> Vec<f64> {\n    \
            assert!(x < 0.37, \"{}\", 0.5);\n    \
            let _ = vec![0.13, x];\n    vec![0.29; 3]\n}";
        assert_eq!(
            unexplained(source),
            ["f line 2: 0.37", "f line 3: 0.13", "f line 4: 0.29"]
        );
    }

    #[test]
    fn a_comment_explains_a_macro_literal_too() {
        let source =
            "fn f() -> Vec<f64> {\n    // Definition: a seed of 0.29.\n    vec![0.29; 3]\n}";
        assert!(unexplained(source).is_empty());
    }

    #[test]
    fn a_nested_macro_is_read() {
        let source = "fn f() {\n    assert!(vec![0.13].len() > 0);\n}";
        assert_eq!(unexplained(source), ["f line 2: 0.13"]);
    }

    #[test]
    fn a_body_that_is_not_expressions_is_skipped() {
        let source = "macro_rules! m { ($x:expr) => { $x * 0.13 }; }\n\
            fn f(x: Option<f64>) -> bool {\n    matches!(x, Some(y) if y > 0.37)\n}";
        assert!(unexplained(source).is_empty());
    }

    #[test]
    fn integers_are_not_float_literals() {
        assert!(unexplained("fn f(x: f64) -> f64 { x.powi(7) }").is_empty());
    }
}
