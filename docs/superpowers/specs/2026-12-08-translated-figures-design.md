# Translated figures in the science book

Issue #1119, part of the French book (#1109).

## Intent

The French pages of the science book translate the alt text of each
figure but show the English SVG: "Sun", "Jupiter's motion", "5.2 AU" on
the French `lagrange-points` page. A French reader should see French in
the figures too, and a figure should not silently drift from its English
source once translated.

## Goals

- Every figure of a translated article shows French text on the French
  page: labels, units, numbers, `<title>` and `<desc>`.
- The French of the hand-written figures lives in `docs/science/po/fr.po`
  with the rest of the book, and goes fuzzy when its English changes.
- A change to an English figure's geometry reaches the French variant
  with no hand work.
- `mise run docs:check` fails on a stale French variant, and on a French
  page that still links the English figure while a French one exists.

## Non-goals

- Translating the figures of articles not yet translated: they follow
  their batch of #1109. This change does the tooling, the two generated
  figures, and the four hand-written figures of translated articles
  (`lagrange-points-jupiter`, `eccentric-orbits-ellipse`,
  `moon-shapes-sizes`, `ring-moons-saturn`).
- A French layout distinct from the English one. A French label that
  does not fit is shortened, not moved.
- Other languages: the code names French only, as the book does.

## Anti-goals

- A French SVG edited by hand: it would drift from the English one.
- Translations kept outside `fr.po` for the hand-written figures.

## Rules of translation

As for the articles (`docs/science/README.md`, "Translating"): French
names of celestial bodies, decimal comma, U+202F as thousands separator,
`ua` for AU, `Ga`/`Ma`, "l'application". A source line stays as in
English except the words around the references.

## Approaches

- **A. Hand-written `<name>.fr.svg` copies** stamped with the sha256 of
  their English file; `docs:check` fails when the stamp is stale. Least
  tooling, but the French lives outside `fr.po` and every English
  geometry change is redone by hand in the copy.
- **B. SVG text in `fr.po`, variants generated** (chosen). The strings
  of each hand-written SVG are extracted next to the book's messages, a
  tool writes `<name>.fr.svg` from the English file and `fr.po`.
  Geometry follows the English file for free, text goes fuzzy through
  gettext. Cost: a step in `docs:po` and a generator in `po.py`.
- **C. Like B, in a separate `po/figures.fr.po`**: dropped, the user wants
  the translations in one file.

The user picked B.

## Design

### Hand-written figures (`docs/science/images/`)

All 14 SVGs hold plain text in `<title>`, `<desc>` and `<text>` (no
`<tspan>`, at most `&amp;`). `tools/science-po/po.py` gains:

- **Extraction.** `po.py svg-pot` writes `target/po/svg.pot`: one entry
  per distinct string of `<title>`, `<desc>` and `<text>` in
  `images/*.svg` (`*.fr.svg` excluded), XML-unescaped, with a reference
  `#: images/<name>.svg`. `docs:po` runs it and concatenates the result
  with mdBook's `messages.pot` (`msgcat`) before the `msgmerge`, so that
  the SVG entries are not made obsolete and go fuzzy when their English
  changes. `merge` uses the same combined template.
- **Generation.** `po.py svg` writes `images/<name>.fr.svg` for each
  English SVG with at least one translated, non-fuzzy string: a copy of
  the English bytes in which the content of each `<title>`, `<desc>` and
  `<text>` is replaced by its translation (XML-escaped), or left in
  English when it has none or a fuzzy one. Done by regular expression on
  the element content, so the rest of the file is byte-identical. A
  variant whose figure no longer has any translation is removed.
  `merge` and `docs:po` run it at the end.
- **Image targets.** In `fr.po`, a translated msgstr whose image targets
  `images/<name>.svg` or `figures/<name>.svg` is rewritten to the
  `.fr.svg` variant when it exists (and back when it no longer does).
  `po.py svg` does it, over msgstr only (for instance with `msgfilter`),
  so a translator or an agent never writes the target by hand.
- **Check.** `po.py check` also fails when a committed variant differs
  from what `po.py svg` would write, and when a translated msgstr links
  an English figure that has a French variant. It already runs in
  `docs:check` and CI.
- **Export.** `po.py export images/<name>.svg out.json` exports the
  untranslated and fuzzy strings of one figure, like an article, so one
  agent translates a figure with the same `merge` flow.
- **Typography.** The SVG entries go through the same `typo()` in
  `merge` and `check`. `<`-delimited spans in `PROTECT` do not occur in
  unescaped SVG text, so the rules apply unchanged.

A string shared between a figure and the book (`Sun`, a table cell) is
one gettext entry with one translation; that is wanted.

When a figure has no French variant the French page shows the English
file, as an untranslated paragraph shows in English.

### Generated figures (`docs/science/figures/`)

`tools/figures` draws each figure in both languages:

- a `Lang` (`En`, `Fr`) passed to each figure's render function; the
  labels (caption, axis descriptions, legend, "Sun") are written in both
  languages in the Rust code, next to each other;
- in French, tick labels take a decimal comma (and U+202F for
  thousands where a tick reaches them), through plotters' label
  formatters;
- `write` writes `<name>.svg` and `<name>.fr.svg`; `--check` compares
  both and names each stale file;
- the `fr.po` image target rewrite above covers `figures/` too.

Keeping these strings in Rust rather than `fr.po` is deliberate: they
are few, and the figure is code already.

### Link targets rule

`docs/science/README.md`, "Translating", says link targets stay intact.
It gains the exception: an image's target points at its `.fr.svg`
variant when one exists, and `po.py` writes it.

### First verification

Before any tooling, check by hand on one entry that mdbook-i18n-helpers
renders a msgstr whose image target differs from its msgid, that
`po.py check` accepts it, and that lychee resolves it in
`target/book/fr`. If the preprocessor refuses it, stop and come back to
the user.

## Delivery

One branch `feat/translated-figures` from `origin/main`, one PR into
`main` with `Closes #1119` if the four hand-written figures and the two
generated ones are done, `Refs #1119` otherwise.

1. Tooling, then one figure of each kind end to end
   (`lagrange-points-jupiter`, `main-sequence`); the user sees the
   French renders (downscaled) before the rest.
2. The three other hand-written figures of translated articles, and
   `giant-radius`.

Documentation in the same PR: `docs/science/README.md` ("Translating",
the SVG part of "Diagrams"), `tools/science-po/README.md`,
`tools/figures/README.md`. Before the PR: `mise run docs:check` (GNU
gettext in the `PATH`) and `mise run test:slow` since `tools/figures`
is a Rust crate.

`fr.po` coordination: tell mapgen1 and mapgen2 before the first mass
change of `fr.po` (the new SVG entries); if a translation batch is in
progress, rebuild `fr.po` from `main` (`docs:po`, then `po.py merge` of
the figure JSONs) rather than merging its text.

## Calls made while writing (check them)

- **Partly translated figure.** A variant exists as soon as one string
  of the figure is translated and not fuzzy; its other strings stay in
  English, as untranslated paragraphs do on a French page. No rule that
  a figure be complete before it is linked.
- **`giant-radius`.** `tools/figures` always writes both languages, so
  `giant-radius.fr.svg` is committed even though `planet-interiors` is
  not translated yet; its alt-text msgstr is empty, so nothing links it
  until that article's batch, whose `merge` then rewrites the target.
  This PR does not translate that paragraph. `Closes #1119` stays
  reachable: the tooling and every figure of translated articles are
  done.
- **What the generator touches.** Only the content between the tags of
  `<title>`, `<desc>` and `<text>`; attributes (`id`,
  `aria-labelledby`), `<style>`, `<defs>` and comments are untouched.
- **Several images in one msgstr, or a msgid shared by two articles
  (`main-sequence`).** The rewrite applies to every image target of the
  msgstr; a shared msgid is one entry, rewritten once.
- **If the first verification fails**, stop and come back to the user;
  no silent fallback to approach A.
- **French that does not fit** in a generated figure is shortened by the
  builder; the user sees the renders at delivery step 1.

## Left to the builder

- The exact `msgcat`/`msgfilter` invocations and where the combined
  template lives under `target/po/`.
- How `Lang` threads through `Figure` (a field per language or a
  render function taking it).
- The tick formatter for log axes in French.
