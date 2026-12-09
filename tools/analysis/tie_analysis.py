"""Count English words whose Telex output is a real Vietnamese syllable.

Exploratory only. See README.md in this folder.
"""
import re
import unicodedata

import bogo
from wordfreq import top_n_list, zipf_frequency

TONE = {"́": "s", "̀": "f", "̉": "r", "̃": "x", "̣": "j"}
MOD = {"đ": "dd", "â": "aa", "ê": "ee", "ô": "oo", "ă": "aw", "ơ": "ow", "ư": "uw"}


def telex(word):
    return bogo.process_sequence(word, skip_non_vietnamese=False)


def standard_typings(syllable):
    """Typings with adjacent doubles and the tone key anywhere after its vowel."""
    keys, tone, tone_pos = [], None, None
    for ch in syllable:
        d = unicodedata.normalize("NFD", ch)
        tones = [TONE[m] for m in d[1:] if m in TONE]
        base = unicodedata.normalize("NFC", d[0] + "".join(m for m in d[1:] if m not in TONE))
        keys.append(MOD.get(base, base))
        if tones:
            tone, tone_pos = tones[0], len(keys)
    if tone is None:
        return {"".join(keys)}
    return {"".join(keys[:i]) + tone + "".join(keys[i:]) for i in range(tone_pos, len(keys) + 1)}


def main():
    words = [w for w in top_n_list("en", 60000) if re.fullmatch(r"[a-z]{2,}", w)]
    rows = []
    for rank, w in enumerate(words):
        out = telex(w)
        if out == w:
            continue
        rows.append((rank, w, out, zipf_frequency(w, "en"), zipf_frequency(out, "vi")))
    for limit in (1000, 10000, 40000):
        r = [x for x in rows if x[0] < limit]
        real = [x for x in r if not x[2].isascii() and x[4] >= 3.0]
        adjacent = [x for x in real if x[1] in standard_typings(x[2])]
        common = [x for x in adjacent if x[4] >= 4.5]
        print(f"top {limit}: altered {len(r)}, real syllable {len(real)}, "
              f"after split-double rule {len(adjacent)}, both common {len(common)}")
    print("both common, top 10k:",
          ", ".join(f"{x[1]}/{x[2]}" for x in rows
                    if x[0] < 10000 and not x[2].isascii() and x[4] >= 4.5 and x[1] in standard_typings(x[2])))


if __name__ == "__main__":
    main()
