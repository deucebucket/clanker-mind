# Work log

## 29 Dec · #113 and #58 · Compare every public association journal page

### 29 Dec · #101 · Compare repeated routes in the live output journal

test system, tools/idle_windows.py with cutoff 1798567521113 and the first and last 1,000 of 8,485 eligible association lines (three or more words, complete triple counts). A gap is a zero observed count for a consecutive three-word sequence. Across all lines in each window the gap count fell from 265 to 256. Distinct wording rose from 911 to 982.

Matching each three-word path once by its first appearance in each window left only 59 shared routes. Three repeated exactly the same wording. Six had gaps both times, 13 gained one, six lost one, 34 had none either time. Restricting to equal lengths and matching cue source left 21 routes, four gained gaps and one lost a gap. These samples cannot separate restart behavior, path selection, changed builds or exposure. A new join can work. The numbers establish neither improvement nor deterioration in coherence.

test system tools/check_idle_windows.py passed generated comparisons through 1,000 records, reverse time order, malformed and review rows, cutoff, duplicate routes, cue changes and invalid windows. Read-only aggregates. No ranking or training changes.
Offline on the test system, draft #103. Combine the frozen confirmed graph with settled local follower sampling and no recent dream seed on the public path. Ordinary sampling is unchanged. An attention checkpoint identifies its lane. Switching lanes discards any pending tip, queue, visited words and last dream. The new simulation runs the journal writer and reader with fixed timestamps, 9,600 ticks, 24 simulated turn interruptions and a bank reload at tick 4,820 during a dream. It saves the cursor, writes the attention checkpoint, reopens the weights and restores attention before continuing. It checks every returned page including evidence, times, order and pagination. The reload is in-process. No live process or chat history is needed.

| Comparison | Events | Dream events | Matched pages |
| --- | ---: | ---: | ---: |
| Large bank alone vs recent overlay plus reload | 9,524 each | 2,193 each | 318 / 318 |
| Controlled topic graph vs 192 synthetic private turns plus reload | 9,600 each | 2,219 each | 320 / 320 |

Both ordinary-search controls differed even without a reload. Counts fell from 9,524 to 9,463 and from 9,600 to 9,176. Large bank median / p99 for an idle step in microseconds was 518 / 855 clean and 945 / 1463 with overlay in the trial, 394 / 613 and 790 / 1710 for the controls. These exclude setup, file I/O and chat contention. All output files and temporary weight overlays were removed.

The raw smaller bank had zero topic links and generated zero records. This failed the nonempty activity check. For the second comparison, only a disposable copy received topic links from 12 authored two-turn exchanges repeated 32 times. No new word order came from this setup. It is a controlled fixture, not independent conversational evidence. An early page counter also counted 133 occurrences of the word “at”. It now counts timestamp fields and verifies the total against actual events.

Reproduce with a fresh private temporary directory in PUBLIC_TRIAL. For the large case supply baseline.words and overlay.words referring to identical settled data and a matched overlay.fresh. For the smaller test use a disposable regular copy of small.words named baseline.words, no overlay files, and set SYNTHETIC=1 TOPIC_FIXTURE=1. Run MIXED_CONTROL=1 cargo test --release -p clanker-mind --bin clanker-mind compare_public_journal -- --ignored --nocapture. Remove the temporary directory after evaluation. The ordinary release suite passed 47 memory unit, 6 recall, 6 storage and 19 binary tests. The ignored fixture ran explicitly above. Strict Clippy passed. Storage checks exercise both handoff directions across 640 steps.

This only covers association outputs on matched schedules. It does not establish privacy for review entries, archives, timing, live worker races, checkpoint changes during a conversation or permanent promotion of private evidence. It does not demonstrate improved conversation. Keep the experiment offline. Dashboard and changelog in #115.
## 29 Dec · #113 · Separate route drift from intentional dream cues

test system, offline route_trial on a frozen 496 MiB bank and a byte-identical copy with a recent overlay. Seven conditions each ran 9,600 three-second ticks from a clean cycle. Compare route words, missing results, link counts, origin, checked and inferred counts, and exact strength bits. Discard all wording. The regular step still uses the existing graph. Only the offline RouteTrial clones the confirmed Company once, before fresh weights are absorbed. This keeps token numbering, neighborhood windows, support and meeting totals aligned, while still letting a separate switch choose a common recent dream cue.

| Change from settled baseline | Waking paths changed / 7,386 | Dream paths changed / 2,214 |
| --- | ---: | ---: |
| Add 64 disconnected private words | 7,386 | 2,213 |
| Same, isolated graph | 0 | 0 |
| Recent overlay without recent seeds | 7,378 | 2,213 |
| Same, isolated graph | 0 | 0 |
| Isolated graph plus deliberate recent seeds | 0 | 2,200 |

The isolated graph without recent cues matched every compared field on both controls. The deliberate arm returned 1,420 paths beginning from recent seeds. These results measure route isolation only. Deliberate recent topics may still appear publicly. The current live word sampler has separate drift (#105). No conclusion about privacy or conversational improvement. Setup cost, memory overhead, a second large graph, public versus private cue policy and end-to-end timing still require evaluation.

The synthetic storage test adds existing-word ties, fresh-only vocabulary and shared edges, interrupts cycles, reloads the bank, and verifies a genuinely confirmed update still changes results. The synthetic marker never appeared in the simulated paths or output. Release passed 47 unit, 6 recall and 6 storage tests, plus strict Clippy. No production engine changes.
## 29 Dec · #111 · Do the corrected counts reach idle wording?

In #103 on the test system, POSITION_TRIAL=1 window_trial compared the previous eligibility count against the positional count. Both arms cache the counts for the lifetime of one immutable snapshot and use the same local window, 4,096 work budget and learned stopping score. tools/report_positions.py compares 2,000 fixed journal routes × four ticks × three walks on each bank. A byte-identical settled bank plus a temporary copy of recent weights added three voice slots. With or without corrected counts, zero of 24,000 raw walks or 8,000 winners per arm changed under that overlay. This says nothing yet about how the routes are chosen. The synthetic test varies 0/1/19/20/21/32 readings, then adds 120 private turns and reloads. It also checks the cached control against uncached selection.

Counting openings changed 3,269 walks and 368 winners on the larger bank, 3,710 walks and 435 winners on the smaller. Both endpoint words were still present in only 3 and 6 winners respectively, unchanged. Swapped sources scored 5 and 4. No silence was recovered on those routes. Contiguous matches against comparison dialogue and 15 books changed from 2,749 to 2,747 and 2,646 to 2,634. A longer output on the small bank matched the comparison material in both arms. Larger bank median search time was 1.312 vs 1.314 ms without recent weights, 2.610 vs 2.611 ms with them, excluding table setup.

PROBE_OPENINGS=1 tried every newly eligible token alone for 32 seeds. On the larger bank, 42 of 55 tokens generated wording. Of 1,760 attempts, 1,344 yielded a supported ending, 455 had all three-word sequences and only 281 had a parsed actor and action. Small bank results were 33 of 40, 1,056 of 1,280, 435 and 292 respectively. Actor and action are weak diagnostics. This is a change in opportunity, with no demonstrated gain in relevance. Do not promote. Release suite passed 47 unit, 6 recall and 5 storage tests and strict Clippy passed.
## 29 Dec · #111 · Include openings inside replies in the exposure audit

The first diagnostic used START and TURN. Looking past those two markers changed the result. Reply sentences after the first start from the preceding punctuation token. The expanded audit counts retained transitions from START, TURN, period, question mark and exclamation point. It subtracts fresh evidence by lexical identity before combining the disjoint opening and interior counts. Reply use overlaps these events, so it takes the maximum rather than adding it. No new sentence storage, format migration, threshold or ranking change.

On the test system the large bank now shows 55 additional tokens reaching the 20-use threshold (45 in the narrower check). The small bank shows 40 (previously 27). Five on each bank have 20 retained openings alone. These figures only test the frequency condition. Pruning can discard rare opening transitions and reduce the totals. This cannot reconstruct lost observations.

The regression matrix checks all three terminal marks, 1/19/20/21/32 exposures, a repeated word across sentences, first and later openings, interior counts, different token numbers in a fresh overlay, reading alongside replies and a packed/reloaded bank. Next compare actual candidates against unrelated private changes and measure relevance before using this counter in selection.
Release passed 47 unit, 6 recall and 4 storage tests. Strict Clippy passed.
## 29 Dec · #101 and #111 · What happens past seven words?

test system, isolated #103 trial. Keep the same local rotation, three seeds and learned end scoring. Replace six extensions with a soft budget of 4,096 candidate/context evaluations per walk and stop before repeating a pair. The trial compares whole prefixes with at least two settled endings. It never publishes or trains on generated text. The control is the local rotation trial, not the live generator.

Use WORK_BUDGET=4096 with the window_trial release example. Supply the same 2,000 output journal metadata rows (first four columns only), four ticks per route per bank. Save temporary results as full and small next to cues, run tools/report_budget.py with that directory, both.txt and the 15 comparison books. The overlap check now follows the entire target beyond seven words. Rotated controls replace the first cue within inference strata and keep wording fixed.

| Measure / 8,000 | Full short | Full budget | Small short | Small budget |
| --- | ---: | ---: | ---: | ---: |
| Voiced | 7,999 | 8,000 | 8,000 | 8,000 |
| Mean words voiced | 4.20 | 4.57 | 4.45 | 5.11 |
| Distinct | 6,896 | 6,913 | 6,898 | 6,929 |
| Any unseen triple | 2,135 | 2,197 | 2,323 | 2,389 |
| Both endpoints | 2 | 2 | 3 | 7 |
| Rotated source with endpoint | 5 | 5 | 6 | 6 |
| Exact normalized contiguous matches | 2,774 | 2,723 | 2,709 | 2,617 |
| Median / p99 microseconds | 430 / 675 | 1391 / 1988 | 378 / 613 | 1257 / 1925 |

Full bank produced 658 longer than seven (maximum 15), 447 with an unseen triple, none containing both endpoints. Smaller bank produced 1,176 (maximum 16), 733 with unseen triples and five containing both endpoints. No long output matched the comparison texts in full. This does not establish originality. Inspection found unfinished clauses even at learned endings. No reliable separation from rotated cues. Keep offline. Next, test whether a candidate can carry the relation through a full clause before ranking it.

The first unit run also revealed that a word seen only at the beginning of reading material can have 32 opening transitions but zero eligible uses. The regression test keeps that failure visible before supplying interior evidence. OPENING_AUDIT=1 identified 45 and 27 tokens below threshold despite at least 20 combined observations. See #111 for limitations. Release memory suite and strict Clippy passed after separating the two checks.
### 29 Dec · #101 · More variety, still little relationship coverage

test system read-only snapshot. Run python3 tools/idle_windows.py PATH_TO_OUTPUT_JOURNAL 1798561658211. The first and last 1,000 complete triple records had 911 and 982 distinct wordings. Distinct routes also rose from 922 to 987. Across the 6,585 eligible records there were 2,818 wordings, 453 seven-word results and just one containing both endpoints. That one was “colors and see”, which still leaves the relationship unclear. Exact word overlap is only a diagnostic.

Taking the earliest occurrence per common route in each window gave 83 pairs. Five kept identical wording. Zero expressed both endpoint tokens in either window. Unseen triples occurred in 14 early and 19 late records on those routes, versus 265 and 252 in the unmatched windows. Ticks, builds and bank state vary. This cannot isolate a weight change or establish improved grammar.

For the rustling example, the path had zero inferred links. The three-word supports were 16, 2, 0 and 7. A strong final pair (364 endings) coexists with a weak join. Live generation tries six extensions after its anchor and the store and decoder both reject longer fragments. This particular output stopped at six words. Test completion against whole-clause obligations and route evidence, including short controls, under bounded work. Do not treat longer or more familiar output as a success by itself.

## 29 Dec · #105 · Does the thought change for a reason?

test system, offline on #103. The same 490 public paths and estimated ticks reproduced all 490 winners with recent weights, only 50 without them. Changing only the token table range used for sampling from 45,517 to 45,514 kept 50 matches. The reverse control recovered 484. The first local implementation kept fresh counts out but failed after an unrelated lesson renumbered the vocabulary. The revised experiment rotates by rank among settled followers, excluding fresh edges before applying each search window. The production code path still uses the original range.

Run the release window_trial example with four columns of public journal metadata on stdin, including the path in column four. Supply 2,000 valid paths separately to the same settled bank with and without recent counts and a smaller independent bank. Keep the outputs in temporary storage as recent, baseline and small. Run tools/report_windows.py with that folder, the comparison dialogue and fifteen comparison books. CHECK_WALKS=1 enables the second schedule and raw walk comparison. These are simulations conditional on a fixed route. Neither candidate selection nor the source comparisons establish intent or comprehension.

| test system measure | Live rule | Trial |
|---|---:|---:|
| Winners changed by recent weights, 8,000 trials | 7,127 | 0 |
| Distinct winners with recent weights | 6,537 | 6,635 |
| Both endpoints present | 1 | 5 |
| Unseen triple present | 2,156 | 2,258 |
| Contiguous match of at least five words | 58 / 2,618 | 66 / 2,656 |
| Earlier window, changed walks out of 24,000 | 23,992 | 0 |
| Earlier window, changed winners out of 8,000 | 7,153 | 0 |
| Earlier window, both endpoints present | 5 | 3 |
| Earlier window, contiguous match of at least five words | 53 / 2,639 | 60 / 2,624 |
| Earlier window, recent bank median / p99 microseconds | 682 / 1,256 | 897 / 1,631 |

The smaller bank had more unseen triples with the trial on both windows (1,945 to 2,293 and 2,009 to 2,488). One trial winner on the earlier full bank lacked two recorded endings. The trial walks longer follower lists and has no latency guarantee. Keep it offline. Release tests passed 43 unit, 6 recall and 4 storage tests, including same-size crowding, added vocabulary, restart, confirmed relevant learning and unrelated confirmed growth. No stored phrases or live bank writes.
One file to read, or to send, for what Clanker Mind is, what was measured, and what did not work. New entries go on top. Every number here was measured; where it was measured is said beside it.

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

## 2026-12-29 · What decides between drafts (#62)

**PASS for explanation.** Each draft exposes the 14 signed contributions in the order the scorer adds them. The new sum is tested against the old one bit for bit. Select a draft to compare it with the chosen one, or select the winner to compare with the runner-up. The visible difference uses four-decimal server scores. Individual contributions are rounded separately for display.

**FAIL for the proposed ranking changes.** An opener and a question together gave the greeting-only response a 0.997 point topic advantage over a direct answer with a return question. It trailed by 0.514 on answering and 0.139 on emotional fit. The frozen score gap was 0.254. Live totals cannot be reconstructed from the text alone.

Two separate comparisons on the 5,362 development rows. Each row has one recorded response and nine alternatives. Columns show the count of correct first choices, then gains/losses from the change. The trials preserve ties as failures for the recorded response.

| Trial | 496 MiB | 147 MiB |
|---|---|---|
| Frozen, discount current words repeated by the draft | 1,996 → 1,906 (20/110) | 1,038 → 1,038 (0/0) |
| Frozen, remove all topic evidence | 1,996 → 1,405 (107/698) | 1,038 → 1,038 (0/0) |
| Frozen, use only earlier lines for the topic | 1,996 → 1,854 (148/290) | 1,038 → 1,038 (0/0) |
| Sequential, learn current topic ties after ranking | 2,198 → 2,123 (15/90) | 2,016 → 1,661 (42/397) |

The frozen test uses the subject including the current line without updating the topic graph. The experimental discount removes direct and indirect support from current subject words for a repeated word. An older mention of the same word cannot be separated. Of 116 question greetings in the larger run, it gained zero and lost three. Across 537 generated draft pools on the larger copy it changed 53 winners. Mean length shifted from 6.41 to 6.28 and mean recitation proxy from 0.1693 to 0.1676. Removing the topic changed 184 winners and removing agreement changed 252. On the older copy the topic variants did not change a winner. Agreement changed 281. These are changes, not preferences.

The sequential test updates only the conversation graph in development row order. Both sides see identical previous updates. The active ordering learns a new tie from the current remark before evaluating the drafts. Deferring that update corrected the isolated example on a disposable server but lost one of the 116 question greetings with no gains. No ranking change is enabled. Blind quality, exact copying and generalization to fresh conversations remain INCONCLUSIVE. The sealed tests were not used. Next compare whether the question was answered on the same draft pools while preserving appropriate repeated subjects and measuring unrelated follow-ups separately.

Reproduce from the development inputs on private copies with engine f021c82. These commands produce numeric reports only. Use the same broad.tsv and frozen weights identified in the learning experiment, SHA-256 prefixes f5d12bc9, df8ef0db and a083f287.

```sh
cargo build --release --example topic_trial --bin clanker-mind
for size in full small; do
  for mode in reference drafts timing; do
    target/release/examples/topic_trial "$size.words" clanker broad.tsv "$mode" > "$size-$mode.csv"
  done
  python3 tools/topic_report.py broad.tsv "$size-reference.csv" "$size-drafts.csv" "$size-timing.csv"
done
```

## 2026-12-29 · Test capacity (#63)

**PASS** on two isolated full-size processes. With 18 seeded synthetic turns each, two runs took 40.25 seconds serially and 21.60 seconds together. Average request times by run were 0.65/0.61 seconds serially and 0.65/0.66 in parallel. Four queued runs with two workers took 44.57 seconds. All eight runs agreed on the hash of every reply object. The peak resident high-water mark of each Rust child was about 1.89 GiB, excluding the engine child and filesystem cache. One initial serial attempt had a startup error with no retained cause. Retried with a frozen executable and disk-backed temporary directories. Single comparisons under shared load do not guarantee a speedup. A single answer did not get faster. No higher concurrency was qualified.

Use disk-backed temporary storage and a low priority scope. Each process requests a kernel-assigned loopback port and has a separate disposable copy without prior state. The queue bounds independent workers within one invocation. Schedule shared writes, promotions and deployments separately. No production URLs or live sidecars.

```sh
mkdir -p scratch
TMPDIR="$PWD/scratch" systemd-run --user --scope -p CPUQuota=230% -p CPUWeight=idle -p MemoryMax=5100M -p MemorySwapMax=0 nice -n 19 ionice -c3 python3 tools/brain_lanes.py --weights full.words --lanes 4 --jobs 2 --turns 18
python3 -m unittest discover -s tools -p test_brain_lanes.py
```

## 2026-12-29 · Full inputs and whole answers (#65)

**FAIL against role reversal.** Run `cargo run --release --example context_trial -- full.words clanker` on the 496 MiB frozen development copy. This passes the complete text, including the question, into the engine, subject and cue. It compares the existing answering term on two complete competing answers, then independently generates and selects from actual drafts. It uses no chat history, per-turn training, fact override or prior-draft penalty.

| Construction | Correct answer-fit choices | Both directions correct | Changed free winner |
|---|---:|---:|---:|
| Single sentence | 8/16 | 0/8 | 1/8 |
| Transfer between people | 8/16 | 0/8 | 2/8 |
| Explicit negation | 8/16 | 0/8 | 2/8 |
| Correction | 8/16 | 0/8 | 0/8 |
| Paraphrase | 8/16 | 0/8 | 0/8 |
| Evidence before distractors | 8/16 | 0/8 | 0/8 |
| Evidence after distractors | 8/16 | 0/8 | 0/8 |

No ties. No free winner exactly matched the reference. Among the longer prompts the Jerry answer scored −0.78818753 and the Brian answer −0.79053168 either way. A different free answer does not establish understanding. Short synthetic passages do not test sustained multi-turn planning.

**PASS for local learning, FAIL for contextual discrimination.** Run `cargo test --release -p clanker-memory --lib saying_learning -- --nocapture`. Begin with four equally exposed lines, train one 24 more times. Sum all eight smoothed word-order log scores from Voice::joins, including the closing mark. This diagnostic includes the opening join even though reading alone trains START and chat uses TURN. It is distinct from the final draft score. The target and alternative went from −22.911913 each to −14.179872 and −18.286493. Two unrelated controls went from −23.600264 each to −19.024977 and −23.131598. The same 4.106621 margin survives the wrong opening.

## 2026-12-29 · Idle output and visible evidence (#10, #11, #59)

**PASS on frozen weights.** Run `cargo run --release --example reflection_trial -- full.words`. Across 2,000 deterministic ticks there were 2,000 supported paths, 1,132 distinct paths and 2,000 distinct voiced fragments. Memory-only p50/p95/max measured 269/342/930 microseconds. Diversity cannot establish meaning. The rotation test initially lacked unrelated background mass, which made the intended hub less informative than other valid paths. Adding unrelated observations restored the intended contrast.

The worker skips busy periods, probes up to 64 starting words, explores at most eight eligible starts and 512 two-link paths, drops the mind lock before persistence and never teaches from its output. It discounts fresh observations and avoids rare words. This reduces exposure risk without guaranteeing that an individual word or combination cannot recur. The shared append-only log is a separate output, excluded from learned-state snapshots. It uses stable byte positions and bounded reads. No automatic expiry. At one 100-byte record every three seconds this is roughly 1.05 GB per year.

**PASS on Chromium.** Two independent visitors saw the same generated fragment. Local pause left the second browser updating. The unsent chat draft survived changing views. Pagination and restart worked with an extended test journal. The full weights had an identical digest after both runs. Ten viewport sizes and both motion settings cover the mechanical display, the new tab, real chat and score details. The UI distinguishes grammar from emotional classification and marks the parser's uncertain positions. A clear tag is a parser judgment, not measured accuracy.

## 2026-12-29 · Looking ahead (#65)

**INCONCLUSIVE. Predictor disabled.** Run `cargo run --release --example forecast_trial -- clanker ctx_dev.txt` on the pre-existing development conversations. 400 distinct dialogues of 3–5 turns. Each was held out as a unit in one of five folds. Every prefix with at least two turns and an observed target contributed a forecast for that horizon. The trial reads complete remarks and uses only their seven VADUGWI coordinates. It compares a training mean, the latest turn, and the latest turn plus the average of all earlier readings. The last two use ridge regression with fixed penalty 1 on centered and scaled inputs. Coefficients and examples disappear at exit.

| Horizon | Cases | Mean RMSE | Latest | Plus earlier | Folds better | Paired interval for change |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 1,065 | 33.4477 | 33.1983 | 33.0186 | 4/5 | −0.4022 to +0.0350 |
| 2 | 665 | 33.0023 | 32.8697 | 32.9517 | 2/5 | −0.0984 to +0.2652 |
| 3 | 267 | 34.7578 | 34.8796 | 35.0813 | 2/5 | −0.3020 to +0.7749 |

RMSE in the engine's byte units across seven axes. Paired 95% percentile intervals resample 5,000 groups of whole conversations with fixed out-of-fold predictions. Every interval crosses zero. Two tests verify that changing the future leaves input features unchanged and altering the held-out outcomes cannot change learned coefficients. The study forecasts observations, not the causal effect of choosing another reply. It does not measure factual reasoning. Compare richer ordered role and goal state before enabling any multi-turn planning.

Release cd2ccb6 on the test system passed 111 workspace tests, no failures or ignored tests. The final page edits passed a further server test run, strict workspace Clippy and real Chromium checks. All four public pages/data responses and the illustration matched build inputs. Two public browser sizes showed the same latest path and fragment through read-only requests. A transient 502 during the container switch cleared when the new service came up.

## 2026-12-29 · Connected idle time, naps and decision reviews (#66)

**PASS for repeatability and structural evidence. Meaning and benefit to future replies remain open.** See [processes and limits](docs/cognitive-processes.md). Run `cargo run --release --example idle_day -- full.words` on a frozen test system development copy. Repeat with the argument `reinforced` after the path, with the older graphless store and with a nonexistent file. Each simulated day compares two independent cycles on the same unmodified memory for 28,800 three-second steps. All 115,200 pairs matched, including missing results. No live visitors or sealed evaluation sets were used.

| Condition | Voiced | Episodes continuing a path | Dreams | Recent cues | Repeated fragments | Supported endings |
|---|---:|---:|---:|---:|---:|---:|
| Frozen | 28,579 | 19,787 | 6,553 | 0 | 5,347 | 28,579 |
| Reinforced in RAM | 28,555 | 19,776 | 6,537 | 5,755 | 5,318 | 28,554 |
| Graphless or empty, each | 0 | 0 | 0 | 0 | 0 | 0 |

On frozen weights 221 checks were silent. Of 6,642 nap steps, 89 were silent. The longest thread was 16. In-memory p50, p95 and p99 were 440, 652 and 749 microseconds, excluding persistence and network. In the first 2,000 steps of the previous sampler, two fragments had a path word, 334 used supported adjacent pairs throughout, and none did both. The new sampler did both 1,979 times. An ending counts when the last pair led to punctuation at least twice. All word triples had prior support in 20,870 fragments. No score checks truth or full meaning.

A single continuation with learned stops repeated 1,849 fragments and had 27,906 supported endings. Comparing up to three candidates improved endings but raised repetition to 18.7%. This changes only idle output. Monitor the growing output journal separately. No fragment trains the mind. Future work needs blinded judgments of whole thoughts and a matched overnight trial before any dream changes learning or ranking.

The test system passed the workspace release suite (123 passed, zero failures or ignored). After refining idle selection, 39 memory and 16 server tests passed again with strict release Clippy across all targets. After a release build, run tools/check_ui.py, tools/check_thoughts.py, tools/check_dreams.py and tools/check_reviews.py with Python Playwright and the path to a disposable development store. Chromium covered ten viewport sizes, both motion modes, shared updates, pagination, restart and private drafts. An unattended 73-second trial received chat in a nap in 0.48 s, returned to idle after 2.24 s and saw a worst reflection read of 1 ms. Four interleaved participants with one reset produced three independently verified prediction errors. No synthetic feedback, duplicate reviews or test conversation text appeared in the log. Idle work left learned file digests unchanged. A simulation cannot establish overnight service stability.

## 2026-12-29 · Learning from complete input and exposing evidence (#67, #68)

**PASS for separation of training paths. Partial for detection. No autonomous clarification or change to ranking.** The review requirement covers teach, tutor, trial, startup imports and the private reading form. The operator confirms that the material contains complete sentences in context. An attestation cannot guarantee the truth of that claim. Web chat still updates topic links, word evidence, facts and listener estimates. It is excluded from direct grammar, voice, shape and ending learning. Existing learned state was preserved.

On the test system, run the training_audit example in talk mode on the archived nine/heard.txt. Its 621,108 turns and five companion titles match the historical build log. There is no complete provenance for every live weight. Of 79,075 conversations, 54,441 passed intact. This retains 400,921 turns. The 1–3, 4–12, 13–29 and 30+ word bands went from 25,583 / 250,584 / 267,789 / 77,152 to 16,553 / 166,581 / 173,358 / 44,429. The gate held back 24,634 groups. One suspect turn excludes its group. Separately, lessons mode kept 857 of 2,641 groups from lessons345678.txt and book mode found 23,112 passages in five novels. These counts are screening results, not a rebuild or human accuracy labels.

The first filter discarded word associations, misread sentence-final adverbs and split a capital A initial. The recall tests, vague questions and a wrapped prose case caught those errors. The coded listener benchmark now explicitly ends the artificial question and answer with punctuation, keeping the original 20 worlds, 200 visitors per world, restarts and error bound. A 50-case stress probe kept all 20 short and varied complete controls, excluded 10 clear cutoffs and 10 unpunctuated informal replies, and incorrectly kept six of ten clipped examples with artificial periods. This is why a structural screen alone cannot approve training material.

133 release workspace tests passed on the test system. After the review controls, strict Clippy and the real CLI/Chromium checks passed. With the release examples and server built, tools/check_ingestion.py compares two runs of teach and tutor. 28 complete conversations against the same set with 112 rejected groups, a clipped book tail and a damaged comparison gave byte-identical words, fresh and mind files. Unreviewed imports were refused. A separate memory test compared the serialized voice and role weights over 150 unreviewed chat turns and restart, and verified that new word associations survived.

`tools/check_inquiry.py` uses frozen development weights on loopback. All 144 probes across 12 topics kept the highest-scoring reply. Of 84 gap probes, 24 had at least one generated interrogative sharing a topic word, 50 such drafts in total. No semantic relevance claim. Real browser checks covered resets, two inquiry layouts, ten UI sizes, motion, shared thoughts and numerical review. The latest unattended nap trial took 0.58 seconds for a private reply after 73 seconds without viewers. GET checks of release 4f8981e showed connected paths, dreams and 300 ordered historical observations.

The journal now distinguishes inferred word-web links, learned adjacent pairs and overlapping triples. Older entries omit unavailable triple evidence. The training_audit sequence mode on frozen memory verified counts [6] and [7, 2, 451, 15] for the two owner-reported outputs. Neither pair weights nor counts for all overlapping triples establish that a whole phrase is original.

## 2026-12-29 · Context, personal facts and fresh minds (#47, #65, #69, PR #70)

On the test system the previous store could return “You are the.” after an incomplete statement about a relative. The new key keeps one relation and attribute under the owner. The recall test exercises six answers and four unknowns per owner, 48 owners before and after reopening, plus an outsider. It covers overlapping names, an incomplete value, denial and correction. It cannot distinguish two siblings in the same role, bind aliases by inference, or undo historic misattributions. A full development copy returned Jerry, Mary, sick and fishing for four separate queries and supplied no such fact to a second participant.

Run the release anchor_trial example once per mode with separate fresh scratch directories. Supply a frozen development .words file as the third argument for incumbent and adapted. Each run uses 48 unseen questions after initialization, 24 short and 24 long. A hit contains the assigned place and no other invented place. Exact repeats ignore capitalization and check only the additional lesson. Ordinary starters use 432 turns. The lesson uses 1,296 turns with 24 object and place pairs. No visitor memory or shared output is a source.

| Mode | Direct top links /24 | Recalled /48 | Short /24 | Long /24 | Exact repeats /48 |
|---|---:|---:|---:|---:|---:|
| empty | 0 | 0 | 0 | 0 | 0 |
| basic, incumbent | 0 | 0 | 0 | 0 | 0 |
| lesson, reversed, primed, volume | 24 | 48 | 24 | 24 | 48 |
| split, split-reversed | 0 | 0 | 24 | 24 | 48 |
| split-primed | 0 | 0 | 24 | 0 | 48 |
| adapted | 24 | 48 | 24 | 24 | 0 |

Across 528 probes only the empty bank was silent. In lesson mode each object had 54 observations with 27 shared appearances and a mean normalized link of 0.6776. Separating object and place across speakers removed direct links. Reply patterns could still reconstruct whole training answers. The adapted copy kept its existing word groups during incremental teaching, since sorting afresh on a tiny corpus clears old shape counts. It started with 44,531 words and finished with 44,579. Training and reopening took 13.34 seconds versus 0.56 for lesson mode, excluding initial loading. The split result and the different grouping procedures prevent a conclusion about generalization. No new starting weights were adopted.

Run context_timing with the pinned engine. Three passes reading both perspectives of generated 2–6 sentence turns took 0.046–0.048 seconds for eight, 0.200–0.237 for 32, 0.871–0.884 for 128 and 3.321–3.526 for 512. The benchmark compares streaming sums with recomputation. The UI uses the participant side only. The memory test checks the last eight and final seven-axis mean for 2,048 turns.

Run tools/check_context.py and tools/check_web.py with a disposable development source, and tools/check_sarcasm.py with the frozen engine directory. Four readings of death held settled counts and base links fixed. The lighter situation scored higher on 10/12 pairs. A lost dog and an illness followed by recovery exposed errors. Four of 24 replies crossed neutral, which can indicate comfort or mismatch. Of 18 matched pairs, sincere praise scored higher 16 times. Three sarcastic and two sincere messages returned a structural inversion. Nine and two respectively raised a penalty flag on at least one internal pass, including passes that may be dropped. These 68 constructed inputs include 32 other controls. This is insufficient to switch the scorer.

## 2026-12-29 · Private review and running version (#72, #73)

The owner clarified that the no-sentence constraint governs learned memory and response selection. Removing the separate transcript in #58 lost useful evidence. Restore private owner review under the existing log option. Show the answering build at the top and compare the version of the served page with the running backend on each state update. The update banner clears when the builds agree. A separate identifier records the starting weights. Neither identifier describes every later in-memory change.

The archive stores original drafts and component scores alongside each turn. Owner reviews use UTC day and append offset, including after a restart. A subsequent numerical comparison can point back to one decision privately. The public journal carries only the numerical comparison. A supplied transcript can restore missing wording separately without fabricating the lost candidates. Legacy string drafts have no scores. Count-only records remain unavailable without an independently matched supplement. Keep the 90-day read window, cleanup on new daily files, and the existing 50 MiB daily log threshold. A logging failure can leave a gap while chat continues.

PASS on the test system using disposable copies of the frozen development weights. Run cargo test --release --workspace (138 tests on the initial implementation). After adding the final review linkage and header, rerun cargo test --release -p clanker-mind --lib --bin clanker-mind (32 tests) and cargo clippy --release --workspace --all-targets -- -D warnings. Formatting and diff checks passed. Use Python with Playwright Chromium and pass the development word file as argument to each script.

- tools/check_archive.py passed authorization, original scored drafts, numerical follow-up, review link, older formats, safe rendering, paging, mobile and desktop, owner preference and restart. Unit coverage includes 125 records over three days.
- tools/check_reviews.py passed four interleaved speakers, three independent error calculations, reset, journal separation, duplicate prevention and restart.
- tools/check_ui.py passed ten viewport sizes in both motion modes, simulated build drift and reload, 76 dashboard comparisons and the chat controls.

NOT RUN automatic training from owner feedback (#4). Reply quality and filler loops remain open in #62. No scoring or weight policy changed. Roll back to 093e07b for the prior server, retaining the existing private data and sidecars. That version resumes numeric-only logging.

## 2026-12-29 · Mechanical brain and conversation layout (#74)

At 1280 × 820 the original 60% instrument pane left 512 px for chat. The running path count touched the clock. The revised panel reserves up to 47% on ordinary desktops with a 350 px minimum and 780 px cap. At that viewport it gives the conversation about 678 px. Phones use 30% of the viewport height for the brain with bounds for short and tall displays. The new-chat action sits alongside the tabs. The mechanical bearings stay registered to the image. Screen-space labels and connector ends fit around them. Selected readings scroll independently, and the graph and evidence occupy separate rows.

Run tools/check_layout.py with Python Playwright, a frozen development word file and an optional screenshot filename prefix on the test system. The initial run exposed 17 views with clipped graph words or overlapping evidence. Visual inspection also caught a malformed compact decimal, unreadable short-window labels and a partial third line. PASS after correction for 18 sizes × 4 views with a real embedded page, synthetic large readings, long words, 24 drafts and expanded evidence. The test selects the long node and checks that its full text survives. The 320 px reset restores the empty view. The test uses a disposable copy and does not send any visitor text.

PASS tools/check_ui.py for both motion modes, ten sizes and 76 dashboard comparisons. PASS tools/check_web.py for all three layers, geometric separation, keyboard selection and Escape at 1280 × 800 and 390 × 844. Physical keyboards and other browser engines NOT RUN. Rollback is the UI from 39af71e. No change to engine, learning, ranking, memory, feedback, background cycles or response timing.

## 2026-12-29 · Release history and experiment results (#77)

GET /changes shows the serving build, dated release history, and lab results. Chat, Tests and About link to it. The dashboard now distinguishes recall from draft and winner coverage (#62) and reports the accelerated dream comparison (#76). Neither trial changes ranking or learned weights on the site.

PASS on the test system with disposable weights and Chromium. All 72 layouts, ten sizes in each motion mode, 76 dashboard comparisons, release navigation, build match, empty data, chat controls, 32 mind library and server tests, workspace release clippy with warnings denied. Inspected the release page at 390 × 844 and 1280 × 820. Other browser engines untested. Revert to f6e6670 to remove this presentation change. No data migration.

## 29 Dec 2026 · Live flow and a browser-only scoring graph (#80)

The server observes the real read, state, topic, recall, fact, drafting, choice and learning boundaries. It omits drafting on the direct fact path. Request-scoped samples contain phase names only. Completed intervals are elapsed microseconds up to the next boundary, including intervening work. The reply arrives independently of the trace. Background indicators come from the existing public worker. The memory map documents storage, retrieval and missing connections. The numerical mood interpretation is a display estimate with inspectable inputs.

The starter graph adds 14 signed terms in server order. Build accepts a validated acyclic graph of score sources, mixers and a winner. Only that configuration is stored in the browser or exported. The graph cannot alter the shared mind. It does not generate candidates, teach itself or replace the full engine.

Release workspace clippy denied warnings. 84 library, binary and example tests passed. The first server test caught a forbidden event assignment spelling in the page. It now uses an event listener. Chromium checks covered the original 72 layouts, 76 dashboard comparisons, ten chat widths in both motion settings, 3 web layers at desktop and phone widths, private review, votes and restart, and four interleaved participants with independently checked forecast errors. Flow checks compare the starter with exact Rust totals, change the local winner, construct a graph from scratch and cover 12 viewports × 3 views × 2 motion settings. Local Playwright initially hit a CSP restriction in a string-based wait. Locator assertions replaced those waits without relaxing page policy. Inspected 320, 390 and 1280 px captures. Physical phones and other browser engines untested. Rollback to 58a89c0 needs no data migration.

The dashboard includes #62's separate failed search trial. This release changes neither production learning nor ranking.

## 29 Dec 2026 · Sentence structure and idle wording (#85, #66, #84)

The dashboard links [Joachim Lambek's 1958 paper and the scope of the experiment](docs/sentence-structure.md). Reproduce the structural check at 4a87070, the idle comparison at e5a96a4 and the source audit at ec31481 on the isolated experiment branch. Counts on /tests are development results only. These pages ship no learning change.

- 331/333 positive synthetic structural comparisons on each frozen bank, dominated by two verbs. Eight controls yielded no frames. FAIL for an embedded clause and a modifier read as an actor. Question and ambiguous analyses scored separately.
- In 9,600 simulated ticks on full development weights, 632 seven-word outputs included one contiguous match against nine/heard and five novels. Compare normalized words within a turn or source paragraph. The archive is incomplete. Of 331 outputs with every triple present, 330 had no whole match. Small weights produced no eligible graph activity. INCONCLUSIVE on meaning.
- The source audit read 136 distinct EPUB paths without keeping book text. 103 distinct prose streams reached the paragraph comparison. 120,444 candidate paragraphs, 220,065 held. NOT RUN for learning or independent source review.
- PASS for formatting, strict workspace Clippy, 84 release unit and example tests and 16 Chromium page views from 320 to 1920 pixels. Visually inspected 390 and 1280 pixels. Reproduce with tools/check_structure_dashboard.py. No sealed sets were opened.

## 29 Dec 2026 · Where the idle voice loses the path (#101)

**FAIL for selection alone.** On the test system, build the release example idle_focus and pass each frozen .words path separately. At 9,600 simulated steps the 496 MiB development copy produced 9,519 paths. The smaller baseline and mixed book copy each yielded zero paths, so generalization remains unmeasured. No change to live generation, weights or rankings.

| Both endpoint words appear | Selected | Any of three | Before learned stops | Nine candidates across rotations |
|---|---:|---:|---:|---:|
| Awake, fallback (2,508) | 2 | 3 | 8 | 6 |
| Awake, inferred (4,827) | 0 | 1 | 1 | 7 |
| Dream, fallback (1,107) | 0 | 2 | 4 | 3 |
| Dream, inferred (1,077) | 0 | 1 | 1 | 1 |
| All (9,519) | 2 | 7 | 14 | 17 |

Shifting the first word by half the rows within each stratum, keeping the last word and drafts fixed, yielded 2 selected and 11 available matches. These sparse observations give no evidence that the generator expresses the relationship. The alternate rotations change the starting cue and preserve the original evaluation targets. All 17 matches there had at least one observed ending. This does not establish grammatical closure. The raw walks include incomplete text and serve only to locate losses. Test how full-path evidence can guide draft construction and compare against unrelated routes before considering ranking changes.

## 29 Dec 2026 · Questions built from settled transitions (#101)

**FAIL for production.** In an isolated run on the test system, idle_inquiry built a question graph from observed, settled transitions. It searched from both ends using observed opening and question-mark costs. The guided condition discounted transitions involving the middle word or an earlier word pair associated with it. A work budget bounds expanded states. The experiment does not truncate questions or add missing words. Rerun the release example with the frozen full bank, 9600 ticks, the development conversation file and the five source novels. The final source comparison uses normalized contiguous words within a turn or paragraph and never updates the graph.

| Condition | Drafts over 9,519 paths | Structural checks passed | Contiguous archive matches among passes |
|---|---:|---:|---:|
| Both endpoints | 2,416 | 112 | 3 |
| Both endpoints with bridge guidance | 2,272 | 106 | 3 |
| Shifted starting cue with guidance | 2,206 | 94 | 8 |
| First edge | 2,884 | 168 | 20 |
| Second edge | 2,831 | 159 | 17 |
| Shifted first edge | 2,792 | 127 | 11 |
| Shifted second edge | 2,795 | 139 | 6 |

Checks required a detected actor and action, question and closed boundary, no duplicate word and evidence for every fourth word somewhere later than the first pair of each four-token window. The latter includes boundaries and allows intervening words. These are weak proxies. Of 2,272 guided drafts, 603 exceeded twelve words. Only five contained the middle cue. Four paths passed both edge checks compared with one shifted control. The archive can miss matches from other sources.

Inspection exposed incompatible actions, bad agreement and invented premises even after screening. A preliminary run failed a triplet assertion when revisiting a joining node. Reconstruction now skips only the initial overlap. The full rerun checked every generated pair, triple and terminal mark. Overlap alone cannot justify scoring or learning changes. Next compare predicate and quantity roles across entire questions and test credit on corrected contrasts (#4).
