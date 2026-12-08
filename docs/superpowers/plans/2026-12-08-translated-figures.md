# Translated figures Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** French pages of the science book show French figures: the
hand-written SVGs through `fr.po` and generated variants, the Rust
figures drawn in both languages.

**Architecture:** `tools/science-po/po.py` extracts the text of
`docs/science/images/*.svg` into the template `docs:po` merges, writes
`<name>.fr.svg` from `fr.po`, retargets image links in `fr.po` and checks
both. `tools/figures` renders each figure per `Lang`.

**Tech Stack:** Python 3 standard library, GNU gettext (`msgcat`,
`msgattrib`, `msgfilter`, `msgmerge`), Rust with `plotters`, mise.

**Spec:** `docs/superpowers/specs/2026-12-08-translated-figures-design.md`

## Global Constraints

- Worktree `../map-generator-wt/feat/translated-figures`, branch
  `feat/translated-figures` from `origin/main`.
- Never read `docs/science/po/fr.po` whole: grep it, or go through
  `po.py`.
- Never `Read` a full-resolution image: `sips -Z 800` a PNG copy into the
  scratchpad first.
- GNU gettext comes from `/opt/homebrew/bin`: `export
  PATH=/opt/homebrew/bin:$PATH` before `docs:po`, `docs:check`, `po.py`.
- French rules: French body names, decimal comma, U+202F as thousands
  separator from five digits (`10 000`, `1000` stays), `ua` for AU,
  `Ga`/`Ma` for Gyr/Myr; a source line keeps its references as in
  English.
- `po.py` stays standard library only.
- Commits: `git add` file by file, Conventional Commits, the session's
  attribution lines.
- Before the first commit that changes `fr.po`, the main session warns
  mapgen1 and mapgen2 (SendMessage).

## Review Focus

- A fuzzy SVG string (its English changed) must show English in the
  variant, not the stale French: test in Task 2.
- A string used in two figures, or also in the book, is one template
  entry: test in Task 1.
- A figure whose last translation goes away loses its variant, and its
  `fr.po` target goes back to English: test in Task 2.
- `&`, `<` and `>` in a French string are escaped in the variant: test
  in Task 2.
- Running `mise run docs:po` twice changes nothing the second time:
  check in Task 4.

---

### Task 0: Check that a retargeted image renders

No code, no commit. Proves the spec's first verification.

- [ ] **Step 1:** Copy `docs/science/images/lagrange-points-jupiter.svg`
  to `lagrange-points-jupiter.fr.svg`, change its `Sun` label to
  `Soleil`.
- [ ] **Step 2:** In `fr.po`, change the msgstr target of that image
  (grep `lagrange-points-jupiter.svg`, the msgstr line, about line 6778)
  to `images/lagrange-points-jupiter.fr.svg`.
- [ ] **Step 3:** Run `mise run docs:check`. Expected: passes, and
  `grep -c 'lagrange-points-jupiter.fr.svg' target/book/fr/lagrange-points.html`
  prints 1, `target/book/lagrange-points.html` still links the English.
- [ ] **Step 4:** `git checkout docs/science/po/fr.po` and delete the
  copy. If Step 3 failed, stop and report to the user.

### Task 1: Extract the SVG text into the template

**Files:**

- Modify: `tools/science-po/po.py`
- Modify: `mise.toml` (`docs:po`)
- Modify: `docs/science/po/fr.po` (by `docs:po` only)

**Interfaces:**

- Produces: `IMAGES = "docs/science/images"`;
  `svg_strings(svg: str) -> list[str]` (the unescaped, non-empty
  contents of `<title>`, `<desc>`, `<text>`, in document order, repeats
  kept); `svg_pot(out: str, images: str = IMAGES) -> None` writing a POT whose entries carry
  `#: images/<name>.svg` references, one entry per distinct string with
  every reference; command `po.py svg-pot <out>`.
- The element regex, shared with Task 2:
  `SVG_TEXT = re.compile(r"(<(title|desc|text)\b[^>]*>)([^<]*)(</\2>)")`.

- [ ] **Step 1: Add the failing asserts to `test()`**

```python
sample = ('<svg><title id="t">A &amp; B</title><style>.t{x:1}</style>'
          '<text class="t" x="1">Sun</text><text x="2"></text><desc>Sun</desc></svg>')
assert svg_strings(sample) == ["A & B", "Sun", "Sun"]
```

and a check that `svg_pot` on a temporary directory holding two SVGs
that both contain `Sun` writes one `msgid "Sun"` whose reference line
names both files (through its `images` parameter).

- [ ] **Step 2:** `python3 tools/science-po/po.py test`. Expected: fails
  with `NameError: svg_strings`.
- [ ] **Step 3:** Implement `svg_strings` (`html.unescape`) and
  `svg_pot` (skip `*.fr.svg`; write with `quote()`; a header entry with
  the UTF-8 charset like `merge` does). Wire `svg-pot <out>` in
  `__main__` and the docstring.
- [ ] **Step 4:** `po.py test`. Expected: `ok`.
- [ ] **Step 5:** In `docs:po`, after the `mdbook build`, run
  `python3 tools/science-po/po.py svg-pot target/po/svg.pot` and
  `msgcat --use-first -o target/po/messages.pot target/po/messages.pot target/po/svg.pot`,
  then the existing `msgmerge`. `merge()` keeps reading `POT`.
- [ ] **Step 6:** `mise run docs:po`. Expected: `git diff --stat` shows
  only `fr.po`; `grep -c '#: images/' docs/science/po/fr.po` is about
  the 445 distinct SVG strings (504 in all, measured on `main`; a string
  already in the book shares its entry), and
  `grep -c '^#~' docs/science/po/fr.po` did not grow.
- [ ] **Step 7:** Main session warns mapgen1 and mapgen2 that `fr.po`
  gains the SVG entries, then commit `po.py`, `mise.toml`, `fr.po`:
  `feat(science-po): extract the text of the book's SVGs into fr.po`.

### Task 2: Write the French variants and retarget the images

**Files:**

- Modify: `tools/science-po/po.py`, `mise.toml` (`docs:po`),
  `tools/science-po/README.md`, `docs/science/README.md`

**Interfaces:**

- Consumes: `SVG_TEXT`, `svg_strings`, `IMAGES`, `parse`, `run`, `PO`.
- Produces:
  - `translations() -> dict[str, str]`: translated, non-fuzzy entries of
    `fr.po` (`msgattrib --translated --no-fuzzy --no-wrap`).
  - `fr_svg(svg: str, tr: dict[str, str]) -> tuple[str, int]`: the
    English bytes with each element content replaced by its translation
    (`html.escape(..., quote=False)`), or kept; the count of replaced
    strings. Strings whose translation equals the key do not count.
  - `variants(tr, images: str = IMAGES) -> dict[str, str | None]`: for
    each English SVG of `images`, path of its `.fr.svg` to its fresh content, `None` when
    it has no translated string.
  - `retarget(msgstr: str, have: set[str]) -> str`: rewrites
    `](images/<n>.svg)` and `](figures/<n>.svg)` to `.fr.svg` when
    `"<dir>/<n>"` is in `have`, and `.fr.svg` back to `.svg` when it is
    not.
  - command `po.py svg`: writes or removes the variants, then retargets
    `fr.po`: when any translated msgstr would change, one
    `msgfilter -i PO -o PO sed -E <expressions>` pass with one
    expression per changed target; nothing runs when none would.
    `have` is every `*.fr.svg` under `docs/science/images` and
    `docs/science/figures`.

- [ ] **Step 1: Add the failing asserts to `test()`**

```python
out, n = fr_svg(sample, {"Sun": "Soleil", "A & B": "A & B <fr>"})
assert n == 3 and 'id="t"' in out and ".t{x:1}" in out
assert "<title id=\"t\">A &amp; B &lt;fr&gt;</title>" in out and out.count("Soleil") == 2
assert fr_svg(sample, {}) == (sample, 0)
assert fr_svg(sample, {"Sun": "Sun"})[1] == 0
have = {"images/a", "figures/b"}
assert retarget("![x](images/a.svg) ![y](figures/b.svg) [z](c.md)", have) == (
    "![x](images/a.fr.svg) ![y](figures/b.fr.svg) [z](c.md)")
assert retarget("![x](images/a.fr.svg)", set()) == "![x](images/a.svg)"
```

Fuzzy entries are kept out by `translations()` itself; pin it with a
`parse`-level test on a two-entry PO where the fuzzy one must be absent
(factor the filter so it can run on a string).

- [ ] **Step 2:** `po.py test`. Expected: fails with `NameError`.
- [ ] **Step 3:** Implement the functions and the `svg` command.
- [ ] **Step 4:** `po.py test`. Expected: `ok`.
- [ ] **Step 5:** Extend `check()`: after the typography, report each
  variant that is missing, stale or extra compared with `variants()`,
  and each translated msgstr where `retarget(v, have) != v`; message
  `run python3 tools/science-po/po.py svg`; exit 1 on any.
- [ ] **Step 6:** `merge()` ends by running the `svg` command; `docs:po`
  ends with `python3 tools/science-po/po.py svg`.
- [ ] **Step 7:** `po.py svg && po.py check`. Expected: no variant
  written yet (no SVG string translated), `check` passes, `fr.po`
  unchanged except where `figures/*.fr.svg` exist (none yet).
- [ ] **Step 8: Docs.** `tools/science-po/README.md`: `svg-pot`, `svg`,
  `export images/<name>.svg out.json` for one figure, what `check` adds,
  that variants are written, never edited. `docs/science/README.md`:
  in "Translating", a bullet that a figure's text is translated in
  `fr.po` like a paragraph, its French variant is written by `po.py`,
  and the exception to "link targets intact": an image targets its
  `.fr.svg` once it exists, `po.py` writes it; in "Diagrams", the SVG
  bullets add: text only in `<title>`, `<desc>`, `<text>` (no
  `<tspan>`), leave room for longer French labels, never edit a
  `.fr.svg`.
- [ ] **Step 9:** `mise run md:lint`, then commit:
  `feat(science-po): write French variants of the book's SVGs`.

### Task 3: Draw the generated figures in both languages

**Files:**

- Modify: `tools/figures/src/lib.rs`, `stars.rs`, `giants.rs`,
  `src/main.rs`, `tests/cli.rs`, `tools/figures/README.md`
- Create: `docs/science/figures/main-sequence.fr.svg`,
  `giant-radius.fr.svg` (generated)

**Interfaces:**

- Produces in `lib.rs`:
  - `pub enum Lang { En, Fr }` with `pub const ALL: [Lang; 2]`,
    `pub fn suffix(self) -> &'static str` (`""`, `".fr"`),
    `pub(crate) fn pick(self, en: &'static str, fr: &'static str) -> &'static str`,
    `pub(crate) fn tick(self, value: f64) -> String`.
  - `Figure.render: fn(Lang) -> Result<String, FigureError>`.
  - `stale` and `write` return `Vec<String>` of file names
    (`main-sequence.svg`, `main-sequence.fr.svg`); `main.rs` prints
    them under the directory.
- The two local `tick` functions go; both files use `lang.tick` for x
  and y labels (`giant-radius` gains a y formatter).

- [ ] **Step 1: Failing tests** in `lib.rs`:

```rust
#[test]
fn french_ticks_take_a_decimal_comma_and_group_five_digits() {
    assert_eq!(Lang::Fr.tick(0.1), "0,1");
    assert_eq!(Lang::Fr.tick(1000.0), "1000");
    assert_eq!(Lang::Fr.tick(10000.0), "10\u{202f}000");
    assert_eq!(Lang::En.tick(10000.0), "10000");
    assert_eq!(Lang::En.tick(0.1), "0.1");
}
```

and in `stars.rs`/`giants.rs` tests: the French render contains
`Soleil` (resp. `Saturne`), no `NaN`, not `Sun` (resp. `Saturn`
outside `Saturne`). Update `stale`/`write` tests in `lib.rs` and
`tests/cli.rs` for two files per figure.

- [ ] **Step 2:** `cargo test -p figures`. Expected: compile errors.
- [ ] **Step 3:** Implement. French copy:
  - main-sequence: captions `Luminosité, séquence principale`,
    `Rayon, séquence principale`; axes `masse M / M☉`,
    `luminosité L / L☉`, `rayon R / R☉`; legend `ZAMS`,
    `mi-vie (10 Ga sous 0,84 M☉)`, `Soleil`.
  - giant-radius: caption `Rayon des planètes géantes à 4,5 Ga, 5,2 ua`;
    axes `masse M / M_Jup`, `rayon à 1 bar R / R_Jup`; legend
    `noyau {core} M⊕` (core through `lang.tick`), `Jupiter`, `Saturne`.
  - English output stays byte-identical: `git diff` on the two English
    SVGs after Step 5 is empty.
- [ ] **Step 4:** `cargo test -p figures && mise run lint`. Expected:
  pass.
- [ ] **Step 5:** `mise run docs:figures`, then `po.py svg`. Expected:
  two `.fr.svg` written; `fr.po` image target of `main-sequence` now
  `.fr.svg`, `giant-radius` unchanged (its msgstr is empty).
- [ ] **Step 6:** Render both French SVGs to PNG
  (`qlmanage -t -s 900 -o $SCRATCH <svg>`: no `rsvg-convert` here),
  `sips -Z 800`,
  look: no label overflow. Shorten the French if one overflows.
- [ ] **Step 7: Docs.** `tools/figures/README.md`: each figure is
  drawn per `Lang` into `<name>.svg` and `<name>.fr.svg`, labels in
  both languages with `lang.pick`, ticks with `lang.tick`; `--check`
  covers both; "Adding a figure" step 1 takes `Lang`.
- [ ] **Step 8:** Commit code, README, both `.fr.svg`, `fr.po`:
  `feat(figures): draw the book's figures in French too`.

### Task 4: Lagrange figure end to end, then show the user

**Files:** `docs/science/po/fr.po`,
`docs/science/images/lagrange-points-jupiter.fr.svg` (generated).

- [ ] **Step 1:** `po.py export images/lagrange-points-jupiter.svg
  $SCRATCH/lagrange.json`; fill it (an agent, sonnet, with the article
  and the rules: Global Constraints).
- [ ] **Step 2:** `po.py merge $SCRATCH/lagrange.json`. Expected: the
  variant written, the article's image target retargeted.
- [ ] **Step 3:** `mise run docs:po` twice. Expected: the second run
  leaves `git status` unchanged.
- [ ] **Step 4:** `mise run docs:check`. Expected: pass.
- [ ] **Step 5:** Render `lagrange-points-jupiter.fr.svg` and
  `main-sequence.fr.svg` to PNG, `sips -Z 800`, send to the user
  (SendUserFile) or have `viewer-visual-check` look at
  `target/book/fr/lagrange-points.html`. Wait for the user's go.
- [ ] **Step 6:** Commit `fr.po` and the variant:
  `docs(science): translate the Lagrange points figure`.

### Task 5: The other figures of translated articles

- [ ] **Step 1:** Same as Task 4 Steps 1 to 4 for
  `eccentric-orbits-ellipse`, `moon-shapes-sizes`, `ring-moons-saturn`
  (one JSON each, one agent each, one `merge` call).
- [ ] **Step 2:** Render the three variants, `sips -Z 800`, check for
  overflow; shorten where needed.
- [ ] **Step 3:** Commit: `docs(science): translate the figures of the
  orbits, moons and rings articles`.

### Task 6: Before the PR

- [ ] **Step 1:** `mise run docs:check` and `mise run test:slow`.
  Expected: pass.
- [ ] **Step 2:** `branch-reviewer` on the branch with the spec and this
  plan.
- [ ] **Step 3:** `pr-shepherd`: PR into `main`, `Closes #1119`. Ask the
  user before merging.
