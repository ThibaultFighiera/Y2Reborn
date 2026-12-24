#!/usr/bin/env python3
"""Check a language file against the template, or make a blank one.

  python3 tools/lang/lang_check.py template            > cs.tsv   (every English text, copied as is)
  python3 tools/lang/lang_check.py check cs.tsv                     (what is missing, stale or suspect)

The reference list of English texts is assets/languages/template.tsv (its left column).
A line whose translation is the English text, or empty, is shown in English: a half-finished
file is safe to use.
"""
import re
import sys
from pathlib import Path

REF = Path(__file__).resolve().parents[2] / "assets/languages/template.tsv"


def entries(path):
    out, header = {}, []
    for n, line in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), 1):
        if line.startswith("#"):
            header.append(line)
            continue
        if not line.strip():
            continue
        if "\t" not in line:
            print(f"{path}:{n}: no TAB, line ignored by the player: {line[:60]!r}")
            continue
        key, _, value = line.partition("\t")
        if key in out:
            print(f"{path}:{n}: duplicate key {key!r} (the last one wins)")
        out[key] = value
    return out, header


def placeholders(text):
    return text.count("{}")


def template():
    ref, _ = entries(REF)
    print("# Name: <language name, written in that language>")
    print("# English<TAB>translation. A {} stands for a number. Text with no entry is shown in English.")
    for key in ref:
        print(f"{key}\t{key}")


def check(path):
    ref, _ = entries(REF)
    mine, header = entries(path)
    problems = 0
    if not any(re.match(r"#\s*Name:\s*\S", h) for h in header):
        print("missing '# Name: ...' line before the first entry: the language will be listed by its code")
        problems += 1
    missing = [k for k in ref if k not in mine]
    stale = [k for k in mine if k not in ref]
    same = [k for k, v in mine.items() if v.strip() in ("", k) and k in ref]
    for k, v in mine.items():
        if k not in ref or not v.strip():
            continue
        if placeholders(k) != placeholders(v):
            print(f"{{}} count differs: {k!r} -> {v!r}")
            problems += 1
        if ("·" in k) != ("·" in v) or ("›" in k) != ("›" in v):
            print(f"separator (· or ›) differs: {k!r} -> {v!r}")
            problems += 1

    print(f"{len(ref)} texts in the reference, {len(mine)} in {path}")
    print(f"  {len(missing)} missing (shown in English)")
    print(f"  {len(stale)} not in the reference any more (English text changed? they never match)")
    print(f"  {len(same)} left as English or empty")
    for label, items in (("missing", missing), ("stale", stale)):
        for k in items[:20]:
            print(f"    {label}: {k!r}")
        if len(items) > 20:
            print(f"    ... {len(items) - 20} more {label}")
    return 1 if problems else 0


if __name__ == "__main__":
    if sys.argv[1:2] == ["template"]:
        template()
    elif sys.argv[1:2] == ["check"] and len(sys.argv) == 3:
        sys.exit(check(sys.argv[2]))
    else:
        print(__doc__)
        sys.exit(2)
