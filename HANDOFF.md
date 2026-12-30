# Clanker Mind: handoff

Updated 2026-12-30. Start here. [README.md](README.md) says what this is, [WORKLOG.md](WORKLOG.md) holds every measurement, failures included, and the [issues](https://github.com/deucebucket/clanker-mind/issues) hold the open work.

## Start here · 30 December 2026

**Live build `0.1.0+29d123d1`.** The [tests](https://clanker.deucebucket.com/tests#role-school), [changes](https://clanker.deucebucket.com/changes#lab) and real README exchange are current. The [versioned Lambek–VADUGWI v0.3 guide](docs/lambek-vadugwi.md) separates the deployed math from experimental work. Preserve that distinction when updating it. The research prompt links to the guide on main.

**Goal still open.** Build a deterministic learning conversational mind. Preserve VADUGWI, the word web and learned weights. No scripted replies, sentence banks or reversible sentence encodings. Keep private conversations separate. An imagined event cannot corroborate itself. Prioritize visitors over background work. Behavioral gains cannot establish subjective experience.

**Resume from [draft #82](https://github.com/deucebucket/clanker-mind/pull/82) at [01e912bf](https://github.com/deucebucket/clanker-mind/tree/01e912bf9b5528eeffa42a8aff2c76f89db06e70).** This branch includes experiments that failed. Keep it isolated. The other four draft PRs cover feedback, idle focus, operands and question scope. The [archive](docs/experiment-archive.md) gives branch-independent source revisions. Run `python3 tools/check_trial_archive.py` before any cleanup. A private restore-tested backup also exists. No branch cleanup is required to resume.

1. **Finish the comparison.** On an isolated test worker, build the frozen example as in the [guide](docs/lambek-vadugwi.md). Run `python3 tools/audit_role_swaps.py "$BIN" "$BANK" clanker` on the larger disposable copy. The baseline finished. The restricted-reader half stopped during wrap-up. Record the comparison and hash check under [#65](https://github.com/deucebucket/clanker-mind/issues/65). Do not run probes through public chat.
2. **Follow the missing role into generation.** A live chat retrieved Alice and answered about toughness. Both offline baselines missed the explicit name throughout the final pools. The shadow reader can separate sources, states and causes but still treats some physical descriptions as possible emotions. Connect only supported roles to experimental search. Test denials, quotes, ambiguous names, corrections, permission changes and unrelated controls. Keep complete short replies eligible.
3. **Separate availability from ranking.** See the [factor comparison](https://github.com/deucebucket/clanker-mind/issues/210#issuecomment-8213077897) and [latest measurements](WORKLOG.md). Reserving a single topic slot did not fix the winners. Check relation correctness in every pool before tuning agreement. Track copying, emotional fit, latency, cross-chat leakage and independent conversation families. Keep the sealed final sets closed.
4. **Review learning after rest.** [#215](https://github.com/deucebucket/clanker-mind/issues/215) reproduces the loss of varied observations between lessons. The isolated school accepts reviewed word-role evidence with correction and withdrawal. Independent origins still require review. Test transfer into real answers before considering live use.

## Comparing faculties after the baseline

Finish step 1 above first. Then use [#222](https://github.com/deucebucket/clanker-mind/issues/222) to register the comparisons **before** tuning. Steps 2–4 above supply the grounding, selection and learning checks. Use the [isolated queue](https://github.com/deucebucket/clanker-mind/issues/63) and record which channels each bank actually has. The two v0.3 documents are separate proposals. The repository guide records our experiments. The independent Claude review proposes detector conditions and per-person readings. Its reported benchmarks still need replication. No combined v0.4 has been adopted.

| Work | What the next contributor must establish |
|---|---|
| [#220 · Detector audit](https://github.com/deucebucket/clanker-mind/issues/220) | Measure which detectors help each axis and when a flag should affect the score. Preserve danger signals. |
| [#221 · Participant roles](https://github.com/deucebucket/clanker-mind/issues/221) | Keep who feels something, what caused it, whom it concerns and how the listener reacts distinct. Follow those roles into generated answers. |
| [#222 · Six configurations](https://github.com/deucebucket/clanker-mind/issues/222) | Compare production, repository v0.3, independent v0.3, their combination, simple word forces and competing interpretations. Label unbuilt arms. Measure each faculty separately before judging combinations. |
| [#223 · Specialization and cost](https://github.com/deucebucket/clanker-mind/issues/223) | Vary practice, retained evidence and computation independently. Compare full and selective activation with equal budgets and a separate unrestricted reference. |

A large design can have a small cost on an ordinary turn. Measure **capacity** (retained knowledge and dormant memory), **activation** (which faculties ran, steps, CPU and latency) and **benefit** (what gets worse when that faculty is removed). Test math, puzzles, dialogue and mixed tasks after matched practice. A component that loses overall may still help a specific task. Keep it for that task only if the gain survives unseen cases, correction and cost checks. Record failures alongside wins. No learning from repeated speculation.

The earlier development comparisons below are historical. They do not certify the current experimental branch.

## In one minute

Clanker reads how a sentence lands as seven emotional coordinates (VADUGWI) by plain, traceable math. The mind uses that math to learn words and their weights from what it hears, and to answer. No language model and no neural net runs when it does.

It is live at [clanker.deucebucket.com](https://clanker.deucebucket.com). Where the goal stands, on development remarks:

| Goal | Now | |
|---|---|---|
| Preferred to the voice of 2026-12-25 at least 60% of the time | 64.6% ± 2.4 | met |
| At most 30% of long sentences copied | 30.5% (71 of 233) | on the line, not under it |
| At least 70% of replies fit bad news, good news and insults | 61% | **not met** |
| Tests, clippy and formatting clean, live, with its words kept | yes | met |

The sealed final sets have not been opened. Do that once, when the third line is met on the development sets.

[How Clanker thinks between turns](docs/cognitive-processes.md) covers active processes, deterministic tests and missing abilities. Open **Thoughts** and select an entry to inspect its evidence. See the [idle tests](https://clanker.deucebucket.com/tests#idle-test) for results.

## Current work order

Use [#61](https://github.com/deucebucket/clanker-mind/issues/61) for the coordinated backlog. Read the [memory and data flow map](docs/memory-map.md) first. Open Flow on the site to inspect the latest turn. Build changes local candidate selection only. The first priority for reply quality is #62. The alternate recall and memory experiments in #79 have no production approval. Keep private review and public output separate from learning.

## Earlier training plan

1. **Teach the next round.** This is the one thing that has kept paying. 5,200 new remarks are answered and 11,063 pairs of drafts are laid out; some are already read. Finish the reading, make lessons, teach a copy, compare. [#26](https://github.com/deucebucket/clanker-mind/issues/26)
2. **Watch copying while you do.** It rises with every round, and `RECITES` holds it down. If it goes over 30%, the round does not ship.
3. **Broken endings.** "I'm sorry to hear that you're feeling?" is the most visible mistake left. [#50](https://github.com/deucebucket/clanker-mind/issues/50)
4. **Lessons from whole talks.** The last round taught it on single remarks. In longer talks it got no better, and it says sorry more than twice as often as people do. [#36](https://github.com/deucebucket/clanker-mind/issues/36)
5. **Then the rest of the issues.** #2 to #13 are the larger parts the owner asked for: a running conversation, a self that grows, rooms, facts about the world, a clock.

Before trying an idea, read the "Tried" tables in WORKLOG.md. Several good-looking ones have failed twice.

## The direction

Agreed with the owner on 2026-12-25: "make sure it doesnt sway". Check every change against these four points.

1. Each word holds its weights, its VADUGWI, and the engine's own classes and phase (`engine/word_classifier.py`, `engine/phase.py`). No other class list.
2. Clanker-LM's design from before the worm brain is the model for meaning: who did what, and a question as a statement with one place open. Its hand-written grammar is not to be ported.
3. Learned weights propose the next words.
4. VADUGWI chooses between the drafts.

`crates/mind/tests/direction.rs` fails if a piece of a training sentence reaches learned storage, or if the classes differ from the engine's.

**Shared idle output, 2026-12-29**. The owner requested a persistent public Thoughts tab. The web server writes its generated fragments to a separate `<weights>.thoughts` journal. Never pass it to the learner, scorer, replay, bench, or memory snapshot tools. Deploys preserve it on the data volume. It grows over time and needs separate monitoring and backup. Test with `python3 tools/check_thoughts.py full.words` using frozen development weights.

**The owner's rules**

- **Words are memories.** Text is read, turned into weights and thrown away. No sentence or phrase is ever stored, and there are no canned lines.
- **No hand-built gates.** No walls between people, no rules for particular words. Whatever divides the mind has to grow in it.
- **It learns by weight and context**: which words keep company, and who does what to whom.
- **A sentence is weighed as a whole.** If it does not make sense, it should fall apart.
- **One shared mind.** What it learns from one person may surface with another. The page tells people to type nothing private.
- **Nothing about the self is written in by hand.** It has to grow.
- **No narrow tests, ever.** Never keep or drop an idea on one small test.
- **The worm mind and Clanker-LM are their own projects.** Read them, do not change them.

## How it answers

1. The engine reads the remark, both as its speaker means it and as it lands on the listener.
2. The words of the remark, its feeling, and the subject of the talk pull up the words that usually answer them.
3. The voice builds toward those words, step by step, and keeps up to 24 drafts.
4. Each finished draft is weighed as a whole by `Composed::worth` in `crates/mind/src/mind.rs`, and the heaviest is said.

| What a draft is weighed by | Where |
|---|---|
| How the whole of it answers | `Voice::answering` |
| Whether it holds together, by its weakest join | `Voice::holds` |
| What lessons taught of its words and joins, in general and after these words | `Voice::taught` |
| Whether its words suit the feeling of the remark | `Voice::attuned` |
| Where its own VADUGWI leaves the listener | `Mind::draft`, `steers` |
| Whether it keeps to the subject of the talk | `company.rs`, `KEEPS` |
| How much of it the other drafts say too | `agree`, `AGREES` |
| How far it is recited, and how worn it is | `Voice::recites`, `Voice::worn` |
| What it just said to this person, how long it is, how many sentences | `REPEATS`, `SAYS`, `MORE` |

**The settings lean on each other.** `SAYS` is set so that replies stay about seven words long. Whenever another weight changes, set it again before comparing anything: the blind reader favours short replies, and an idea can look ten points better by making them shorter.

## Where things are

| Part | Where |
|---|---|
| The seven-byte VADUGWI type | `crates/vadugwi` |
| How a feeling settles, moves and is received | `crates/dynamics` |
| Words, weights, voice, subject, tones, kinds, who did what | `crates/memory` |
| The loop, the choice, lessons, saved state, the engine reader | `crates/mind` |
| Server and page | `crates/mind/src/bin/clanker-mind.rs`, `crates/mind/ui/` |
| Made-up data for the large tests | `crates/testkit` |
| The Python engine, a submodule | `clanker/`, from [deucebucket/clanker](https://github.com/deucebucket/clanker) |

Engine work belongs in the engine's own repository. It has sealed test sets (`benchmarks/holdout_*`): never show or tune on them.

## Run and test

```bash
git submodule update --init
RUST_TEST_THREADS=2 nice cargo test --release --workspace
nice cargo clippy --release --workspace --all-targets -- -D warnings
cargo fmt --all --check
python3 prove.py                 # checks the public claims by itself

cargo run --release --bin clanker-mind -- /path/to/mind.words --repo clanker --outlook full
```

## A round of lessons

1. Gather remarks it has never heard. Leave out every development and sealed remark.
2. `examples/join.rs` prints the reply it chose to each, and all its drafts with their weights.
3. A blind reader compares two drafts of like length, side by side. Leave out pairs where only one recites, or the lessons teach reciting.
4. Sure answers become lessons: the remark, then `* ` for the better draft and `- ` for the other.
5. `examples/tutor.rs` teaches a **copy**, from the words as they were before any lessons, with all lessons so far. Ten rounds.
6. Compare the copy with the live words at the same length: fits, everyday preference, copying. Ship only if it is better and copying is 30% or less.

A lesson changes three weights: a word, a join of two words, and a word of the reply after a word of the remark. No reply is stored.

## Shipping

The server follows `main` by itself, about every ten minutes, and keeps its words and everything visitors taught it. New words go in by hand, with a copy kept first and a way back if the new version does not start. `space/deploy.sh`, `space/snapshots.sh` and `space/assemble.sh` do the work. There are no GitHub Actions here on purpose: run the checks before merging.

- `space/snapshots.sh keep | list | back NAME` copies the mind and goes back to a copy.
- `--log <folder>` keeps private conversation records and candidate evidence in a 90-day window. Use the owner browser at `/review`. Votes and later numerical comparisons live in separate daily annotations. See #72 and #4. The learner never consumes archived text. Browser history is no longer replayed.
- Run `cargo build --release --bin clanker-mind` then `python3 tools/check_ui.py` with Playwright Chromium installed. The test uses a temporary mind. The public /tests page shows dated measurements, separate from live counters.
- `/about` and `/facts` give sizes, counts and sources. Update the list of sources whenever the taught data changes.
- Do not chat with the live server to test it. It learns from that.

## What to be careful of

- **The blind reader is one local model.** It likes recited sentences and short ones. Hold both steady.
- **"Fits" means the reader says yes at 21% or more.** By that bar 85% of real people's replies pass.
- **Its best draft is usually there.** For bad news some draft always fitted. The choice is what holds it back, not the building. [#29](https://github.com/deucebucket/clanker-mind/issues/29)
- **Teaching data was mostly written by a language model** (SODA). Say so wherever the project is described.
- **Ratings on the site are saved but do not change weights yet.** [#4](https://github.com/deucebucket/clanker-mind/issues/4)
- **The engine is blind to names**, since words are lowercased before it looks at who did what.

**Training sources and inquiry, 29 Dec.** See #67 and #68 before teaching. Use the training_audit example first. Review complete groups, then use the documented --reviewed flag. A structural pass cannot certify semantic completeness. No public chat enters sentence order training. The read-only gap check is a diagnostic. Do not promote question drafts on lexical overlap alone. The old live weights still include their original sources.

## Publishing changes

Update crates/mind/ui/changes.html for each release. The server fills in the current build identifier at /changes. Record verified older build IDs separately from Git commits. Keep trials in the lab section and link their measurements to /tests. Move a finding to shipped changes only when that behavior actually ships. Check the version against /state after rollout.
