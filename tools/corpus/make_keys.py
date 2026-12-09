#!/usr/bin/env python3
"""Turn sentences into the Telex keys a person would type (MIT, Happy Telex).

Reads sentences (one per line, as they should look on screen) and writes
tab-separated lines `keys<TAB>sentence`, the format of core/tests/corpus.tsv.
Lines starting with # are copied as comments.

    python3 tools/corpus/make_keys.py < tools/corpus/sentences.txt > /tmp/corpus.tsv

Only words with Vietnamese letters are converted. Tone keys alternate between
"right after the vowel" and "at the end of the word", so both common typing
habits are covered.
"""

import re
import sys
import unicodedata

MARKS = {"̂": "^", "̆": "(", "̛": "+"}  # circumflex, breve, horn
TONES = {"́": "s", "̀": "f", "̉": "r", "̃": "x", "̣": "j"}


def unit(ch):
    """(keys for the letter and its mark, tone key or '')."""
    if ch in "đĐ":
        return ("Dd" if ch == "Đ" else "dd"), ""
    d = unicodedata.normalize("NFD", ch)
    base, tone, keys = d[0], "", d[0]
    for m in d[1:]:
        if m in TONES:
            tone = TONES[m]
        elif m == "̂":
            keys = base + base.lower()
        elif m == "̆":
            keys = base + ("W" if base.isupper() else "w")
        elif m == "̛":
            keys = base + ("W" if base.isupper() else "w")
    return keys, tone


def encode_word(word, n):
    units = [unit(c) for c in word]
    tone_at = next((i for i, (_, t) in enumerate(units) if t), None)
    if tone_at is None:
        return "".join(k for k, _ in units)
    tone = units[tone_at][1]
    end = len(units) - 1 if n % 2 == 0 else tone_at
    return "".join(k + (tone if i == end else "") for i, (k, _) in enumerate(units))


def encode(sentence):
    n = 0
    out = []
    for tok in re.split(r"(\W+)", sentence):
        if tok and any(ord(c) > 127 for c in tok) and tok.isalpha():
            out.append(encode_word(tok, n))
            n += 1
        else:
            out.append(tok)
    return "".join(out)


for line in sys.stdin:
    line = line.rstrip("\n")
    if not line:
        continue
    if line.startswith("#"):
        print(line)
    else:
        print(f"{encode(line)}\t{line}")
