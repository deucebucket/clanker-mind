# Training source review, 29 December 2026

[Issue #67](https://github.com/deucebucket/clanker-mind/issues/67) requires complete exchanges and intact book passages. This inventory reports candidates only. The program has no path into a learner and writes no source text. Its overlap index is discarded on exit. Keep the original source, authorship or generation method, terms of use, review decisions and split assignment in an offline source manifest before admitting a corpus.

Run from the repository with a reference dialogue file first, then comparison dialogue files, then books. Supply paths to the offline source files.

```sh
cargo run --release --example source_audit -- reference.txt comparison.txt --books first.txt second.txt
cargo test --release --example source_audit
```

On the test system the comparison order was nine/heard, big75, people, both, big45 and hard45. The first five novels were Pride and Prejudice, Great Expectations, A Tale of Two Cities, Heart of Darkness and Frankenstein. The extra books were Anna Karenina, Crime and Punishment, Dracula, Jane Eyre, Les Misérables, Moby-Dick, The Brothers Karamazov, The Picture of Dorian Gray, War and Peace and Wuthering Heights. No sealed evaluation files or visitor data were used.

| Dialogue file | Groups | Passed | Repeats in file | Distinct in prior files | New groups | New turns |
|---|---:|---:|---:|---:|---:|---:|
| heard | 79,075 | 54,441 | 3 | 0 | 54,438 | 400,909 |
| big75 | 77,000 | 52,941 | 3 | 52,938 | 0 | 0 |
| people | 136,506 | 79,001 | 896 | 0 | 78,105 | 433,589 |
| both | 183,506 | 112,902 | 899 | 112,003 | 0 | 0 |
| big45 | 47,000 | 33,901 | 3 | 33,898 | 0 | 0 |
| hard45 | 45,000 | 32,781 | 3 | 32,778 | 0 | 0 |

The first five novels produced 23,112 structurally eligible passages, 22,351 distinct. Ten more produced 138,326 eligible passages and added 133,054 distinct ones. The table counts normalized, ordered, intact groups. Book units are individual passages after the existing extractor. Dialogue units are exchanges of at least two turns. Shared turns across different exchanges, paraphrases, and related source origins can still inflate these counts.

Among 989,903 candidate turns and passages, lengths were 79,815 at 1–3 words, 493,749 at 4–12, 335,241 at 13–29 and 81,098 at 30 or more. From candidates at least twelve words long, keep a prefix of half the words rounded down if it ends in a letter. Add one period in memory for a stress test only. 299,983 of 407,141 such prefixes passed the current screen. This is a sensitivity check. A shorter prefix can express a complete idea, so this cannot estimate the real fragment rate.

Before training, compare to the original unmodified source, account for near duplicates, review every accepted group in context, and quarantine any uncertain line together with its group. Establish separate source families and exclude overlap across splits. Test a fresh isolated bank and a frozen control with the same unseen short and long prompts. Measure wrong roles, incorrect emotion, missing endings, copied sequences, answer quality and latency. Report the source mix and limitations on the dashboard. No file in this inventory was added to training.
