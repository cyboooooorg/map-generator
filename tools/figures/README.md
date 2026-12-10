# `figures`: the science book's figures

Draws the figures of the science book (`docs/science`) as SVG, from the
laws of the `science` crate through its public API. A figure shows what
the code computes, so the page and the engine cannot drift apart: a
change of a law changes the figure, and `mise run docs:check` fails until
the regenerated file is committed.

## Prerequisites

The Rust toolchain of the workspace and `mise`. Nothing else: the SVG is
written by the `plotters` crate, with no bitmap backend and no system
font.

## Usage

```bash
mise run docs:figures                  # write docs/science/figures/*.svg and *.fr.svg
mise run docs:figures -- --check       # compare only; exit 1 on a stale file
cargo run -q -p figures -- --out DIR   # write somewhere else
```

`--check` writes nothing: it prints each missing or stale file by name
and exits 1. `mise run docs:check` runs it first.

## Languages

Each figure is drawn twice: `<name>.svg` for the English book and
`<name>.fr.svg` for the French one (`docs/science/po/fr.po` points the
French pages at it, through `tools/science-po`). Its labels are written in
both languages next to each other in the code, with `lang.pick("…", "…")`,
and its tick labels go through `lang.tick`, which writes `0,1` and
`10 000` (U+202F from five digits) in French; an axis that keeps
plotters' own rounding passes its text through `lang.number` instead.
`--check` compares both files. The French follows the book's rules:
decimal comma, `Ga`, `UA`, French names of bodies.

## Error codes

An error stops the run with exit code 1 and prints one line in the
workspace's error format (see "Error codes" in
[`crates/timeline/README.md`](../../crates/timeline/README.md)), checked
by `science::assert_error_codes!`:

| Code | Parameters | When |
| --- | --- | --- |
| `figures.draw` | the backend's text, last | The drawing backend refused an element |
| `figures.invalid-font` | | The committed font did not register |
| `figures.io` | `path` (quoted), then the system's text, last | A figure file or its directory could not be read or written |

A usage error (an unknown flag) is not one of them: it prints the usage
and exits 2.

## Adding a figure

1. Write a function `fn my_figure(lang: Lang) -> Result<String, FigureError>`
   that draws through `svg(width, height, |area| …)`, every label through
   `lang.pick` and every tick through `lang.tick`. Never build an
   `SVGBackend` directly: `svg` registers the font.
2. Add one `Figure { name, render }` entry to `figures()` in `src/lib.rs`.
3. Read laws only through the public API of `science`. A number that
   belongs to the figure itself (a reference body, say) is a `const`
   whose doc comment starts with `Source:`.
4. Run `mise run docs:figures`, commit both SVGs, and link the English
   one from its page in `docs/science/` with `![…](figures/<name>.svg)`;
   once the page is translated, `tools/science-po` points the French one
   at `<name>.fr.svg`.

Never edit an SVG by hand: the next run overwrites it.

## Why the font is committed

SVG text is laid out from font metrics. With a system font, macOS and the
CI runner would measure the same label differently and the files would
differ byte for byte, so `--check` would fail on one of them. The binary
therefore carries one font and registers it as `sans-serif`:

- Noto Sans Regular 2.015, the `unhinted/ttf` file of the
  [NotoSans-v2.015 release](https://github.com/notofonts/latin-greek-cyrillic/releases/tag/NotoSans-v2.015)
  of `notofonts/latin-greek-cyrillic`;
- licence: SIL Open Font License 1.1, in `fonts/OFL.txt`.

To change the font, replace both files, update this section and
regenerate the figures.
