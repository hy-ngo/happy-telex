# Tie-word analysis (exploratory)

`tie_analysis.py` produced the numbers in DECISIONS.md D5 and D6. It runs the most common English words through the open-source `bogo` Telex engine and checks the outputs against Vietnamese word frequencies from `wordfreq`.

    pip install bogo wordfreq
    python3 tie_analysis.py

It is a measurement aid, not part of the product. The real tie table must be generated with this project's own engine and syllable validator (issue P1-05). `bogo`'s validity check is looser than a real syllable list, and `wordfreq` data has its own license; do not ship its output as is.

# English words while they are typed

`english_while_typing.py` lists the English words that Telex would mark and the letters at which the current engine still shows a mark (D87). It needs `wordfreq` and `cargo`. For sentences, use `cargo run --release -p happy_telex_core --example flashes < core/tests/corpus.tsv`.
