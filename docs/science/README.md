# The science behind the app

One article per question a reader asks while looking at the app: why
something looks the way it does, and how the app computes it. Each article
explains the science first, with its equations and sources, then shows how
the app turns it into a calculation and where it simplifies.

The studies in the [Wiki](https://github.com/cyboooooorg/map-generator/wiki) are where the app's
rules were decided. These articles explain one topic each to a reader who
wants to understand it, and link back to those studies.

## Topics

### Star view

- [What does a G-type star mean?](star-types.md)
- [Is a star's light a black body?](stellar-spectra.md)
- [What is inside a star?](star-structure.md)
- [What is the habitable zone?](habitable-zone.md)
- [How do asteroid belts form?](asteroid-belts.md)
- [What are Lagrange points and trojans?](lagrange-points.md)
- [Why are giant planets far from their star, and what is a hot
  Jupiter?](giant-planet-placement.md)
- [How close can two planets orbit?](planet-spacing.md)
- [What does an eccentric orbit change?](eccentric-orbits.md)
- [What does a random planetary system look
  like?](system-architectures.md)
- [Why do some stars have spots, and how fast do they
  turn?](star-activity.md)
- [At which dates of a star's life is a planet
  computed?](keyframes.md)

### Planet view: the body and its moons

- [Why does a world always show the same face to its
  host?](tidal-locking.md)
- [Why are ring moons so small?](ring-moons.md)
- [How far can rings reach?](ring-extent.md)
- [How many moons can a planet keep, and how large?](how-many-moons.md)
- [Why are small moons shaped like potatoes?](moon-shapes.md)
- [Why do gas giants have bands?](gas-giant-bands.md)
- [What are planets made of, and how big does that make
  them?](planet-interiors.md)

### Planet view: the surface

- [What decides whether a world has an atmosphere?](atmospheres.md)
- [Planet atmospheres, climate and surface (part 2)](planet-atmospheres.md)
- [How does axial tilt make climate zones and
  seasons?](axial-tilt-climate.md)
- [Why is one side of a mountain range dry?](rain-shadows.md)
- [Why is one side of an ocean warmer than the other?](ocean-currents.md)
- [What climate class is it, on a year that is not Earth's?](climate-classes.md)
- [What covers the ground: rock, soil, ice, snow or
  plants?](surface-layers.md)
- [Which biome is it: forest, steppe, ice sheet or hydrocarbon
  sea?](biomes.md)
- [How do impact craters form and fade?](impact-craters.md)
- [Do all rocky planets have plate tectonics?](plate-tectonics.md)
- [Why are mountains lower on heavier planets?](mountains-and-gravity.md)
- [How tall do volcanoes grow, and how many are
  there?](volcanoes.md)
- [What colour would plants be under another star?](plant-colours.md)
- [How does a planet's air set its outgoing heat and its
  albedo?](radiative-transfer.md)
- [Which gases does the infrared column still
  miss?](longwave-absorbers.md)
- [How much ozone does an oxygen air hold, and what light does it
  take?](ozone.md)
- [How much methane and nitrous oxide does life keep in the
  air?](life-gases.md)
- [Can a nitrogen world be frozen or melted under the same
  light?](nitrogen-phases.md)

## The site

The articles are published at
<https://cyboooooorg.github.io/map-generator/>, built with mdBook and
deployed to GitHub Pages by `.github/workflows/pages.yml` on every push
to `main`.

- `mise run docs:build` builds the book into `target/book`, and its French
  translation into `target/book/fr`.
- `mise run docs:check` is what the `docs` CI job runs: every figure up to
  date, every page listed in `SUMMARY.md`, the French typography right,
  the book builds, its links resolve. It needs GNU gettext.
- Figures are drawn by code, not by hand: `mise run docs:figures`
  regenerates `figures/*.svg` (see the
  [figures README](https://github.com/cyboooooorg/map-generator/blob/main/tools/figures/README.md)).
  They are committed, and CI fails on a stale one.

## Translating

The French book is built from the same sources, at
<https://cyboooooorg.github.io/map-generator/fr/>. English stays the
source: `po/fr.po` holds the French of each paragraph, title and table
cell, with gettext and
[mdbook-i18n-helpers](https://github.com/google/mdbook-i18n-helpers).

- `mise run docs:po` extracts the English text and merges it into
  `po/fr.po`. It needs GNU gettext (`brew install gettext`). Run it after
  changing an article, then fill the empty and fuzzy entries, by hand,
  with a PO editor such as Poedit, or article by article through a JSON
  file with [`tools/science-po`](https://github.com/cyboooooorg/map-generator/blob/main/tools/science-po/README.md).
- A paragraph with no French yet, or whose English changed since it was
  translated (a fuzzy entry), shows in English: the French book can lag
  behind the English one.
- Leave equations, code (comments included) and link targets as they are;
  translate the words around them and the link texts. Two exceptions: a
  unit written in an equation takes its French spelling (`\text{UA}`,
  `\text{Ga}`), its numbers keeping their decimal point; and an
  image whose figure has a French variant (`<name>.fr.svg`) points at it;
  `tools/science-po` rewrites that target for you. A link to another
  article takes that article's French title; an interface label quoted in
  the text takes the app's French string (`web/src/lib/i18n/fr.ts`).
- A `mermaid` diagram is not code: translate the text of its boxes and
  arrows, and keep its syntax, node names and line breaks (`<br/>`).
- Leave bibliographic references as in English; translate only the words
  around them.
- Follow French typography: `’` rather than `'`, a no-break space (U+00A0)
  before `: ; ? !` and inside `« »`, a decimal comma in the text (not in
  equations or code). `tools/science-po` fixes the first two for you.
- End a heading's French with its English anchor, `Dans l'application
  {#in-the-app}`, so that links to it and the EN / FR switch land on the
  same section in both languages. A heading whose text is also a table
  cell or a part title of `SUMMARY.md` cannot take one (`docs:build`
  fails on the braces): give one of them other words.
- The EN / FR link at the top right of every page switches to the same
  page in the other language.
- The text drawn in a figure is translated too. For a hand-written SVG of
  `images/`, its `<title>`, `<desc>` and `<text>` are entries of
  `po/fr.po` like paragraphs (referenced `images/<name>.svg`), and
  `tools/science-po` writes `images/<name>.fr.svg` from them: never edit
  a `.fr.svg` by hand. A string with no French yet, or a fuzzy one, stays
  in English in the variant. The figures of `figures/` are drawn in both
  languages by `tools/figures`. Same rules as the text: French names of
  bodies, decimal comma, `UA`, `Ga`; a source line keeps its references
  as in English.

## Writing an article

### File and title

- One file per topic: `docs/science/<topic>.md`, in kebab case
  (`ring-moons.md`). Images go in `docs/science/images/`, named after the
  topic (`ring-moons-saturn.svg`).
- The title is the reader's question, as they would ask it ("Why are ring
  moons so small?").
- Add the article to the topics above, under the view where the question
  comes up.
- Write in English, like the rest of the repository's documentation. The
  French comes from `po/fr.po` (see [Translating](#translating)).

### Outline

Every article has these sections, in this order:

1. **Title and "Seen from"**: the question, then one line saying where in
   the app the reader meets it (the view, the card, the panel).
2. **Short answer**: three to five sentences for the reader who only wants
   the gist. No equations.
3. **The science**: what the theories say, in subsections. Each equation is
   followed by:
   - **In words**: what it says, without symbols.
   - **Orders of magnitude**: real numbers from a known body (Saturn, the
     Moon, the Sun) that the reader can picture.

   End with **What we do not know** when the topic is debated or uncertain.
4. **In the app**:
   - **What you see**: where the topic shows in the app and what it looks
     like.
   - **How it computes them**: the formula the app keeps, its steps, an
     excerpt of the code (trimmed, with comments) and links to the source
     files.
   - **Where it departs from the science**: each simplification, what it
     changes, and when it would show. Say it plainly: this section is what
     makes the article honest.

   A part that still describes only the legacy app (`legacy-final`) says
   so in an italic banner at its head (*Legacy only: …*), naming what the
   rewrite has instead, or the track that will port it.
5. **Sources**: a numbered list.
6. **See also**: the study in the Wiki, related articles, the spec.

### Equations

- Display equations go between `$$` lines, which GitHub and the
  published site both render:

  ```markdown
  $$
  r_H = a\left(\frac{m}{3M}\right)^{1/3}
  $$
  ```

- Two constraints keep GitHub rendering them, and `mise run docs:check`
  enforces both. A line of the equation never starts with `- ` or `+ `
  (GitHub reads it as a list item and the block is lost): end the previous
  line with the operator. A block never sits in a list item: inside one,
  write the formula on a single line, `$$...$$`.
- Inline symbols go between dollar signs: `$\rho_p$`.
- Define every symbol in the sentence before the equation.

### Diagrams

Add a diagram whenever a picture explains faster than a paragraph.

- **Mermaid** (a fenced `mermaid` block) for a process, a sequence of steps
  or a cause and its effects.
- **SVG** in `docs/science/images/` for geometry: distances, orbits, sizes.
  - Draw it to scale when you can, and say what is and is not to scale.
  - Give it an opaque background and light text, so it reads in GitHub's
    light and dark themes alike.
  - Give it a `<title>` and a `<desc>` that say what it shows, and alt text
    in the Markdown image.
  - Put the sources of its numbers in a footer line inside the image.
  - Put text only in `<title>`, `<desc>` and plain `<text>` elements (no
    `<tspan>`): that is what the French variant translates. Leave room
    for labels about a third longer in French. After changing its text,
    run `mise run docs:po`: the changed strings go fuzzy in `po/fr.po` and
    the French variant shows them in English until they are translated
    again.
- Check the rendering before committing (open the SVG in a browser).

### Sources

- Cite a source for every number and every claim in **The science**, in
  the text as "Author et al. year", with the full reference in **Sources**.
- Prefer peer-reviewed papers and textbooks. Link each paper by its DOI,
  and add its arXiv preprint when it has one. Agency data (NASA, ESA) is
  fine for measured values.
- Wikipedia may lead you to the sources but is never cited as one.
- Quote a paper only with its exact words, in quotation marks.
- Check each number against the paper itself, not a press release. When
  you could not, say so or leave the number out.

### Code excerpts

- Trim the excerpt to the lines that carry the idea, keep the source's
  names, and say which file it comes from.
- Link source files with absolute GitHub `blob/main` URLs
  (`https://github.com/cyboooooorg/map-generator/blob/main/crates/science/src/orbit.rs`),
  not relative paths, which leave the book, and not line numbers, which
  drift.
- When the code changes the behaviour an article describes, update the
  article in the same change.
