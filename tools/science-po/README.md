# science-po

Helpers to translate the science book (`docs/science`) into French one
article at a time, without opening the 2 MB `docs/science/po/fr.po`. The
rules of the translation itself are in the "Translating" section of
[`docs/science/README.md`](../../docs/science/README.md).

## Prerequisites

- Python 3 (standard library only).
- GNU gettext on the `PATH` (`brew install gettext`; on macOS it lives in
  `/opt/homebrew/bin`).
- `mise run docs:po` run first: it refreshes `fr.po` and writes
  `target/po/messages.pot`, which `merge` needs.

## Usage

Run every command from the repository root.

```bash
mise run docs:po
python3 tools/science-po/po.py export lagrange-points.md lagrange-points.json
python3 tools/science-po/po.py export images/lagrange-points-jupiter.svg lagrange-figure.json
# fill the values of both JSON files with the French
python3 tools/science-po/po.py merge lagrange-points.json lagrange-figure.json
mise run docs:check
```

An article's figures are exported on their own: translate the text of
each `images/*.svg` the article links along with the article, or its
French page shows a figure in English (or one with only a few names in
French).

- `export <article.md> <out.json>` writes `{english: ""}` for each entry of
  the article that has no translation yet, or a fuzzy one (its English
  changed since): paragraphs, headings, list items, table cells, code
  blocks. `README.md` is the book's introduction. Give a figure,
  `images/<name>.svg`, instead of an article to export the text drawn in
  it.
- `merge <file.json>...` puts the non-empty values into `fr.po`, through a
  gettext compendium: they replace the empty and fuzzy entries, and other
  entries already translated are kept. It fixes the
  French typography on the way (`’` for `'`, U+00A0 before `: ; ? !` and
  inside `« »`), outside code, math, link targets, URLs, `{#anchors}` and
  HTML tags (a `<` followed by a letter, `/` or `!`: a bare `<` in a
  figure label such as `M < 0,5` is text).
  A value equal to its key (a reference, a code block) is left untouched.
  A key found in several files (a table cell shared by two articles) is
  merged once, with the value of the first file that has it. It ends by
  running `svg`.
- `svg` writes `docs/science/images/<name>.fr.svg` for each hand-written
  SVG with at least one string translated (and not fuzzy): the English
  file with the text of its `<title>`, `<desc>` and `<text>` replaced,
  the rest byte for byte. A translation ending with a heading's
  `{#anchor}` (a label equal to a heading's English) goes in without it.
  It removes a variant left with no translation.
  Then it points each image of a translated entry at its variant (in
  `images/` or `figures/`) when one exists, and back at the English file
  when none does. `mise run docs:po` runs it last.
- `svg-pot <out.pot>` writes the strings of the hand-written SVGs as a
  gettext template; `mise run docs:po` adds it to the book's before
  merging, so they are entries of `fr.po`.
- `check` lists the translated entries whose typography is still off,
  every French variant missing, stale or left over, and every image still
  pointing at the English file while a variant exists, and exits with 1 if
  there is any. `mise run docs:check` runs it, and so does CI.
- `test` runs the script's self-checks.

Keep the JSON files out of the repository (the scratchpad or `target/`).

## Translating with agents

The JSON file is what an agent fills: give it the file, the article's
Markdown for context and the rules of `docs/science/README.md`, and ask it
to load the keys with Python and write the values, so that no key is
retyped. One agent per article can run in parallel; merge all their files
in one `merge` call. Then check what agents tend to get wrong:

- a code block or a Rust comment translated: set the value back to the key;
- an interface label quoted in the text: use the app's French string from
  `web/src/lib/i18n/fr.ts`;
- the text of a link to another article: use that article's French title
  (its `SUMMARY.md` entry in `fr.po`).

## Rendering a figure

Look at each French figure next to the English one before merging, to
catch a label that overflows or collides. Render both with headless
Chromium, which places SVG text as the browser does (`sips` and
`qlmanage` misplace it), at the size of the `viewBox`, then shrink a copy
to 800 px before looking at it:

```bash
shell=$(ls -d ~/Library/Caches/ms-playwright/chromium_headless_shell-*/chrome-headless-shell-*/chrome-headless-shell | tail -1)
"$shell" --headless --disable-gpu --hide-scrollbars --window-size=860,540 \
  --screenshot="$PWD/target/fig.fr.png" "file://$PWD/docs/science/images/<name>.fr.svg"
sips -Z 800 target/fig.fr.png --out target/fig.fr-800.png
```

`chrome-headless-shell` comes with Playwright
(`npx playwright install chromium-headless-shell`). Take the window size
from the SVG's `viewBox`. A label that overflows is shortened in the JSON,
then `fr.po` is rebuilt from `main` (`mise run docs:po`, then `merge`).
