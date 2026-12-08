#!/usr/bin/env python3
"""Fill docs/science/po/fr.po article by article, through JSON files.

Run from the repository root, after `mise run docs:po` (needs GNU gettext):

    python3 tools/science-po/po.py export star-structure.md todo.json
    # fill the values of todo.json with the French, by hand or with an agent
    python3 tools/science-po/po.py merge todo.json [more.json ...]
    python3 tools/science-po/po.py check
    python3 tools/science-po/po.py test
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
    return subprocess.run(cmd, input=inp, capture_output=True, text=True, check=True).stdout


# Left alone by the typography: code, math, link targets, HTML tags, {#anchors}, URLs.
PROTECT = re.compile(
    r"(```.*?```|`[^`]*`|\$\$.*?\$\$|\$[^$]*\$|\]\([^)]*\)|<[^>]+>|\{#[^}]*\}|https?://\S+)", re.S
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


def check():
    """List translated entries whose typography is off; exit 1 if any."""
    bad = 0
    for k, v in parse(run("msgattrib", "--translated", "--no-wrap", PO)):
        if k != v and typo(v) != v:  # msgstr == msgid: a reference, left as in English
            bad += 1
            print(repr(v[:100]))
    print(f"{bad} entries with typography to fix")
    sys.exit(1 if bad else 0)


def test():
    assert typo("l'on dit : « oui » ? `a'b` $x:y$ [l'x](a.md#b'c)") == (
        "l’on dit\u00a0: «\u00a0oui\u00a0»\u00a0? `a'b` $x:y$ [l’x](a.md#b'c)"
    )
    assert typo("doi:10.1/x https://a.b/c'd") == "doi:10.1/x https://a.b/c'd"
    assert typo("«\u00a0a\u00a0» b\u00a0?") == "«\u00a0a\u00a0» b\u00a0?"
    assert typo("Titre {#it's}") == "Titre {#it's}"
    po = 'msgid ""\nmsgstr "h"\n\nmsgid "a \\"b\\"\\n"\n"c"\nmsgstr "x"\n\n#, fuzzy\nmsgid "d"\nmsgstr ""\n'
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
    print("ok")


if __name__ == "__main__":
    cmd, args = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else ("", [])
    if cmd == "export" and len(args) == 2:
        export(*args)
    elif cmd == "merge" and args:
        merge(args)
    elif cmd == "check" and not args:
        check()
    elif cmd == "svg-pot" and len(args) == 1:
        svg_pot(*args)
    elif cmd == "test" and not args:
        test()
    else:
        sys.exit(__doc__)
