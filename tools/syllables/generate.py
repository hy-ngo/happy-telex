#!/usr/bin/env python3
"""Generate the Vietnamese syllable reference list from spelling rules.

Written for Happy Telex (MIT). No third-party word list is used: no list with
a clearly MIT-compatible license was found (DECISIONS.md D26). The rules here
are encoded differently from core/src/syllable.rs (a nucleus x final grid and
sound onsets spelled by rule, instead of a flat rhyme table and onset checks),
so the Rust test that every line validates cross-checks two encodings.

Tones use classic placement (D22). Output: core/tests/data/vi_syllables.txt

    python3 tools/syllables/generate.py
"""

import os
import unicodedata

# Sound onsets. K (c/k/q), G (g/gh), NG (ng/ngh) and Z (gi) are spelled by rule.
ONSETS = ["", "b", "ch", "d", "đ", "h", "kh", "l", "m", "n", "nh", "p", "ph",
          "r", "s", "t", "th", "tr", "v", "x", "K", "G", "NG", "Z"]

# Rhymes without medial: nucleus -> finals ("" = open; i y o u a are glides).
PLAIN = {
    "a": ["", "c", "ch", "i", "m", "n", "ng", "nh", "o", "p", "t", "u", "y"],
    "ă": ["c", "m", "n", "ng", "p", "t"],
    "â": ["c", "m", "n", "ng", "p", "t", "u", "y"],
    "e": ["", "c", "m", "n", "ng", "o", "p", "t"],
    "ê": ["", "ch", "m", "n", "nh", "p", "t", "u"],
    "i": ["", "a", "ch", "m", "n", "nh", "p", "t", "u"],
    "iê": ["c", "m", "n", "ng", "p", "t", "u"],
    "o": ["", "c", "i", "m", "n", "ng", "p", "t"],
    "oo": ["c", "ng"],
    "ô": ["", "c", "i", "m", "n", "ng", "p", "t"],
    "ơ": ["", "i", "m", "n", "p", "t"],
    "u": ["", "a", "c", "i", "m", "n", "ng", "p", "t"],
    "uô": ["c", "i", "m", "n", "ng", "t"],
    "ư": ["", "a", "c", "i", "m", "ng", "t", "u"],
    "ươ": ["c", "i", "m", "n", "ng", "p", "t", "u"],
}

# Rhymes with the medial /w/: (medial letter, nucleus) -> finals.
MEDIAL = {
    ("o", "a"): ["", "c", "ch", "i", "m", "n", "ng", "nh", "p", "t", "y"],
    ("o", "ă"): ["c", "m", "n", "ng", "t"],
    ("o", "e"): ["", "n", "o", "t"],
    ("u", "â"): ["n", "ng", "t", "y"],
    ("u", "ê"): ["", "ch", "nh", "t"],
    ("u", "y"): ["", "a", "ch", "nh", "p", "t", "u"],
    ("u", "yê"): ["ch", "n", "t"],
    ("u", "ơ"): [""],
}

STOPS = {"c", "ch", "p", "t"}
VOWELS = set("aăâeêioôơuưy")
MARKED = set("ăâêôơư")
# Combining marks for level, sắc, huyền, hỏi, ngã, nặng.
TONES = ["", "́", "̀", "̉", "̃", "̣"]


def rhymes():
    """Yield (rhyme, final, has_medial)."""
    for nuc, finals in PLAIN.items():
        for f in finals:
            yield nuc + f, f, False
    for (med, nuc), finals in MEDIAL.items():
        for f in finals:
            yield med + nuc + f, f, True


def spell(onset, rhyme, medial):
    """Return the written (onset, rhyme) pairs for a sound onset and rhyme."""
    if onset == "Z":
        if medial:
            return []
        if rhyme[0] == "i":
            return [("g", rhyme)]  # gì, gìn, giếng: the i is written once
        return [("gi", rhyme)]
    if rhyme.startswith("iê") and onset == "":
        if rhyme[2:] in ("c", "p"):
            return []  # no yêc, yêp
        rhyme = "yê" + rhyme[2:]  # yên, yêu
    front = rhyme[0] in "eêiy"
    if onset == "K":
        if medial:
            return [("qu", rhyme[1:])]  # qua, quyên
        return [("k" if front else "c", rhyme)]
    if onset == "G":
        return [("gh" if front else "g", rhyme)]
    if onset == "NG":
        return [("ngh" if front else "ng", rhyme)]
    out = [(onset, rhyme)]
    if rhyme == "i":
        out.append((onset, "y"))  # lý/lí, kỹ/kĩ, ý
    return out


def tone_index(rhyme):
    """Classic tone position (D22) within the written rhyme."""
    group = [i for i, c in enumerate(rhyme) if c in VOWELS]
    marked = [i for i in group if rhyme[i] in MARKED]
    if marked:
        return marked[-1]
    if len(group) == 1:
        return group[0]
    if len(group) == 3:
        return group[1]
    return group[1] if rhyme[-1] not in VOWELS else group[0]


def toned(rhyme, final):
    tones = [1, 5] if final in STOPS else range(6)
    pos = tone_index(rhyme)
    for t in tones:
        v = unicodedata.normalize("NFC", rhyme[pos] + TONES[t])
        yield rhyme[:pos] + v + rhyme[pos + 1:]


def main():
    result = set()
    for onset in ONSETS:
        for rhyme, final, medial in rhymes():
            for o, r in spell(onset, rhyme, medial):
                for tr in toned(r, final):
                    result.add(o + tr)
    # Spellings after qu that are not medial + rhyme: quốc, and the i
    # variants of qu + y rhymes (qui, quít, quìn), and the qu-only rhymes ên
    # and ăp (quên, quắp, quặp), ao and au (quào, quạu).
    for r, f in [("ôc", "c"), ("ên", "n"), ("ăp", "p"), ("i", ""), ("it", "t"), ("in", "n"),
                 ("ich", "ch"), ("inh", "nh"), ("ip", "p"), ("ao", "o"), ("au", "u")]:
        for tr in toned(r, f):
            result.add("qu" + tr)
    here = os.path.dirname(os.path.abspath(__file__))
    path = os.path.join(here, "..", "..", "core", "tests", "data", "vi_syllables.txt")
    with open(path, "w", encoding="utf-8") as fh:
        fh.write("# Vietnamese syllables generated by tools/syllables/generate.py (MIT).\n")
        fh.write("# Classic tone placement. See DECISIONS.md D26.\n")
        for s in sorted(result):
            fh.write(s + "\n")
    print(len(result), "syllables")


if __name__ == "__main__":
    main()
