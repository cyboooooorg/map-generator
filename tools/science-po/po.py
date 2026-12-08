#!/usr/bin/env python3
"""Fill docs/science/po/fr.po article by article, through JSON files.

Run from the repository root, after `mise run docs:po` (needs GNU gettext):

    python3 tools/science-po/po.py export star-structure.md todo.json
    # fill the values of todo.json with the French, by hand or with an agent
    python3 tools/science-po/po.py merge todo.json [more.json ...]
    python3 tools/science-po/po.py check
    python3 tools/science-po/po.py test

See tools/science-po/README.md.
"""
import json
import os
import re
import subprocess
import sys
import tempfile

PO = "docs/science/po/fr.po"
POT = "target/po/messages.pot"  # written by `mise run docs:po`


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
    print("ok")


if __name__ == "__main__":
    cmd, args = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else ("", [])
    if cmd == "export" and len(args) == 2:
        export(*args)
    elif cmd == "merge" and args:
        merge(args)
    elif cmd == "check" and not args:
        check()
    elif cmd == "test" and not args:
        test()
    else:
        sys.exit(__doc__)
