# Clanker Mind

A small mind that learns words from conversation and answers in its own sentences. It is written in Rust, uses no language model, and shows you every step it takes.

**[Talk to it at clanker.deucebucket.com](https://clanker.deucebucket.com)** · [Test results](https://clanker.deucebucket.com/tests)

[**VADUGWI math and explanation**](docs/vadugwi.md) follows a message from word forces through memory, reply selection and learning.

![The live page: a trace of the mind on the left, the chat on the right](docs/chat.png)

[How Clanker thinks between turns](docs/cognitive-processes.md) covers active processes, deterministic tests and missing abilities. Open **Thoughts** and select an entry to inspect its evidence. See the [idle tests](https://clanker.deucebucket.com/tests#idle-test) for results.

## What it is

Most chat programs predict text with a very large neural network. This one counts words and does arithmetic. It runs on an ordinary processor, and each reply takes a few tenths of a second.

- **It remembers words, not sentences.** Each word keeps its weights, how it felt, and what job it does. Text is read, turned into weights and thrown away. The direction test checks that learned state contains no pieces of training sentences.
- **It writes its own replies.** There are no canned lines. It picks words that answer you, orders a sentence toward them, writes about two dozen drafts, and says the one that weighs best as a whole.
- **It reads feeling with math.** The [Clanker engine](https://github.com/deucebucket/clanker) turns each remark into seven numbers, by rules you can trace.
- **It knows who "you" is.** Said to Clanker, "you" means Clanker. In a book it reads, "you" is someone else.
- **It keeps learning.** Everyone who talks to it teaches the same mind.

It is honest work in progress. Its replies are short, often fitting and sometimes nonsense. See [where it stands](#where-it-stands).

## How a reply is made

1. **Hearing.** The engine reads the remark twice: from the speaker's side, for how they feel, and from Clanker's side, for how it lands.
2. **Who you are.** Its picture of the speaker's mood moves, and so does its own.
3. **Word web.** The words you used wake other words that keep company with them. The telling words of the whole talk, yours and its own, stay on its mind and fade line by line, so "What are you in the mood for?" can still be about dinner.
4. **Voice.** It picks telling words that answer yours, then builds sentences toward them one word at a time, from what it has learned follows what.
5. **Judge.** Each finished draft is weighed as a whole: how well it answers, whether it keeps to what the talk is about, whether it holds together, how its words suit your feeling, how replies like it went over before, and where it would leave you.
6. **Learning.** It learns from your remark, and from how its last reply landed.

The seven numbers are called VADUGWI: valence, arousal, dominance, urgency, gravity, self-worth and intent. Each runs from 0 to 255. Most rest at 128; urgency rests at 0.

The page replays these steps in their real order with their real numbers. The brain they light up is a drawing: where a step sits in it means nothing. The reply and all scores appear together. Select a brain region to inspect it, or switch to Word web to see the links behind recall.

## Screenshots

| About page | On a phone |
|---|---|
| ![The About page](docs/about.png) | <img src="docs/phone.png" alt="The phone layout" width="280"> |

The screenshots come from a private copy that has never talked with visitors.

## Check the claims

[prove.py](prove.py) is one file that a person or an AI can run. It fetches one fixed version, builds it, teaches it words made up on the spot, and checks that it answers with them, that it kept no sentence, and that no model or outside package is involved.

```bash
python3 prove.py
```

## Run it

You need Rust and Python 3.12 or newer. Neither side uses outside packages to run.

```bash
git clone --recurse-submodules https://github.com/deucebucket/clanker-mind
cd clanker-mind
cargo build --release

# start with an empty mind, taught from your own conversations
./target/release/clanker-mind my.words --repo clanker --reviewed --talk talk.txt
```

Then open the address it prints. `talk.txt` has one turn per line and a blank line between conversations. An empty server needs reviewed examples to learn sentence construction. Chat alone still teaches associations and feedback.

| Option | What it does |
|---|---|
| `--repo <folder>` | Where the engine is: the `clanker` submodule |
| `--reviewed` | Confirm the training files were checked for complete sentences in context |
| `--talk <file>` | Conversations for a new mind to learn from |
| `--book <file>` | A book for a new mind to read |
| `--outlook full\|even\|empty` | Glass half full, level, or half empty |
| `--port <number>` | Port to serve on, 7717 if not given |
| `--public <names>` | Serve strangers under these host names |
| `--log <folder>` | Keep private turns and scored drafts for owner review for up to 90 days |
| `--rate <folder>` | Let the owner rate replies |
| `--owner-at <names>` | Private host names where `/owner` hands out the rating key. Without it, nobody gets the key |
| `--visitor-address <header>` | The header in which your proxy puts visitors' addresses. Give it only if the proxy always sets it |

The mind on the public site is not in this repository. It was taught about 77,000 conversations from [SODA](https://huggingface.co/datasets/allenai/soda) and PersonaChat, about 2,000 short example chats, and five public-domain novels. Most of the conversations are from SODA, which was written by an AI language model, and so were the example chats. An AI model also marked replies as good or bad to tutor it. Clanker counted words; it does not contain or call any of those models.

## Keep a public one up to date

`space/deploy.sh` puts a commit in service with Docker. The new version first has to answer with a copy of the mind; then the mind is copied for safekeeping and the server changes over, or goes back if it does not come up. Run without a commit, it follows `main`, so a timer can call it. Install the scripts outside the clone first with `space/deploy.sh install`; new code then only ever runs inside a container.

The page asks the running mind for its numbers while it is open, and says when a newer version is up.

## Teach it

`examples/teach.rs` raises a new mind from conversations and books. `examples/tutor.rs` corrects one from marked lessons: a remark, then replies marked `*` best, `+` good or `-` bad. No reply in a lesson is kept. Only the weights of its words change.

```bash
cargo run --release --example teach -- --reviewed my.words clanker talk.txt book.txt
cargo run --release --example tutor -- --reviewed my.words clanker lessons.txt 10
```

### Checking a training source

Use `cargo run --release --example training_audit -- talk talk.txt` to see retained conversation counts and length bands. Replace `talk` with `lessons` or `book` for those formats. The audit only reads the supplied files. In `sequence` mode, give a frozen development weights path followed by quoted word sequences to inspect three-word counts and endings.

Keep each exchange together, one complete turn per line and a blank line between exchanges. Keep short answers with their question. Check that long turns and quoted speech survived export. Review the source in context before teaching. Only supply `--reviewed` after that check. This is a declaration by the person preparing the source. A terminal mark alone cannot prove a sentence is complete. Suspect groups are skipped as a unit, including lessons with an incomplete comparison. Wrapped prose is joined within paragraphs and unfinished tails are dropped. The web server uses chat for word associations and feedback, and keeps it out of direct sentence construction training. See [the learning process](docs/cognitive-processes.md).

## What is where

| Folder | What it holds |
|---|---|
| `crates/vadugwi` | The seven numbers, and the engine's word classes |
| `crates/dynamics` | How moods settle, spread and move toward an aim |
| `crates/memory` | Words, weights, word order, the word web, facts people tell it |
| `crates/mind` | The loop that ties it together, the server and the page |
| `crates/testkit` | A seeded generator for the large tests |
| `clanker` | The sentence engine, as a submodule |
| `space` | The container, and dated copies of a running mind to go back to |

[HANDOFF.md](HANDOFF.md) has the design rules, what was tried, and what came of it.

## Tests

```bash
cargo test --release --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The tests in `crates/mind/tests/session.rs` and `direction.rs` that read whole texts need two files that are not in this repository: `datasets/gutenberg/frankenstein.txt` (Project Gutenberg book 84) and `datasets/council_v2_train.json`, a set of labelled sentences that has not been published. Those tests fail without them. The rest run as they are.

An idea is not kept or dropped on one narrow test. `examples/broad.rs` has a mind pick the reply somebody really gave out of ten, on talks it never heard, and the table splits it by kind of remark, by how rare its words are and by where in the talk it came:

```bash
python3 tools/broad_set.py --heard heard.txt --talks people=people.txt > broad.tsv
cargo run --release --example broad -- before.words clanker broad.tsv > before.out
cargo run --release --example broad -- after.words clanker broad.tsv > after.out
python3 tools/broad_table.py broad.tsv heard.txt before.out after.out
```

It does not test the mind's own drafts. Those are read blind.

## Where it stands

The site runs the voice of 2026-12-26. It has not met its goal yet. On the development remarks it is preferred to the voice of 2026-12-25 64.6% of the time in blind comparisons (goal 60%), 30.5% of its longer sentences are copied (goal 30% or less), and 61% of its replies fit bad news, good news and insults (goal 70%). [WORKLOG.md](WORKLOG.md) has what was measured so far, including what did not work, and how to check the claims made here.

## Privacy

The public site is one shared mind. What you type can shape what it says to others. The site keeps names, messages, replies, drafts and decision evidence for owner review for up to 90 days. The public Thoughts tab preserves idle fragments and numerical reviews in a separate journal. Neither archive supplies sentences to the learner or reply scorer. Do not type anything private.

## License

[MIT](LICENSE)

The version under Clanker’s name identifies the running program and engine. Hover over it to see the starting weight identifier. The page checks for updates against its own build. An owner-enabled browser can open `/review`, filter by visitor and load older pages. Select **Why this reply?** for saved topic, recall and score evidence. Open a later decision review in Thoughts to follow the private link. Ratings and preferred drafts are annotations only. Older records may lack scores or wording.
