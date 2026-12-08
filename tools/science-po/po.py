#!/usr/bin/env python3
"""Fill docs/science/po/fr.po article by article, through JSON files.

Run from the repository root, after `mise run docs:po` (needs GNU gettext):

    python3 tools/science-po/po.py export star-structure.md todo.json
    # fill the values of todo.json with the French, by hand or with an agent
    python3 tools/science-po/po.py merge todo.json [more.json ...]
    python3 tools/science-po/po.py check
    python3 tools/science-po/po.py test
    python3 tools/science-po/po.py svg  # write images/*.fr.svg, point fr.po at them
    python3 tools/science-po/po.py svg-pot target/po/svg.pot  # run by docs:po

See tools/science-po/README.md.
"""
import glob
import html
import json
import os
import re
import subprocess
import sys
import tempfile

PO = "docs/science/po/fr.po"
POT = "target/po/messages.pot"  # written by `mise run docs:po`
IMAGES = "docs/science/images"  # hand-written SVGs; their French variants are <name>.fr.svg

# The translatable text of a hand-written SVG: plain content of these elements.
SVG_TEXT = re.compile(r"(<(title|desc|text)\b[^>]*>)([^<]*)(</\2>)")


def unquote(s):
    # PO string escapes are a subset of JSON's.
    return json.loads('"' + s.replace("\t", "\\t") + '"')


def quote(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n").replace("\t", "\\t") + '"'


def parse(text):
    """(msgid, msgstr) pairs of a PO file written with --no-wrap; skips the header."""
    out, cur, key = [], {}, None

    def flush():
        if cur.get("msgid") and "msgstr" in cur:
            out.append((cur["msgid"], cur["msgstr"]))

    for line in text.splitlines():
        m = re.match(r'^(msgid|msgstr) "(.*)"$', line)
        if m:
            key = m.group(1)
            cur[key] = unquote(m.group(2))
        elif line.startswith('"') and key:
            cur[key] += unquote(line[1:-1])
        elif not line.strip():
            flush()
            cur, key = {}, None
        else:
            key = None
    flush()
    return out


def run(*cmd, inp=None):
    # stderr is not captured, so that a gettext failure shows its reason.
    return subprocess.run(cmd, input=inp, stdout=subprocess.PIPE, text=True, check=True).stdout


# Left alone by the typography: code, math, link targets, HTML tags, {#anchors}, URLs.
PROTECT = re.compile(
    r"(```.*?```|`[^`]*`|\$\$.*?\$\$|\$[^$]*\$|\]\([^)]*\)|<[A-Za-z/!][^>]*>|\{#[^}]*\}|https?://\S+)", re.S
)


def typo(s):
    """French typography: ’ for ', U+00A0 before : ; ? ! and inside « »."""
    parts = PROTECT.split(s)
    for i in range(0, len(parts), 2):
        t = parts[i]
        t = re.sub(r"(?<=\w)'(?=\w)", "’", t)
        t = re.sub(r" ([;:?!])", "\u00a0\\1", t)
        t = re.sub(r"[ \u00a0\u202f]?»", "\u00a0»", t)
        t = re.sub(r"«[ \u00a0\u202f]?", "«\u00a0", t)
        parts[i] = t
    return "".join(parts)


def svg_strings(svg):
    """The non-empty texts of <title>, <desc> and <text>, unescaped, in order."""
    return [html.unescape(m.group(3)) for m in SVG_TEXT.finditer(svg) if m.group(3)]


def english_svgs(images=IMAGES):
    return sorted(p for p in glob.glob(os.path.join(images, "*.svg")) if not p.endswith(".fr.svg"))


def svg_pot(out, images=IMAGES):
    """Write a template of the SVGs' strings, referenced as images/<name>.svg."""
    refs = {}
    for path in english_svgs(images):
        for s in svg_strings(open(path).read()):
            refs.setdefault(s, []).append("images/" + os.path.basename(path))
    entries = ['msgid ""\nmsgstr "Content-Type: text/plain; charset=UTF-8\\n"\n']
    for s, files in refs.items():
        entries.append(f"#: {' '.join(dict.fromkeys(files))}\nmsgid {quote(s)}\nmsgstr \"\"\n")
    with open(out, "w") as f:
        f.write("\n".join(entries))


def translations(po_text=None):
    """msgid -> msgstr of the translated entries; fuzzy ones are left out."""
    args = ("msgattrib", "--translated", "--no-fuzzy", "--no-obsolete", "--no-wrap")
    text = run(*args, inp=po_text) if po_text is not None else run(*args, PO)
    return dict(parse(text))


def fr_svg(svg, tr):
    """The SVG with each text translated where `tr` has it; and how many were."""
    count = 0

    def sub(m):
        nonlocal count
        key = html.unescape(m.group(3))
        fr = tr.get(key) if key else None
        if fr:  # a heading's French ends with its {#anchor}, which a figure must not show
            fr = re.sub(r"\s*\{#[^}]*\}$", "", fr)
        if not fr or fr == key:
            return m.group(0)
        count += 1
        return m.group(1) + html.escape(fr, quote=False) + m.group(4)

    return SVG_TEXT.sub(sub, svg), count


def variants(tr, images=IMAGES):
    """Path of each French variant -> its content, or None where it should not exist."""
    out = {p: None for p in glob.glob(os.path.join(images, "*.fr.svg"))}
    for path in english_svgs(images):
        text, n = fr_svg(open(path).read(), tr)
        out[path[: -len(".svg")] + ".fr.svg"] = text if n else None
    return out


IMAGE_TARGET = re.compile(r"\]\(((?:images|figures)/[\w-]+?)(\.fr)?\.svg\)")


def retarget(msgstr, have):
    """Point each image at its French variant when it exists, else at the English file."""
    return IMAGE_TARGET.sub(lambda m: f"]({m.group(1)}{'.fr' if m.group(1) in have else ''}.svg)", msgstr)


def have_variants(expected):
    """images/<name> of each variant `expected` (from `variants`) keeps, and
    figures/<name> of each variant tools/figures wrote."""
    stem = lambda p: os.path.basename(p)[: -len(".fr.svg")]
    return {f"images/{stem(p)}" for p, t in expected.items() if t} | {
        f"figures/{stem(p)}" for p in glob.glob("docs/science/figures/*.fr.svg")
    }


def wrong_targets(have, po=PO):
    """(old, new) image targets to rewrite in the msgstrs of `po`."""
    pairs = set()
    for _, v in parse(run("msgattrib", "--translated", "--no-obsolete", "--no-wrap", po)):
        for m in IMAGE_TARGET.finditer(v):
            new = retarget(m.group(0), have)
            if new != m.group(0):
                pairs.add((m.group(0), new))
    return sorted(pairs)


def svg():
    """Write the French variants of the SVGs from fr.po, then point fr.po's images at them."""
    expected = variants(translations())
    for path, text in expected.items():
        on_disk = open(path).read() if os.path.exists(path) else None
        if text is None and on_disk is not None:
            os.remove(path)
            print(f"removed {path}")
        elif text is not None and text != on_disk:
            with open(path, "w") as f:
                f.write(text)
            print(f"wrote {path}")
    n = rewrite_targets(have_variants(expected))
    if n:
        print(f"{n} image targets rewritten in {PO}")


def rewrite_targets(have, po=PO):
    """Point the images of `po`'s msgstrs at their variants in `have`; how many targets changed."""
    pairs = wrong_targets(have, po)
    if pairs:  # msgfilter runs sed once per message: only when something changes
        esc = lambda t: re.sub(r"([][.()*+?^$|{}\\])", r"\\\1", t)  # an ERE literal
        script = [a for old, new in pairs for a in ("-e", f"s#{esc(old)}#{new}#g")]
        run("msgfilter", "-i", po, "-o", po, "sed", "-E", *script)
    return len(pairs)


def export(article, out):
    # mdBook names README.md index.md in the references.
    text = run("msggrep", "-N", "index.md" if article == "README.md" else article, PO)
    ids = []
    for which in ("--untranslated", "--only-fuzzy"):  # fuzzy: the English changed since
        ids += [i for i, _ in parse(run("msgattrib", which, "--no-wrap", "--no-obsolete", inp=text))]
    with open(out, "w") as f:
        json.dump({i: "" for i in ids}, f, ensure_ascii=False, indent=1)
    print(f"{len(ids)} entries to translate in {out}")


def merge(files):
    """Fill the empty and fuzzy entries of fr.po; other translated entries are kept."""
    entries = ['msgid ""\nmsgstr "Content-Type: text/plain; charset=UTF-8\\n"\n']
    found = {}  # a key shared by several articles (a table cell) goes in once: msgattrib rejects duplicates
    for path in files:
        with open(path) as f:
            for k, v in json.load(f).items():
                if v.strip():
                    found.setdefault(k, v)
    for k, v in found.items():
        entries.append(f"msgid {quote(k)}\nmsgstr {quote(v if v == k else typo(v))}\n")
    with tempfile.NamedTemporaryFile("w", suffix=".po") as comp:
        comp.write("\n".join(entries))
        comp.flush()
        # Empty the fuzzy entries given, so that the compendium fills them.
        run("msgattrib", "--clear-fuzzy", "--empty", "--only-file", comp.name, "-o", PO, PO)
        run("msgmerge", "--quiet", "--no-fuzzy-matching", "-C", comp.name, "-o", PO, PO, POT)
    print(f"{len(entries) - 1} translations merged")
    svg()


def check():
    """List translated entries whose typography is off; exit 1 if any."""
    bad = 0
    for k, v in parse(run("msgattrib", "--translated", "--no-wrap", PO)):
        if k != v and typo(v) != v:  # msgstr == msgid: a reference, left as in English
            bad += 1
            print(repr(v[:100]))
    print(f"{bad} entries with typography to fix")
    expected = variants(translations())
    for path, text in expected.items():
        on_disk = open(path).read() if os.path.exists(path) else None
        if text != on_disk:
            bad += 1
            print(f"{path} is {'extra' if text is None else 'missing' if on_disk is None else 'stale'}")
    for old, new in wrong_targets(have_variants(expected)):
        bad += 1
        print(f"fr.po links {old[2:-1]} instead of {new[2:-1]}")
    if bad:
        print("figures: run mise run docs:po (it extracts the SVG text, then runs po.py svg)")
    sys.exit(1 if bad else 0)


def test():
    assert typo("l'on dit : « oui » ? `a'b` $x:y$ [l'x](a.md#b'c)") == (
        "l’on dit\u00a0: «\u00a0oui\u00a0»\u00a0? `a'b` $x:y$ [l’x](a.md#b'c)"
    )
    assert typo("doi:10.1/x https://a.b/c'd") == "doi:10.1/x https://a.b/c'd"
    assert typo("«\u00a0a\u00a0» b\u00a0?") == "«\u00a0a\u00a0» b\u00a0?"
    assert typo("Titre {#it's}") == "Titre {#it's}"
    # A bare < or > in figure text is not a tag (#1125); real tags stay protected.
    assert typo("M < 0,5 : naine ; > 2") == "M < 0,5 : naine ; > 2"
    assert typo("<span class='a:b'>l'x</span> <!-- c'd -->") == "<span class='a:b'>l’x</span> <!-- c'd -->"
    po ='msgid ""\nmsgstr "h"\n\nmsgid "a \\"b\\"\\n"\n"c"\nmsgstr "x"\n\n#, fuzzy\nmsgid "d"\nmsgstr ""\n'
    assert parse(po) == [('a "b"\nc', "x"), ("d", "")]
    assert unquote(quote('a"\\\n\tb')[1:-1]) == 'a"\\\n\tb'
    sample = (
        '<svg><title id="t">A &amp; B</title><style>.t{x:1}</style>'
        '<text class="t" x="1">Sun</text><text x="2"></text><desc>Sun</desc></svg>'
    )
    assert svg_strings(sample) == ["A & B", "Sun", "Sun"]
    with tempfile.TemporaryDirectory() as d:
        for name in ("a", "b", "b.fr"):
            with open(os.path.join(d, name + ".svg"), "w") as f:
                f.write(sample)
        svg_pot(os.path.join(d, "out.pot"), d)
        pot = open(os.path.join(d, "out.pot")).read()
        assert pot.count('msgid "Sun"') == 1 and "#: images/a.svg images/b.svg\n" in pot
        assert "b.fr.svg" not in pot and ("A & B", "") in parse(pot)
    out, n = fr_svg(sample, {"Sun": "Soleil", "A & B": "A & B <fr>"})
    assert n == 3 and 'id="t"' in out and ".t{x:1}" in out
    assert '<title id="t">A &amp; B &lt;fr&gt;</title>' in out and out.count("Soleil") == 2
    assert fr_svg(sample, {}) == (sample, 0)
    assert fr_svg(sample, {"Sun": "Sun"})[1] == 0
    # A label equal to a heading's English takes the French without its anchor (#1124).
    assert "<text class=\"t\" x=\"1\">Soleil</text>" in fr_svg(sample, {"Sun": "Soleil {#sun}"})[0]
    head = 'msgid ""\nmsgstr "Content-Type: text/plain; charset=UTF-8\\n"\n\n'
    assert translations(head + 'msgid "a"\nmsgstr "b"\n\n#, fuzzy\nmsgid "c"\nmsgstr "d"\n\nmsgid "e"\nmsgstr ""\n') == {"a": "b"}
    have = {"images/a", "figures/b"}
    assert retarget("![x](images/a.svg) ![y](figures/b.svg) [z](c.md) ![w](images/c.svg)", have) == (
        "![x](images/a.fr.svg) ![y](figures/b.fr.svg) [z](c.md) ![w](images/c.svg)"
    )
    assert retarget("![x](images/a.fr.svg)", set()) == "![x](images/a.svg)"
    with tempfile.TemporaryDirectory() as d:
        for name, text in (("a", sample), ("b", "<svg><text>Moon</text></svg>"), ("c.fr", "old")):
            with open(os.path.join(d, name + ".svg"), "w") as f:
                f.write(text)
        v = variants({"Sun": "Soleil"}, d)
        assert v[os.path.join(d, "a.fr.svg")].count("Soleil") == 2
        assert v[os.path.join(d, "b.fr.svg")] is None and v[os.path.join(d, "c.fr.svg")] is None
    with tempfile.TemporaryDirectory() as d:  # the msgfilter/sed path, on a wrapped msgstr
        po = os.path.join(d, "fr.po")
        with open(po, "w") as f:
            f.write(head + 'msgid "![x](images/a-b.svg)"\nmsgstr ""\n"Un texte assez long pour que la ligne soit coupée, puis "\n'
                    '"![y](images/a-b.svg) et ![z](figures/c.fr.svg)"\n')
        assert rewrite_targets({"images/a-b"}, po) == 2
        assert parse(open(po).read())[0][1].endswith("![y](images/a-b.fr.svg) et ![z](figures/c.svg)")
        assert rewrite_targets({"images/a-b"}, po) == 0
    # check judges links against the variants it expects, not those on disk.
    have = have_variants({"x/a.fr.svg": "t", "x/b.fr.svg": None})
    assert "images/a" in have and "images/b" not in have
    print("ok")


if __name__ == "__main__":
    cmd, args = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else ("", [])
    if cmd == "export" and len(args) == 2:
        export(*args)
    elif cmd == "merge" and args:
        merge(args)
    elif cmd == "check" and not args:
        check()
    elif cmd == "svg" and not args:
        svg()
    elif cmd == "svg-pot" and len(args) == 1:
        svg_pot(*args)
    elif cmd == "test" and not args:
        test()
    else:
        sys.exit(__doc__)
