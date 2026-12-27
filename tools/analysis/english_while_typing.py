#!/usr/bin/env python3
"""Lists the English words Telex would mark, and where the screen shows it (D87).

    .venv-ties/bin/python tools/analysis/english_while_typing.py out.csv

One row per dictionary word that plain Telex changes at some letter: the first
keys that cause it, plain Telex output, the beginnings the current engine shows
wrong (nothing typed before the word), and its frequency per million. Prints the
shares of English text. The CSV is derived from wordfreq (CC BY-SA 4.0): do not
commit it without that notice.
"""
import csv
import os
import sys

from wordfreq import zipf_frequency

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "tools", "ties"))
sys.path.insert(0, os.path.join(ROOT, "tools", "syllables"))
sys.path.insert(0, os.path.join(ROOT, "tools", "early"))
from build_early import screens  # noqa: E402
from build_used import english_words  # noqa: E402


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    words = {w: 10 ** zipf_frequency(w, "en") for w in english_words() if zipf_frequency(w, "en") > 0}
    shown = screens(sorted({w[:i] for w in words for i in range(1, len(w) + 1)}))
    total = sum(words.values()) / 100
    marked = flash = last = 0
    rows = []
    for w, f in sorted(words.items(), key=lambda x: -x[1]):
        starts = [w[:i] for i in range(1, len(w) + 1)]
        by_telex = [p for p in starts if shown[p][1] != p]
        wrong = [p for p in starts if shown[p][0] != p]
        if by_telex:
            marked += f
            rows.append([w, by_telex[0], shown[w][1], " ".join(f"{p}:{shown[p][0]}" for p in wrong),
                         round(f / total * 1e4, 2)])
        flash += f * bool(wrong)
        last += f * (shown[w][0] != w)
    with open(sys.argv[1], "w", encoding="utf-8-sig", newline="") as out:
        table = csv.writer(out)
        table.writerow(["word", "first keys marked", "plain Telex", "shown wrong now", "per million"])
        table.writerows(rows)
    print(f"{len(words)} words, {len(rows)} marked by plain Telex ({marked / total:.1f}% of text)")
    print(f"now: {sum(bool(r[3]) for r in rows)} flash ({flash / total:.1f}%), "
          f"wrong at the last key {last / total:.1f}%")


if __name__ == "__main__":
    main()
