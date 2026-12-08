# mdbook-i18n-helpers, patched

The science book's French translation (`docs/science/po/fr.po`) is built
with [mdbook-i18n-helpers](https://github.com/google/mdbook-i18n-helpers)
0.4.0, the release made for mdBook 0.5. `math.patch` changes two lines of it.

## Why the patch

The `gettext` preprocessor parses each page, swaps every paragraph for its
translation and writes the page back as Markdown. Version 0.4.0 parses
without pulldown-cmark's math extension, so the TeX between dollar signs
is read as text and written back escaped: `T_\odot` becomes `T\_\\odot`,
`<` becomes `\<`, and KaTeX rejects the formula. Upstream issue
[#105](https://github.com/google/mdbook-i18n-helpers/issues/105) reported it
and was closed without a fix.

The patch turns on `Options::ENABLE_MATH` and lets inline and display math
pass like inline code. With it, every one of the book's equations renders
in both languages.

## Usage

`mise run docs:i18n-tools` downloads the crate from crates.io, checks its
SHA-256, applies the patch and installs `mdbook-gettext` and
`mdbook-xgettext` into `target/docs-tools/bin`. It does nothing when the
installed version and patch are already current. `docs:build` and `docs:po`
run it first; there is no need to call it by hand.

## When to drop it

When a release of mdbook-i18n-helpers parses math, pin that version in
`docs:i18n-tools`, delete this folder, and check that `mise run docs:build`
reports no KaTeX error.
