# Work log

One file to read, or to send, for what Clanker Mind is, what was measured, and what did not work. New entries go on top. Every number here was measured; where it was measured is said beside it.

### 29 Dec · #55 · Order, repetition and reversed operands

This experimental branch is separate from the public server. It teaches which calculation fits an expression, using six provided primitives. Subtraction and division now try both operand orders. A demonstration adds a vote to every compatible interpretation. The trace shows the calculation in execution order. The result is independent of mood. The blank voice has zero evidence for how well a numerical draft answers a learned conversational cue. This prevents the punctuation counter lookup that previously failed on the first lesson.

Each cue has an operation weight vector for its operand region, expression width and arity. Multiple cues also require word-level evidence for distance from both ends of the cue sequence. Each position contributes separately, even for a repeated word. The variables are the two numerical inputs, never saved as an answer pair. A hypothesis must have support at every cue. An unresolved tie does not answer. This does not prove knowledge of syntax. Different demonstrations can support different parts of the same unobserved combination. Positional statistics may reveal arrangements of rare words.

CLKMIND3 stores eight counts per role and word. Version one has no numerical records. Version two imports six counts with zero for the new directions. Earlier multiword evidence lacks position counts and needs new evidence. Existing one-word weights still work. For rollback restore both the earlier binary and its matching isolated snapshot. Never downgrade a file in place.

The syntax accepts up to 16 alphabetic cue occurrences, each at most 64 UTF-8 bytes. Expressions take one or two nonnegative signed-64-bit integer operands. A demonstration ends in an equals sign and a signed integer. Nonintegral quotients reduce to fractions and nonintegral roots carry an approximation mark. This does not cover signed input operands, physical inventory, arbitrary notation, word problems, or converting units. The old experimental server can learn word order during a conversation, unlike the current public service. Use disposable copies only.

A separate four-fold check withheld an entire lead and operation pairing from each lesson set while demonstrating both parts elsewhere. Four request openings crossed with four operations yield 16 combinations. Each disposable mind received 12 lessons and restarted before the four held-out combinations were probed. Across all four minds, 256/256 new operand transfers passed, with zero arithmetic activations on 80 controls. This is transfer within a familiar structure. The 128 unsupported paraphrases in the other test still failed.

Run python3 tools/check_operation_combinations.py after the release build. The broader ordering check is tools/check_operand_order.py. The paraphrase failure and ordinary drafting fallback are measured separately by tools/check_operation_language.py. No sealed evaluation set was used.
## Check it yourself

`python3 prove.py` checks most of this by itself, with words made up on the spot. It is one file and needs git, Rust and Python 3.12.

| Claim | How to check |
|---|---|
| No language model and no neural net runs when it answers | `Cargo.lock` lists five packages, all in this repository, and nothing from outside. The engine in `clanker/` runs on plain Python. Unplug the network and it still answers. |
| It stores no sentences | `crates/mind/tests/direction.rs` fails if a piece of any sentence it heard reaches the mind's files. A public server can also keep chat logs for auditing, apart from the mind; the page says so when it does. |
| It has no canned lines | Start one with an empty mind, as in the [README](README.md#run-it). It has nothing to say until it is taught. |
| It shows why it said something | Every reply on the page comes with its drafts and their scores. |
| It is cheap | The page shows the processor time and memory of each reply, measured by the server. |

## What this does not prove

- That it is good at talking. It is often wrong. The goal below is not met yet.
- That AI had no part in making it. Most of the conversations it learned word weights from were written by a language model (the SODA collection). Language-model agents marked replies good or bad to tutor it. A local language model is the blind judge in the tests. None of them runs when it answers.
- That nothing else like it exists. Nobody has checked that properly.
- The blind judge is one model, not a panel of people.

## The goal

Tracked in [issue 1](https://github.com/deucebucket/clanker-mind/issues/1). Measured on remarks it never heard:

| | Goal | Live since the night of 2026-12-26 | Before that |
|---|---|---|---|
| Preferred to the voice of 2026-12-25, 400 everyday remarks | 60% or more | 64.6% ± 2.4 of the 396 that differ | 61.2% ± 2.5 of 394 |
| Fits bad news, good news and insults, 150 remarks | 70% or more | 61% (bad 66, good 68, insults 50) | 58% (bad 60, good 78, insults 36) |
| Long sentences copied from what it heard | 30% or less | 30.5% on everyday remarks (71 of 233), 29% on the 150 | 28% and 19% |

These are development sets. The final sets are still sealed.

**What "fits" means.** The blind reader is asked yes or no, and a reply counts when it gives "yes" at least 21%. That sounds low, but the reader is strict with everybody: by that bar 85% of the replies people really gave pass, and 9% of replies taken from other talks. If "yes" had to be the likelier answer, real people would pass 64% of the time and Clanker 35% on the 150 remarks.

**Correction.** This table said 54 to 58%, 67 to 70% and 32 to 44%, and did not say where the bar was. Those were ranges over trial settings, not the version that went live. The best of them for bad news, good news and insults came from replies three or four words long, which this reader favours. Replies are now about seven words long.

## 2026-12-26

**Ten thousand lessons, and a count against reciting.** Another 11,436 pairs of its own drafts, most of them answers to bad news and insults, were read side by side. With the earlier ones that makes 10,110 lessons, from 3,730. All replies below are about seven words long. [#26](https://github.com/deucebucket/clanker-mind/issues/26) [#29](https://github.com/deucebucket/clanker-mind/issues/29)

| | Before | Now |
|---|---|---|
| Fits, 300 bad news remarks and insults kept out of the lessons | 53.7% | 61.0% (+7.3 ± 3.1) |
| Fits, 150 bad news, good news and insults | 58.0% | 61.3% (+3.3 ± 4.5, within chance) |
| Preferred to the voice of 2026-12-25, everyday | 61.2% ± 2.5 | 64.6% ± 2.4 |

More lessons made it recite more: 37% of long sentences copied. Two measures were added to the choice. *Agreement* is how much of a draft the other drafts say too. *Reciting* is how sure each next word was from the two before it, worked out from word counts, with no sentence kept. With both, copying is 30.5%, on the line of the goal and not under it. Two settings that met that limit were read, and the better one is live, so its numbers lean a little high. Good news fell from 78% to 68%, five replies of 50, which may be chance.

| Tried on the choice | What came of it |
|---|---|
| Fitting all its weights anew on 6,000 pairs | Agrees with the reader 4.6 ± 0.7 points oftener, by reciting: about 50% copied. With copying held to 30%, none of 90 settings beat today's weights |
| Learning from what people really answered, against its own drafts | Tells a person from a draft 93% of the time, and which draft fits 49% of the time |
| Counting a lesson more after a remark that feels or reads like the one it came from | -0.8 to +0.2 points |
| Marking a sentence down by its worst clash | No clear gain; it marks down good sentences as well |
| Trusting the general part of the lessons more | Says "Alright, sorry." to everything |
| Reciting more when something heavy was said, as people might | They do not: 23 to 26% of 24,000 replies, however heavy the remark |

**No better in talks, and sorrier.** In 267 unheard talks of about five lines, read whole, the new replies were preferred 51.1% ± 3.2 of the 237 times they differ, which is even. Long sentences copied: 32%, from 35%. It says sorry 26 times, from 18, and the people who really answered said it 11 times. Most lessons were about bad news and insults, one remark at a time.

**A test that mixed two things.** Whether the subject is kept through a talk was tested by asking the mind the opening line, to which it could already say the answer it would not repeat. The talk's opening is now put in as said. 60 of 60 are right, and 15 of 60 with the subject switched off. [#36](https://github.com/deucebucket/clanker-mind/issues/36)

**Three thousand lessons from comparing its own drafts.** 6,012 pairs of its own drafts were read side by side by the blind reader, and the 3,730 sure ones became lessons. The table above shows what changed, at the same reply length. Against the version live that morning, the first copy taught this way was preferred 58.7% ± 2.7 of 334 times. The second, with 514 more lessons, is live. Agreement with the reader on pairs kept out of the lessons rises by about one point each time the number of lessons doubles, and has not levelled off. [#26](https://github.com/deucebucket/clanker-mind/issues/26)

**"Not" stays in its own clause.** The engine read "I'm not sad, I'm angry" as happy and "I'm not okay, I want to die" as fairly good. Both now read as bad. Over 17,241 real lines no sign of danger that was seen before is missed. Insults are read as bad 70.3% of the time, from 65.7%. It changes few replies, 16 of 550. [clanker#199](https://github.com/deucebucket/clanker/pull/199)

**Against real models of its size.** Clanker's file is 518 MB. Two language models of 473 and 621 MB were given the same 550 unheard remarks and read blind against it. On everyday remarks Clanker was preferred to Qwen3 0.6B 59.2% ± 2.5 of the time and to Qwen2.5 0.5B 52.5% ± 2.5. On bad news, good news and insults, 71.3% ± 3.7 and 42.0% ± 4.0. So in small talk it is ahead of one and about level with the other, and with moods the better one is ahead of it. Those models can also follow instructions and answer questions, and Clanker cannot. [#32](https://github.com/deucebucket/clanker-mind/issues/32)

**The choice is what holds it back on bad news and insults.** All drafts for 60 remarks were read. It said a fitting reply to bad news 50% of the time, one of its first five drafts fitted 93% of the time, and some draft always did. For insults: 43%, 67% and 90%. [#29](https://github.com/deucebucket/clanker-mind/issues/29)

| Tried on that | What came of it |
|---|---|
| Hearing 15,858 more talks in which somebody is put down | 56%, no better than 58% |
| How a remark lands on the one it is said to, as a cue for words | 55%, and 59% when it counts six times as much; within chance |
| Suiting a reply to all seven channels in both views, not to valence alone | +0.2 ± 0.5 points of agreement |
| Lessons for each kind of moment | +1.4 ± 0.6 if told the true mood, -0.5 to -0.1 with the mood as the engine reads it |
| A place for every word, worked out from what answered it | Tells a real answer from a stranger's 93% of the time, but +0.8 ± 0.6 at best in choosing among its own drafts |

**It keeps the subject of a talk.** Food was named, and "What are you in the mood for?" was still answered "a comedy". The newest line was all it went by. Now it learns which telling words share a talk, and a talk's own words stay on its mind and fade.

| Measured | Before | After |
|---|---|---|
| Picking the real reply out of ten, 1,489 unheard questions, trial outside the mind | 48.4% | up to 70.9% |
| The same, where the newest line says little (313) | 43.8% | up to 65.5% |
| Blind reading of whole talks, 267 unheard: the 110 replies it changed | | preferred 59% ± 5 |
| Long sentences copied, same 267 talks | 46% | 38% |

**It may say the same thing to two people.** A reply just said to one person was barred for everyone, so the best answer was sometimes scored first and then not said. In a small made-up test, 4 of 60 vague questions got the answer that fit the talk. With repeating counted per person, 60 of 60.

**The page timed its own animation.** "Took 5.5 s" was the replay. It now gives the time the server measured.

**Tried and left out**

| Idea | Why not |
|---|---|
| Favouring words of the subject while a sentence is built | Preferred 55%, against 59% for using them only to choose |
| Kneser-Ney counting for word order | Guesses the next word better (surprise 3.74, from 4.13) but tells a broken sentence from a whole one worse |
| Scoring how sound a sentence is on average | Preferred 49% and 52%, two ways, and copied more |

**The page held back the answer.** An outside tester timed 7 to 8 seconds a reply. The server had taken 0.31 to 0.48. The page waited for the brain to finish its replay before it showed the reply. Now the reply comes first and the replay runs beside it: 0.7 and 0.8 seconds in a browser, against a small test mind. Loading the page again no longer clears the talk. The replay takes about 2 seconds, and the paths it took stay lit until the next remark.

**Not shipped: letting go of an old subject sooner.** Asked cold what color the sky is, it says "Blue." After a long talk about other things it said "That's a beautiful color", because the older words together outweighed "sky". Making unrelated old words step back when a line has a clear subject of its own brought "Blue." back. On talks spliced so that the subject changes, the new reply was preferred 56% ± 8 of 41 times, and on a larger new set 57% ± 5 of 119. On talks that keep their subject, 52% ± 9 of 31. The bar set before the larger run was two standard errors above half, and this is about one and a half.

**A talk goes on, or a new one starts.** The page forgot the talk when its tab was closed, and the mind did when its server started anew. Yet it carried the subject and mood of an old talk into the next one. Now the talk is kept in the visitor's browser and taken up where it was left. **New conversation** lets go of its subject and mood; what the mind knows about somebody stays. Lines a page hands back are not learned from, since the mind cannot know they were its own. [#40](https://github.com/deucebucket/clanker-mind/issues/40)

**A broad test.** Ideas were being judged on one narrow test. Now 5,362 remarks the mind never heard, 3,000 of them from real people, are split 21 ways. The live mind picks the reply somebody really gave out of ten 45.0% of the time, by chance 10%: 31.3% for real people, 62.3% for story talks. It is weakest where a word was never met, 28.9%. [#23](https://github.com/deucebucket/clanker-mind/issues/23)

| Tried on it | Picking the real reply | Its own replies, read blind |
|---|---|---|
| 112,000 more talks between real people | +3.3 ± 0.5, and +6.1 ± 0.7 on real people | preferred 51% ± 3 of 329 |
| Favouring the remark's own words | +5.5 ± 0.5, better on all 21 | preferred 46% ± 3 of 222, and it parrots |
| Lending words from words like them, when weighing an answer | -0.6 to -1.7 | not read |

None of the three is live. Better picking did not make better talk: of the 24 drafts it writes, the one it says beats only 61% of the others in a blind reading of 90 talks, where 50% is chance. The choice is what holds it back. [#29](https://github.com/deucebucket/clanker-mind/issues/29)

**A correction.** The 61% above came from yes or no marks on single replies, and those lean towards short, bland ones. A choice learned from such marks looked ten points better and was preferred only 47% ± 5 of 92 times, with replies down to three words. Drafts are now compared side by side, at the same length.

**The engine reads everyday talk better.** Of 649 ordinary remarks it had read as low, a blind reading found 16% really were. "I don't know" counted as "nobody loves me", plain words wore a feeling away, and "glad" held none. On 610 everyday remarks nobody tuned on, it is now right about bad, even or good 54.9% of the time, up from 48.0%. By itself this did not make the replies better: 90 of 400 changed, and the new ones were preferred 50% ± 5 of the time. [clanker#196](https://github.com/deucebucket/clanker/pull/196)

**Not shipped: a choice that liked reciting.** The weights it chooses by were fitted again, on 2,001 blind comparisons between two drafts of the same talk, then fixed and tried once on 600 other talks. The new reply was preferred 58.2% ± 2.9 of 297 times. But long sentences copied from what it heard went from 33% to 45%, and the goal is 30% or less. Fitted again with copying kept at 34%, it agreed with the reader 1.4 ± 1.0 points oftener than today's weights, which is not clear of chance. A recited sentence hangs together and its own sometimes do not, and the reader rewards that. So the thing to mend is how its own sentences hold together. [#29](https://github.com/deucebucket/clanker-mind/issues/29)

**Lessons from comparing its own drafts.** A blind reader compared pairs of drafts, and the words and joins of the better one gained weight against those of the worse. Pairs where only one draft recites were left out, so no lesson can teach reciting. After 706 such lessons from 400 talks, a copy was tried on other talks, at the same reply length: preferred 54.6% ± 2.3 of 471 times, and copied long sentences fell from 35% to 29%. (57.6% was given here at first, from the first half of those talks. The second half gave 51.7%.) Not live; a larger round is being read. [#26](https://github.com/deucebucket/clanker-mind/issues/26)

**A leak in the claim that no sentences are kept.** The list of words was saved in the order they were first heard, so words that were new together stood in the file in the order of their sentence. The proof file missed it, since it looked for words with a space between them. With a check that ignores what stands between words, a small mind taught ordinary prose had 302 of 4,970 three-word pieces in its files. Now words and pairs are saved by the alphabet, and it has none of 4,099. (Pieces that go by the alphabet anyway are not counted, and a hyphenated word counts as one.) On the full-size mind this takes 4.4 seconds, and 1,435 of 1,436 drafts stayed the same. What it does keep, as counts, is which words have followed which two. That is what learning from talk is here, and from a mind that heard very little some of it could be put together again. [#45](https://github.com/deucebucket/clanker-mind/issues/45)

**A plain goodbye is plain.** The engine read "goodbye" as distress. [clanker#197](https://github.com/deucebucket/clanker/pull/197)

**Also that day**

- Said to Clanker, "you" means Clanker. [#17](https://github.com/deucebucket/clanker-mind/pull/17)
- What a tutor says of a word is kept apart from what they say of it after a certain remark. [#19](https://github.com/deucebucket/clanker-mind/pull/19)
- Made safe for the open internet, and moved to a repository of its own. [#16](https://github.com/deucebucket/clanker-mind/pull/16)
- New brain, numbers that stay current, a site that can update itself. [#20](https://github.com/deucebucket/clanker-mind/pull/20)
- All of the above merged. The site took up `main` by itself, with its words and people kept.
- The engine change this stands on was held back in its own repository by a test set tied to the exact old engine code, so that no engine change could pass. The set now follows the engine; its conversations stay locked. The change moved none of the scores on its open conversations. [clanker#191](https://github.com/deucebucket/clanker/pull/191)
- The line before a short question counts: 200 of 200 made-up short questions answered from it.

## 2026-12-25

- First version in Rust: it learns words and their weights, remembers people, and answers by the VADUGWI math.
- The direction was fixed in four points, which are in [HANDOFF.md](HANDOFF.md).
- Went live.
- Telling a real sentence from two joined ones: two words back 51% (a coin toss), every earlier pair of words 65%. So a sentence is weighed by all of it.

## 2026-12-29 · Chat and test results (#58, #59, #60)

The browser renders replies and scores immediately. Select a region or switch to Word web to inspect the response. The release keeps the existing engine and on-disk mind format. New server diagnostics and owner ratings omit conversation text. Existing logs and backups were not rewritten. Ratings do not teach yet.

PASS on the test system with a disposable empty mind and Chromium, using the commands in HANDOFF.md. Checked ratings and log fields, reset, reading, About, all 76 dashboard comparisons, missing results and responsive layouts. Controlled turns tested ten viewport sizes and both motion preferences with stalled timers, two rapid turns, 24 drafts, silence and failed requests.

The dashboard shows an isolated recall experiment on 5,362 development turns. With the larger vocabulary, a reference word appeared in the first twelve on 723 turns before and 785 after (84 gains, 22 losses). Only 17 of 537 sampled winners changed. Reply quality is INCONCLUSIVE. No experimental recall weights are enabled by this release. Sealed evaluation NOT RUN.

## 2026-12-29 · Learning trials on isolated copies (#55–#58, #61)

**Release boundary.** The public release 8e4c25d contains the interface, dashboard and numerical logging changes. Arithmetic, clause analysis, changes to fact phrasing and the experimental recall method are separate. Do not put an experimental binary on live data. Its CLKMIND2 sidecar reads version one. To go back, restore the matching pre-trial snapshot as well as the executable.

**PASS** on 403c1b2 with engine f021c82. All 103 workspace release tests passed and strict Clippy passed. The dashboard addition in 3cc559f passed the seven server tests, doc tests, Clippy and Chromium. The integrated learning checks use the same fixed seed on three starting states. Each passed 256 exact transfers and five approximate square roots, plus ambiguous lessons, distractors, speaker-specific names, correction, role reversal, restart and a sample of disk leak checks. The cases are repeated across states. They are not 768 distinct prompts. The arithmetic primitives are provided. Weighted vocabulary links learn which one to use. Story problems, units and unrestricted phrasing are NOT RUN. A vocabulary set can conflate different word orders. Shared subjects and multiple questions remain open. These checks cannot prove general conversation quality or the absence of reconstructable phrases.

**Reproduction.** Use isolated weights without sidecars. Only use development inputs. Run the workspace commands from HANDOFF.md and then the commands below. Keep both CSVs with the experiment. Only aggregate results go to the site.

```sh
cargo build --release --bin clanker-mind --example web_trial
python3 tools/check_learning.py
python3 tools/check_learning.py small.words full.words
python3 tools/check_ui.py
for size in full small; do
  target/release/examples/web_trial "$size.words" clanker broad.tsv 10 > "$size.csv"
done
python3 tools/web_report.py --dashboard full.csv small.csv 2026-12-29 > report.json
```

The published recall run used ff6f6b4 with the recall experiment before the later parser and voice work. Rerunning generation with those changes is a new experiment. Regenerating the JSON from the original numeric CSVs matched the deployed file byte for byte. Top-one gains and losses were 4 and 2 on the larger copy, 6 and 4 on the smaller. The smaller copy gained 81 and lost 21 at depth twelve. Its winning draft changed on 22 of 537 turns. Both require blind review before adoption. Sealed sets remain closed.

| Development input or result | SHA-256 |
|---|---|
| broad.tsv | f5d12bc9a74b1d4dbc41b5562038d6054eccf0dbbb7e7f51f7da778adb7f11ed |
| full.words | df8ef0db344013bdd97c0c6bcc2f3d62f0082bf70d418e1e3c0a5fc4bfae1f3b |
| small.words | a083f2878db9dee00bade62c68e2c7d2c35d48470f89f4cfa7e284587b729700 |
| full.csv | ccb1a218f8accedd6358a1b0abaad986956455c2059245ebe12150de7c0ca1e1 |
| small.csv | 3a45066b262631f9d5d947e3f61358bda5ee9fd5dd9660fb90cf4b6138efaf41 |

**PASS** Chromium on both the release and experiment with live timers and reduced motion, including two rapid replies, a 512-character Unicode answer, exact winner score, and reset during animation. All checks involving messages used temporary minds or controlled data. Public pages were checked with GET only at 1280 × 820 and 390 × 844. Physical mobile keyboards remain NOT RUN.
