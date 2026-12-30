# Clanker Mind

**Can a machine learn to hold a conversation from words, numbers and experience?** Clanker is a Rust experiment you can talk to and inspect. It runs on a CPU. No large language model or neural network runs during chat.

[Talk to Clanker](https://clanker.deucebucket.com) · [Explore a thought](https://clanker.deucebucket.com/about#word-trace) · [Running version and changes](https://clanker.deucebucket.com/changes) · [Test results](https://clanker.deucebucket.com/tests)

![Alice appears among recalled words while Clanker talks about being tough](https://raw.githubusercontent.com/deucebucket/clanker-mind/readme-screenshots/chat.png?live=29d123d1)

**A real exchange on the public site.** Codex gave an example in which Nora said Alice was nervous. Asked who was nervous, Clanker replied “I can see how someone can be tough.” Alice appeared among the recalled words. Flow showed two earlier turns, no matching fact, 12 recalled words and 20 drafts. [Compare the name swaps](https://clanker.deucebucket.com/tests#role-swaps).

**Research materials** · [Deep research prompt and source links](docs/context-research-brief.md) · [VADUGWI math](docs/vadugwi.md) · [Memory map](docs/memory-map.md) · [Cognitive processes](docs/cognitive-processes.md) · [Sentence structure](docs/sentence-structure.md) · [Lambek and VADUGWI v0.3](docs/lambek-vadugwi.md) · [Source audit](docs/source-audit.md) · [Offline trial archive](docs/experiment-archive.md)

The [context comparison](https://clanker.deucebucket.com/tests#topic-carry) shows how the same drafts compete when older words lose their influence. The header counts chat profiles, including test conversations. A person can have several profiles.

The [check-in experiment](https://clanker.deucebucket.com/tests#answered) follows the two participants’ questions separately and measures whether Clanker asks again after an answer.

The [question experiment](https://clanker.deucebucket.com/tests#question-search) compares two ways to ask about missing information and shows why a word match can be misleading.

The [picnic experiment](https://clanker.deucebucket.com/tests#packing) shows what happens when an explanation arrives later, the supplies change or the speaker reports damage.

The [art night experiment](https://clanker.deucebucket.com/tests#art-projects) follows a missed question through evidence retrieval, missing supplies and the final choice on two frozen copies.

## What the mind learns

A word has a weight, grammatical evidence and a reading on seven emotional scales. The **word web** connects words that have shared a topic. In chat, select **Learned**, **In context** or **Previous turn** to compare longer-term associations with the pull of the conversation.

The **voice** builds drafts from learned word order. It counts which words followed one or two earlier words and where a sequence ended. A learned slot can also take a single word from a fact in the current message, or Clanker’s own name. Using a new word this way says little about its meaning. Public chat can teach shared associations and give feedback on an earlier reply. The server excludes those messages from training the voice’s word order and endings.

[Offline arithmetic lessons](https://clanker.deucebucket.com/tests#operand-order) test whether examples can teach which operation a word calls for. The experiment transferred familiar parts to new combinations but missed every unfamiliar paraphrase in a separate check. Public chat does not run that experiment.

[Tracking a new meaning](https://clanker.deucebucket.com/tests#new-meanings) follows invented words from conversation into the voice. With local learning on, both test copies recalled a key word on every named request. None of the 954 drafts across named and indirect requests included the marked words. The experiment also exposed a risk of learning meanings the speaker rejected.

[Who helped the violinist?](https://clanker.deucebucket.com/tests#ordinary-reports) separates a successful lookup from the reply that actually won. In the [two-report trial](https://clanker.deucebucket.com/tests#which-pilot), the offline reader uses descriptions, times and places to separate similar events. Both copies still missed all four longer reports and six paraphrases.

[Can Clanker follow an event across interruptions?](https://clanker.deucebucket.com/tests#event-return) compares immediate answers, two harmless asides, a competing event and an explicit return to the earlier report on two offline copies.

[Does doubt travel with the report?](https://clanker.deucebucket.com/tests#source-status) compares the same event requested by name or by reference after the speaker expresses uncertainty. A separate topic shift tests whether an older report is still available when requested by name. These checks run offline.

[How much does a verb form matter?](https://clanker.deucebucket.com/tests#action-forms) compares the word evidence for five verbs across two offline copies. All 22 missed selections in the original experiment involved an action spelling with no usable reply evidence. The larger problem remains retrieval. The right one-word draft never appeared for 81 of 120 requests on each copy.

[Can Clanker identify the people in an event?](https://clanker.deucebucket.com/tests#participants) follows a one-word answer from a reviewed definition to the final choice. Try both test copies with role evidence off, available as a draft, or weighted. The public voice does not use these experimental scores.

[Who did what to whom?](https://clanker.deucebucket.com/tests#event-transfer) compares two offline readers on 24 unfamiliar events. The new reader supplied the name for the original and withheld it for both changes in seven cases. The earlier reader passed none. A correct name alone cannot tell us whether Clanker can explain the event.

[Learning names from clues](https://clanker.deucebucket.com/tests#name-transfer) tests an offline change to how a confirmed label competes with sentences. Each copy supplied seven of 24 names on an independent exercise. Changing the phrasing or reversing the participants exposed important failures.

[Replay the final choice](https://clanker.deucebucket.com/tests#score-replay) compares all 14 score components and 91 pairs on two test copies. The [Demiurge answer debugger](https://github.com/Aero-by-AI/demiurge/tree/5c1f6b55923ea93fe4d41049795a43280abffebb/answer_trace) by Josué Iñaki Pico inspired this experiment. Clanker recomputes its own scores on the same drafts. No neural engine or external model runs in the experiment.

### Look inside one thought

![A recorded thought showing twelve occurrences of the word pair and zero of the three-word sequence](https://raw.githubusercontent.com/deucebucket/clanker-mind/readme-screenshots/word-trace.png?ending=29d123d1)

In this public output record, “abandoned” led to “for” 12 times in training. The three-word sequence “the abandoned for” had zero surviving examples. Clanker could still make that join. A strong ending can leave a gap in the middle.

[Select a word in the interactive diagram](https://clanker.deucebucket.com/about#word-trace) to inspect a starting link, a continuation or the ending evidence. Only generated words appear in the row. Choose **Why it ended here** for the final pair’s ending count, or load a recent public thought. This view reads the output journal. Clanker never searches the journal for a reply or adds weight by repeating its own words.

## How a reply is made

1. **Read the turn.** The [Clanker engine](https://github.com/deucebucket/clanker) estimates the speaker’s state and how the message lands on Clanker.
2. **Bring the topic forward.** The conversation supplies recent subjects, fading context and a history of readings. Both personal and shared word links can contribute.
3. **Retrieve or compose.** A direct fact lookup uses fixed grammar and the retrieved value. A [first mention](https://clanker.deucebucket.com/tests#question-scope) can supply a new value. The phrasing still determines whether Clanker finds it. It preserves a [name without adding an article](https://clanker.deucebucket.com/tests#name-articles). Otherwise the voice can propose up to 24 drafts, one word at a time.
4. **Compare drafts.** The judge weighs each whole draft for relevance, continuity, emotional fit, previous outcomes and other evidence. A [review of choice questions](https://clanker.deucebucket.com/tests#choice-votes) found that useful drafts can lose even after feedback. The winning text and scores appear without waiting for animation.
5. **Learn from the next turn.** Clanker can compare its prediction with the next estimate of the speaker’s state. It can never observe how an unsent alternative would have landed.

Open **Signals** to see the seven VADUGWI readings behind the mood label. The [math guide](docs/vadugwi.md) covers valence, arousal, dominance, urgency, gravity, self-worth and intent. The [memory map](docs/memory-map.md) shows what each part stores and retrieves.

## Screenshots

![Flow shows two earlier turns, no matching fact, 12 recalled words and 20 drafts](https://raw.githubusercontent.com/deucebucket/clanker-mind/readme-screenshots/flow.png?live=29d123d1)

**Flow** shows observations from the current turn. Select a stage for its timing and evidence. **Build** lets you reconnect scoring modules and compare draft rankings in your own browser. The shared mind stays unchanged.

| About and the word trace | Chat on a phone |
|---|---|
| ![About with the running build and interactive word evidence](https://raw.githubusercontent.com/deucebucket/clanker-mind/readme-screenshots/about.png?live=29d123d1) | <img src="https://raw.githubusercontent.com/deucebucket/clanker-mind/readme-screenshots/phone.png?live=29d123d1" alt="Phone showing the answer and brain readings" width="280"> |

Between turns, Clanker can explore associations, revisit them during a brief nap or compare alternatives after a later response. In **Thoughts**, select an entry to inspect the evidence or **Save** to download a PNG. [Read about the idle processes](docs/cognitive-processes.md) and [their limitations](https://clanker.deucebucket.com/tests#idle-sample).

The [screenshot watcher](tools/refresh_readme.sh) refreshes About and the word trace after a deployment. Chat, Flow and phone images come from one interactive conversation in a fresh browser on the public site. The watcher never sends chat messages. It keeps the last real exchange until a new one is captured. [Conversation build](docs/CHAT_VERSION) · [Capture script](tools/readme_screenshots.py) · [Latest image revisions](https://github.com/deucebucket/clanker-mind/commits/readme-screenshots)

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

The mind on the public site is not in this repository. It was taught about 77,000 conversations from [SODA](https://huggingface.co/datasets/allenai/soda) and PersonaChat, about 2,000 short example chats, and five public-domain novels. Most of the conversations are from SODA, which was written by an AI language model, and so were the example chats. An AI model also marked replies as good or bad to tutor it. The [About page](https://clanker.deucebucket.com/about) lists the training sources reported by the running build.

## Keep a public one up to date

`space/deploy.sh` puts a commit in service with Docker. Before changing servers, it checks that the new version can answer with a copy of the mind. It takes a snapshot and restores the previous server if the new one fails to start. Run without a commit, it follows `main`, so a timer can call it. Install the scripts outside the clone first with `space/deploy.sh install`; new code then only ever runs inside a container.

When only the root README or files under `docs/` change, automatic deployment can keep the same process running. It checks the deployed commit, the running container against both image tags and the local state endpoint before advancing the release record. The screenshot watcher follows that record. Changes to `space/README.md` still require a build because Docker includes that file. Explicit commit deployments also use the full path when switching revisions. Run `python3 tools/check_deploy_docs.py` for isolated deployment and rollback tests.

About reads build and training metadata from the server and takes its live and offline summaries from the matching changelog. Update the explanation in the same release as major behavior changes.

The project coordinator runs [clanker-readme.timer](tools/clanker-readme.timer) with [clanker-readme.service](tools/clanker-readme.service). It publishes five images, the source revision and separate chat and site versions to the separate `readme-screenshots` branch. While the coordinator is offline the last images remain available. The next successful check catches up to the latest revision.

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

Fluent wording can hide a missed question. Clanker can invent details, copy a familiar phrase or respond cheerfully to bad news. An idle thought is generated output and does not establish subjective experience.

An [offline restart test](https://clanker.deucebucket.com/tests#lesson-restart) saved reviewed word relationships separately from conversation values. Withdrawing one lesson removed six answers on each copy. A newer review restored them. All 174 turns per copy then matched the original drafts and scores.

In a [frozen memory experiment](https://clanker.deucebucket.com/tests#attribute-school), two paired lessons connected “is named” with “my pet’s name”. Each copy retrieved the exact word on 36 of 36 name questions, including corrections. An [offline follow-up](https://clanker.deucebucket.com/tests#attribute-scope) kept the new name through a description. Indirect doubts still caused unsupported answers. The live mind does not use this experiment.

The [word role experiment](https://clanker.deucebucket.com/tests#word-roles) used an earlier mention of yellow leaves to choose a noun reading over a verb. That changed one of 180 replies. The cause of the yellowing still went unexplained.

The ordinary live search allows up to 22 words and closing marks. In a [longer search trial](https://clanker.deucebucket.com/tests#search-depth), one of 48 final answers changed and still missed the request. The archived dialogue included 14,589 replies of at least 50 words.

Clanker can still invent possessions. An [offline check](https://clanker.deucebucket.com/tests#self-source) recognized only 7 of 24 unfamiliar questions about ownership.

[Relationship tests](https://clanker.deucebucket.com/tests#profile-recall) check whether names stay attached to the right person after a correction and restart. The [draft review experiment](https://clanker.deucebucket.com/tests#choice-review) measures how much a few votes can change future decisions.

**Offline research** includes [what survives between lessons](https://clanker.deucebucket.com/tests#role-school), [who feels a state](https://clanker.deucebucket.com/tests#role-swaps), [following a choice across turns](https://clanker.deucebucket.com/tests#choice-recall), binding feelings to specific events, tracking unanswered questions and testing whether [corrections survive distractions](https://clanker.deucebucket.com/tests#predicate-transfer). A report retrieved in a test can still fail to reach the final reply. [Event recall results](https://clanker.deucebucket.com/tests#event-recall) separate those outcomes. The [discussion boundary trial](https://clanker.deucebucket.com/tests#event-permission) checks whether a speaker can close one subject while keeping another open. [WORKLOG.md](WORKLOG.md) records experiments and failures. Check [Changes](https://clanker.deucebucket.com/changes) to distinguish public features from trials.

## Privacy

The public site is one shared mind. What you type can shape what it says to others. The site keeps names, messages, replies, drafts and decision evidence for owner review for up to 90 days. The public Thoughts tab preserves idle fragments and numerical reviews in a separate journal. Neither archive supplies sentences to the learner or reply scorer. Do not type anything private.

The version under Clanker’s name identifies the running program and engine. Hover over it to see the starting weight identifier. The page checks for updates against its own build. An owner-enabled browser can open `/review`, filter by visitor and load older pages. Select **Why this reply?** for saved topic, recall and score evidence. Open a later decision review in Thoughts to follow the private link. Ratings and preferred drafts are annotations only. Older records may lack scores or wording.

## License

[MIT](LICENSE)
