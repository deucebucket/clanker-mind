# Memory and conversation map

This page follows the current Rust implementation from a request to durable state and back to a reply. It separates learned memory from working conversation state, browser state, review records and the public Thoughts journal. Source links point to the implementation.

## The short map

The shared memory is a set of counts and associations. It does not keep a conversation as a sentence. While the process is running, a separate `Last` entry does hold recent lines and the selected reply for each active participant so the next turn has context. A turn can also leave durable extracted facts, action records, names, feelings and word relationships. Those can preserve parts of what a person said, even when the original line is absent.

For a store named `mind.words`, these files have distinct roles.

| File | What it contains |
|---|---|
| `mind.words` | Settled shared and per-person word, voice, topic and extracted-fact weights. |
| `mind.fresh` | The unsettled weight changes since the last settle. The suffix is made with `with_extension`, so `mind.words` pairs with `mind.fresh`. |
| `mind.mind` | The mind's own mood, its learned listener-response estimate, and each known person's smoothed mood and last raw reading. |
| `mind.words.thoughts` | Append-only idle associations and numeric decision reviews. It is output history, not a memory input. |
| `chats-YYYY-MM-DD.jsonl` (when `--log` is enabled) | A separate owner-review archive containing turn text, replies, drafts and decision evidence. |
| `ratings.jsonl` and `owner.key` (when `--rate` is enabled) | Owner verdicts and a secret used to authorize them. Ratings do not train live weights. |

The file layout and memory components are in [`MemoryStore` and `Weights`](../crates/memory/src/store.rs#L57-L176). `Weights::pack` and `unpack` show what enters the weights file [here](../crates/memory/src/store.rs#L302-L360). The mind sidecar has a smaller schema in [`saved.rs`](../crates/mind/src/saved.rs#L1-L35).

```mermaid
flowchart LR
    B[Browser tab<br/>current display in memory] -->|POST /hear: name and text| H[Mind::hear]
    ID[Browser localStorage<br/>visitor key and name] -->|request identity| H
    H --> E[Engine reader<br/>speaker reading and landed reading]
    H --> C[Current topic<br/>decaying Subject in RAM]
    C --> R[Recall words and check known facts]
    M[(mind.words + mind.fresh<br/>shared and person weights)] --> R
    R -->|No match| V[Voice drafts<br/>learned word-order counts]
    V --> J[Whole-draft scoring<br/>select one reply]
    R -->|Known answer| J
    J --> U[Update weights and mood]
    U --> B
    U --> M
    J --> Q[Ephemeral numerical review queue]
    E --> Q
    Q -->|later numerical comparison| T[(mind.words.thoughts<br/>public output journal)]
    M -->|bounded read-only association walk| T
    H -->|mood, response estimator, people states| S[(mind.mind)]
    H -. only if --log .-> A[(private chat archive<br/>text, drafts, evidence)]
    B -->|owner verdict| O[Server owner-only rate path]
    O --> F[(ratings.jsonl<br/>separate feedback record)]
    A --> D[Owner review]
    F --> D
    T --> P[Public Thoughts tab]
```

## What a memory holds

`Weights` is the durable aggregate. It has these connected parts:

* **Word web.** Each sentence increments counts for its content words and for pairs of content words that appeared together. Per-word and per-pair counts include the seven-coordinate VADUGWI reading. Common function words are left out of the web, while the voice may still learn their order. See [`Web::learn`](../crates/memory/src/web.rs#L98-L113) and the token/weight definitions in [`web.rs`](../crates/memory/src/web.rs#L15-L20).
* **Voice.** The voice stores one-word and two-word predecessor counts, sentence endings and longer pair-to-later-word evidence. Replies also add cue-to-answer weights and the feeling in which words answered. See [`Voice::read` and `Voice::reply`](../crates/memory/src/voice.rs#L943-L1030), and [`step` / `sentence`](../crates/memory/src/voice.rs#L1054-L1076). These are counts. They are not saved sentence templates.
* **Talk company.** A durable graph records content words that first enter a conversation together, including links from a new line to words still held from earlier lines. It lets a later line recall its topic without repeating its name. See [`Company::learn`](../crates/memory/src/company.rs#L323-L342).
* **Classes, kinds, manner and names.** The engine supplies word classes and emotional readings. Closed text can teach sentence kinds. The store also counts recognized name claims and how one reading tends to follow another. These are parts of `Weights`, not a separate hand-built phrase bank.
* **Person-scoped memory.** Each person key has a separate word web, extracted facts and deeds. A new statement can add a fact or update one; `state` protects a fact marked as lived-in/self-known from replacement by a later telling. See [`Person`, `state`, and `Weights::told`](../crates/memory/src/store.rs#L148-L183) and [the claim extraction in `told`](../crates/memory/src/store.rs#L247-L267). A stored fact or deed is semantic material from a line, so “no sentence stored” does not mean no wording-derived information can be retained.

For a normal closed input, `MemoryStore::hear` updates both `all` and `fresh`. This includes word/class/kind/web/name data, accepted voice examples, emotional manner and person-scoped memory. That call runs after the draft is chosen, so it does not train the voice answer to itself on the same turn. There is one deliberate earlier path: `follow_talk` updates the talk-company graph and current subject before recall and scoring, so this line can shape its current topic context. If chat examples are excluded, or the input boundary is not closed, structural voice learning is skipped. Word, topic, person and emotional updates still run. See [`MemoryStore::hear`](../crates/memory/src/store.rs#L424-L500) and [`follow_talk`](../crates/memory/src/store.rs#L503-L515).

### Settling and reopening

The store is opened from the settled weights and, when present and generation-matched, the fresh file. `all` in memory is the settled store plus that fresh delta. The store keeps the delta separately so it can atomically rewrite it after each turn. On settle it orders the stored word tables, writes all accumulated weights as the next settled generation, clears fresh and writes the new empty delta. [`MemoryStore::open`](../crates/memory/src/store.rs#L397-L417), [`settle` / `save_fresh`](../crates/memory/src/store.rs#L568-L585), and [`save` / `load`](../crates/memory/src/store.rs#L1004-L1062) cover the lifecycle.

Reading a book calls `read` sentence by sentence and settles at the end ([`Mind::read_book`](../crates/mind/src/mind.rs#L754-L765)). Offline conversation training settles after the conversation groups and their structural lessons ([`overhear_all`](../crates/mind/src/mind.rs#L797-L823)). Live chat writes the fresh file after each accepted turn. A server restart reloads the weights, but does not reconstruct the running conversation object.

## What happens during a turn

1. **Read the input.** [`Mind::hear`](../crates/mind/src/mind.rs#L402-L448) asks the engine for the speaker-side reading and the reading as it lands on Clanker. It updates the speaker estimate and Clanker's state. If the prior reply has just received a follow-up, the measured emotional change updates the contagion estimator. The estimator is numerical. The text of an alternative reply is not involved.
2. **Update working topic and recall.** The current `Subject` fades earlier word holds and takes in the new line. It exists for this running conversation and is not a durable transcript. `MemoryStore::recall` checks the line's words against the person's own web and the shared web, then scores ties using the part a word plays and the predicted effect on the listener. [`recall`](../crates/memory/src/store.rs#L651-L712) returns at most 12 words to the mind ([`IN_MIND`](../crates/mind/src/mind.rs#L78-L80)).
3. **Answer a stored fact or build drafts.** A question that matches a known personal or self fact/deed can be filled directly ([`fill`](../crates/memory/src/store.rs#L719-L755)). Otherwise, the recalled words and the current cue feed [`MemoryStore::speak`](../crates/memory/src/store.rs#L763-L793), which asks the voice for candidates. The voice builds sentences from learned one- and two-word continuations. It does not retrieve a stored line ([`Voice::speak`](../crates/memory/src/voice.rs#L2251-L2315)).
4. **Score the whole drafts.** The mind reads each draft and combines answer fit, its weakest word join, learned lessons, recalled-word fit, topic fit, emotional fit, repetition and predicted listener effect. [`Mind::weighed`](../crates/mind/src/mind.rs#L584-L603) gathers the memory scores. The chosen reply is the draft with the highest `worth` ([selection in `Mind::hear`](../crates/mind/src/mind.rs#L469-L478)). There are at most 24 drafts (`DRAFTS`, [`mind.rs`](../crates/mind/src/mind.rs#L18-L21)).
5. **Learn the input, then save state.** After selection, the store adds the heard line to the word web, voice (when permitted), emotional manner and per-person memory, and records any answer that can now be measured. The talk-company and current-topic update happened earlier in step 2. The thread keeps recent context in `Last` in RAM and writes the mood/people state to `.mind` ([`Mind::hear`](../crates/mind/src/mind.rs#L479-L520), [`save`](../crates/mind/src/mind.rs#L850-L857)).

A remembered association can help a draft appear, then the whole-draft score can reject it. The shared memory is one pool: globally learned words can be recalled in another person's conversation. Person-specific words/facts add a stronger private branch but are not a wall around shared memory.

The 14 terms in the current whole-draft score are `answers` × 0.64, `holds` × 0.13, `steers` × 0.32, `fit` × 0.13, `taught` × 0.20, `called` × 1.0, `worn` × −0.20, `recites` × −4.0, `attuned` × 1.5, `keeps` × 3.0, `agrees` × 3.0, `repeats` × −2.0, `length` × 0.03 times `ln(1 + word count)`, and `more` × −0.1 per sentence after the first. The sum is `Composed::worth`. See the constants and [`contributions` / `worth`](../crates/mind/src/mind.rs#L26-L79) and [the implementation](../crates/mind/src/mind.rs#L179-L204). This is the current source default, not a guarantee that any term matches human judgment.

## Exact bounds on the paths

These are implementation limits, not claims of semantic accuracy.

| Path | Bound | Source |
|---|---|---|
| Web pair learning | At most the first 24 content tokens per `Web::learn` call enter its distinct set. A globally recalled word must have weight 8 to count as understood. | [`TIED_AT_ONCE`, `TIP_WEIGHT`](../crates/memory/src/web.rs#L63-L68), [`distinct`](../crates/memory/src/web.rs#L133-L141) |
| Current talk topic | Up to 32 new telling words per line. At most 64 held words. Each held word decays by `0.85` per line and is dropped below `0.1`. | [`company.rs`](../crates/memory/src/company.rs#L17-L37), [`Subject::hear`](../crates/memory/src/company.rs#L56-L79) |
| Word recall | Up to 48 links inspected per cue word in each available web, then at most 12 strongest words passed to draft generation. | [`LINK_POOL` and `recall`](../crates/memory/src/store.rs#L31-L40) [`recall`](../crates/memory/src/store.rs#L664-L712); [`IN_MIND`](../crates/mind/src/mind.rs#L78-L80) |
| Reply construction | Up to 24 drafts. The voice search is capped at 22 words and closing marks. A four-word minimum applies to the fallback path without conversational cues. | [`DRAFTS`](../crates/mind/src/mind.rs#L18-L21), [`MAX_WORDS` / `MIN_WORDS`](../crates/memory/src/voice.rs#L90-L102) |
| Server request | 8 MiB body on local mode; 2,000 bytes per public request and 400 Unicode characters for a public remark or resumed line. At most 64 active request threads. | [`clanker-mind.rs` limits](../crates/mind/src/bin/clanker-mind.rs#L70-L85), `/hear` and `/resume` handling ([lines 750–810](../crates/mind/src/bin/clanker-mind.rs#L750-L810)) |
| Public pacing | 10-message burst per address, refilling one message per 3 seconds. Up to 4,096 address entries before idle entries can be discarded. | [`BURST`, `EARN_BACK`, `PACED`](../crates/mind/src/bin/clanker-mind.rs#L80-L85) |
| Idle associations | Worker checks every 3 seconds when no request is busy and the mind mutex is free. After 60 quiet seconds it uses an 18-second nap cycle. Its transient walk holds at most 16 cues. | [idle worker](../crates/mind/src/bin/clanker-mind.rs#L409-L472), [`IdleCycle` limits](../crates/memory/src/store/idle.rs#L7-L9) and [`CUES`](../crates/memory/src/store/idle.rs#L35-L41) |
| Decision review | Up to 64 pending people, 24 distinct alternative predictions per pending reply and 128 completed comparisons. Review consumes the largest prediction error first. | [`Reviews`](../crates/mind/src/bin/clanker-mind/review.rs#L13-L18), [`observe`](../crates/mind/src/bin/clanker-mind/review.rs#L61-L155), [`next`](../crates/mind/src/bin/clanker-mind/review.rs#L165-L204) |
| Journal reads | The public Thoughts endpoint reads at most the latest 32 KiB and returns at most 30 valid rows per page. This bounds a page request. It does not cap journal growth. | [`WINDOW`, `PAGE`, and `page`](../crates/mind/src/bin/clanker-mind/thoughts.rs#L9-L10) [`page`](../crates/mind/src/bin/clanker-mind/thoughts.rs#L236-L277) |
| Private archive | Up to 90 days, with a 50 MiB daily archive limit. Owner archive reads are at most 2 MiB and 40 rows per page. | [`Audit` retention](../crates/mind/src/audit.rs#L11-L15), [`archive.rs` bounds](../crates/mind/src/audit/archive.rs#L1-L20) |
| Ratings | The server keeps the latest 500 reply IDs as rateable in RAM. Ratings carry a reply ID, word count, good/bad/none and wrong word positions. They are separate JSONL records. | [`RATEABLE`](../crates/mind/src/ratings.rs#L13-L20), [`said` / `rate`](../crates/mind/src/ratings.rs#L114-L160) |

## Browser state, identities and privacy boundaries

The page keeps the rendered chat only in the open document. It does not write chat history to browser storage. Reloading clears that display. The local graph uses `clanker-circuit-1` for module IDs, types, coordinates, weights and edges. The page also uses three identity and access values in browser `localStorage` including `clanker-key` (a random 8-byte visitor key written as 16 hex characters), `clanker-name` (the displayed name), and, for the owner browser, `clanker-owner` (the owner key). See [browser key/name setup and posts](../crates/mind/ui/index.html#L1400-L1455). The New conversation button sends `/new` and removes a legacy `clanker-chat` item if one exists ([handler](../crates/mind/ui/index.html#L1400-L1418)).

The server derives a public participant ID from the sanitized name and browser key. Public names are reduced to letters, numbers, spaces, hyphens and underscores and limited to 24 characters. The key must be at least 16 characters. The combined identity scopes per-person memory, so typing another person's name does not select their facts. See [`person`](../crates/mind/src/bin/clanker-mind.rs#L981-L993). The combined identifier, including the browser key, reaches the server. It is stored in the person maps inside `.fresh`, settled `.words` and `.mind`. The owner archive uses a separate visitor mask. Keep the state files private.

The visible page does not call `/resume`. The server endpoint can accept up to the last 12 marked lines handed back by a caller, with public lines capped at 400 characters. It rebuilds transient context, not sentence-training examples ([route and `lines_of`](../crates/mind/src/bin/clanker-mind.rs#L909-L1009), [`resume` / `join`](../crates/mind/src/mind.rs#L659-L706)). The join method rebuilds the topic and short history and explicitly learns nothing. In the current page a reload loses the visible chat and the active `Last` conversation state is also lost on server restart. Durable facts, shared weights and the last person mood remain.

### Separate durable records

* **Weights and mind state are separate.** `mind.words`/`mind.fresh` can retain word counts, transition counts, association weights, and extracted personal facts/deeds. `mind.mind` retains mood and identity-indexed state. They are not a transcript, but they can retain evidence derived from a person's words.
* **The memory file is not a guarantee against reconstruction.** The project previously found that weights and encounter ordering could expose three-word pieces of learned text. Word tables are now put in alphabetical order before settling, but the voice intentionally retains counts of word transitions and pairs to later words. See [the reported leak and fix](../WORKLOG.md#L126-L127) and [issue #45](https://github.com/deucebucket/clanker-mind/issues/45). Do not treat a learned store as a safe place for confidential text.
* **The public Thoughts journal is separate and output-only.** The server names it by appending `.thoughts` to the weights filename ([path setup](../crates/mind/src/bin/clanker-mind.rs#L373-L381)). It records generated fragments, association paths, counts, times, program version and numerical reviews ([journal writer](../crates/mind/src/bin/clanker-mind/thoughts.rs#L12-L90)). It contains no name or raw input line. It is public through `/thoughts`. It may expose words or generated fragments that came from the shared memory. The memory crate never opens it, and no learning or reply-scoring path consumes it. It has no 90-day pruning in this code. The 32 KiB/30-row limits only apply when reading pages.
* **The private archive is opt-in at the binary level.** `--log <folder>` enables daily owner-review records. When enabled, each `/hear` record can include raw heard text, generated reply, all drafts, scores and numerical context. It is separate from memory, and no learner or scorer reads it ([archive write](../crates/mind/src/bin/clanker-mind.rs#L838-L867)). Archive records are owner-only and kept for at most 90 days. The code caps each day at 50 MiB ([`Audit`](../crates/mind/src/audit.rs#L11-L73)). Owner votes and later numeric decision comparisons are separate `.votes` and `.extra` annotations, not training examples ([archive annotations](../crates/mind/src/audit/archive.rs#L150-L235)).
* **The owner rating path is opt-in too.** `--rate <folder>` creates `owner.key` and `ratings.jsonl`. `/rate` records good/bad and word positions. It does not call `Mind::hear`, `MemoryStore::lesson`, or mutate the live memory. The owner `/review` page can inspect archived text/drafts when both archive and owner access are configured. The browser reports that votes are saved for later review and live weights stay unchanged ([page behavior](../crates/mind/ui/archive.html#L150-L162)).

### Defaults in this repository and the deployed container

The binary's own defaults are loopback (`127.0.0.1`) on port `7717`, with neither a transcript archive nor ratings unless `--log` or `--rate` is supplied ([argument defaults](../crates/mind/src/bin/clanker-mind.rs#L297-L333), [listener and optional services](../crates/mind/src/bin/clanker-mind.rs#L343-L405)). The repository's Docker command chooses writable `/data` or falls back to `/tmp`. It passes `--log $d/chats`, `--rate $d`, and `--public "$SPACE_HOST"`. It adds owner access only when `OWNER_AT` is configured ([`space/Dockerfile`](../space/Dockerfile#L20-L22)). Thus the code path for the deployed launch retains private transcript and draft records, even though those records do not train the shared weights. The runtime values of `SPACE_HOST`, `OWNER_AT` and mounted data are host configuration and are not established by the source file.

## Roles, feedback and later review

There are three different feedback paths:

1. **Observed follow-up.** A later turn measures how the previous selected reply landed. That updates the numerical contagion estimator used for future mood predictions ([`Mind::hear`](../crates/mind/src/mind.rs#L411-L423)). The new input also supplies a measured speaker state. It is observation-based, but it does not change voice word weights.
2. **Owner ratings and preferred drafts.** Ratings and draft preferences are saved for review. No automatic training consumes them. This is the explicit gap tracked by [issue #4](https://github.com/deucebucket/clanker-mind/issues/4). In contrast, the offline tutor accepts reviewed `Lesson` marks, updates voice teaching weights and settles them ([`Mind::tutor`](../crates/mind/src/mind.rs#L697-L751), [`MemoryStore::lesson`](../crates/memory/src/store.rs#L816-L833)).
3. **Automatic numerical decision review.** After a later measured turn, the server puts a small set of prediction numbers in an in-memory queue. In idle time it recalculates the chosen and alternative reply readings under the latest contagion estimate, then writes the differences to the public Thoughts journal. It cannot know how an unsent draft would actually have affected the person. This review does not rewrite the selected reply's text, teach voice weights or alter draft scores ([`Reviews::observe` / `next`](../crates/mind/src/bin/clanker-mind/review.rs#L61-L204), [idle worker](../crates/mind/src/bin/clanker-mind.rs#L413-L471)).

The third path may also append a private `.extra` record when `--log` is enabled, linked to the private conversation row. The public journal has the metrics but no participant identity. A server restart clears pending and completed review queues. Journal records already appended remain.

## What is not connected

These separations matter when reading the diagram or investigating a failure:

* The active chat page does not supply its displayed history back to the learner after each turn. It sends the current name and line. On a fresh turn `Mind::hear` reads earlier context from its own in-memory `Last` state. `/resume` is a bounded compatibility/API path, not a call made by this page.
* The sentence learner does not read the private archive, owner ratings, public Thoughts journal or browser storage. The rating and archive endpoints have no connection to the live weight mutation methods.
* The idle worker inspects existing learned topic/voice counts. Its generated fragments and its output journal do not feed back into training, recall or draft scoring. The nap clock schedules work. It does not prescribe words.
* A shared word association does not record who first supplied it or which grammatical role that person intended. Person-scoped facts/deeds are separate, but the global web and voice can carry associations into another conversation. The current system does not establish reliable speaker-role understanding from a topic match.
* A stored transition is evidence that words followed words in prior input. It is not a fact verifier, instruction follower, general world model or guarantee of a coherent proposition. The currently documented limitations remain: [whole-talk lessons](https://github.com/deucebucket/clanker-mind/issues/36), [draft choice and recitation](https://github.com/deucebucket/clanker-mind/issues/29), [broken endings](https://github.com/deucebucket/clanker-mind/issues/50), [role/order errors](https://github.com/deucebucket/clanker-mind/issues/56), and the unfinished [source review](https://github.com/deucebucket/clanker-mind/issues/67) and [question-gap checks](https://github.com/deucebucket/clanker-mind/issues/68).

## Reading the live instrument

[Flow](https://clanker.deucebucket.com/) displays the current browser’s turn and separate background samples. Its eight measurements start at the [observer calls](../crates/mind/src/mind.rs#L402-L506). Intervals run to the next observation or the end of hearing. They include intervening work. They exclude initial HTTP parsing and subsequent archive writes, delivery and painting. Known facts skip drafting. The Reply box marks receipt in the browser. A dashed branch goes straight from the fact lookup to selection.

A per-request random value sent in a header lets the page sample the current stage through GET /flow. The server holds one active token and one stage name while it holds the mind lock. Reading progress needs no mind lock. No pending turn or a mismatched token returns an empty response. The returned reply includes the full stage list and elapsed microseconds. An enabled private archive also records these measurements. Fast stages can finish between polls. Confirmed stages light up together on completion, independently of delivery. The public background endpoint uses a separate clock and never supplies another visitor’s conversation.

[Build](../crates/mind/ui/circuit.js) executes a local scoring graph over the 14 signed contributions of each candidate in the most recent reply. The starter preserves their order and selects the last equal maximum, as Rust does. Adjust a multiplier or connect individual terms to a mixer and a winner. The browser validates graph shape, ports, node types, bounds and cycles. The graph cannot generate missing candidates, change server code, persist draft text or train weights. A new chat clears the comparison. Graph configuration survives.

The [mood label](../crates/mind/ui/mood.js) approximates the current seven numbers. Clanker’s resting disposition, its changing mood, and the speaker estimate are distinct. These labels never enter the learned store or scoring.

## Project lineage

The [engine bridge](../crates/mind/src/reader.rs) uses the V8 speaker and listener perspectives, word classes and phase. [Rust dynamics](../crates/dynamics/src/turn.rs) update state, with [legacy equations](../crates/dynamics/src/legacy.rs) available for comparisons. The [project direction](../HANDOFF.md) draws on Clanker-LM’s idea of questions as missing roles. The worm project and Clanker-Soul are separate. Repeated experiences and outcome correction are ideas to test here. Neither their runtime nor preset personality rules drive these replies.

## Priority gaps

The immediate priority is [getting grounded content into replies](https://github.com/deucebucket/clanker-mind/issues/62). Follow [the coordinated index](https://github.com/deucebucket/clanker-mind/issues/61) for current order. The table identifies related work by component.

| Item | Gap | Why it belongs on this map |
|---|---|---|
| 1 | [#4 — use owner feedback for training](https://github.com/deucebucket/clanker-mind/issues/4) | Ratings and preferences are durable annotations today, but there is no approved path from them into `MemoryStore::lesson`. |
| 2 | [#26 — continue the reviewed lesson round](https://github.com/deucebucket/clanker-mind/issues/26) and [#36 — lessons from whole talks](https://github.com/deucebucket/clanker-mind/issues/36) | Current tutor updates voice weights from reviewed marks. Evidence so far says single-remark lessons do not resolve whole-conversation behavior. |
| 3 | [#29 — choose better drafts without increasing copying](https://github.com/deucebucket/clanker-mind/issues/29) and [#50 — broken endings](https://github.com/deucebucket/clanker-mind/issues/50) | Retrieval can offer a useful candidate that whole-draft scoring still ranks poorly. A weak ending can defeat an otherwise relevant draft. |
| 4 | [#34 — keeping context across restarts](https://github.com/deucebucket/clanker-mind/issues/34) | The current page is not a local transcript store, and active `Last` context is lost on server restart. The current resume endpoint takes at most 12 lines when a caller supplies them. |
| 5 | [#56 — sentence roles](https://github.com/deucebucket/clanker-mind/issues/56), [#58 — memory privacy](https://github.com/deucebucket/clanker-mind/issues/58), [#67 — complete training sources](https://github.com/deucebucket/clanker-mind/issues/67), [#68 — missing information](https://github.com/deucebucket/clanker-mind/issues/68) | These cover what counts become, how they are scoped, what source lines are complete, and whether a question really has enough context. |

See [the cognitive-process map](cognitive-processes.md) for active between-turn behavior and its evidence, and [the source audit](source-audit.md) for candidate training-source counts and limits. This document describes storage and code paths. It is not a claim that a learned association is true or that the mind understands a conversation as a person would.

## Experimental conversation memory

The following route requires `experimental-presence` and an explicit lab caller. The public service does not start this route. See [Presence](../crates/mind/src/mind/presence.rs), [private word evidence](../crates/memory/src/store/presence.rs), [event reports](../crates/memory/src/store/presence/roles.rs) and [conditional forecasts](../crates/mind/src/mind/presence/expectation.rs).

| Stage | Information available | When it changes |
|---|---|---|
| Start | Existing disposition, participant prior, listener parameters and read access to the settled word web | A fresh Presence starts with an empty conversation index even for the same speaker |
| Listen | Subject, personal attributes, reported actions, current mood and recent turn context | Each successful turn. Freezing weights leaves this discourse context active |
| Locate an actor | A user report indexed by action and object, with separate actor, relative time word and report turn | The experimental role index accepts a restricted positive clause. A draft never becomes a witness |
| Return to an earlier topic | Older chat-local reports for the same action and object | After four intervening turns without access the lab moves an entry out of active attention. A new lookup restores it and keeps the original turn |
| Compare | A private receipt lists eligible witnesses, time qualifiers, retrieval tier and withdrawals. A separate check compares a direct present claim about the mind with an initialized self attribute | Competing actors block a unique projection. The latest discrepancy is exposed for inspection only |
| Compose | One resolved actor can enter the draft pool as a single word alongside learned proposals | The normal scoring terms still apply. Retrieved names have no generation score. A correct lookup does not guarantee a correct reply |
| Forecast | Counts of success and failure by previous result and reported changes, plus recent comparative prediction error | Requires explicit outcome review. Reading a forecast never supplies its label |
| Share | A separate DreamBank can carry a weak association supported by two independent reviewed sources | Requires a dreaming cycle. No actor, personal attribute or private discrepancy transfers through this route |
| End | Dropping the Presence discards its working state | The lab has no durable conversation index. Keeping a review archive is a separate decision |

### What time means here

Joachim Lambek's [The Mathematics of Sentence Structure](https://doi.org/10.1080/00029890.1958.11989160), *American Mathematical Monthly* 65(3), 154–170 (1958), distinguishes agreement on pp. 157–158, sketches the need for additional verb types on p. 158 and illustrates a modifier on either side of a sentence on p. 160. In his notation `s/s` consumes a sentence on the right and `s\s` consumes one on the left. Each produces a sentence.

The role experiment preserves “today” and “yesterday” as labels after this operation. It has no calendar anchor. A relative label can become misleading across midnight. Time references, tense, completion, negation, probability and whether anyone witnessed an event require distinct evidence. In particular, a report of a present problem and an expectation about the next attempt may coexist. Neither one supplies the result of a future attempt.

The parser handles a simple actor, action, article and object inside this modifier. Passive voice and reworded questions remain open. Explicit regular past retractions and one correction construction are engineering assumptions under test. The experiment does not yet learn the full set of verb forms from experience.

### Reviewed attribute lessons across restarts

Offline only, under `experimental-presence`. In this experiment the teacher supplies reviewed pairs of equivalent declarations. The visitor supplies values in a separate frozen conversation. The example `attribute_school` reads tab-separated rows from standard input and takes a single output path. A row contains a stable numeric review ID, a positive revision number, a declaration and its equivalent. For withdrawal the last two fields become a single field containing `withdraw`. Keep an ID attached to the same review across revisions. IDs are assigned by the reviewer, never taken from chat.

| Stage | Information retained | What changes the result |
|---|---|---|
| Review | One predicate, subject word and attribute per ID, plus the latest revision | Compare the subject and value across both declarations, then discard the value. A later revision replaces the whole vote, even if the predicate changes. A reviewer still has to verify semantic equivalence |
| Resolve | Derived counts grouped by predicate | At least two distinct subjects must agree and there must be no contrary active label. Source numbers alone do not prove independent origin |
| Withdraw | ID and revision only | Retire the current vote, ignore older revisions and reject contradictory changes with the same revision number |
| Save | Sorted records, format identifier and integrity checksum in an isolated file | The writer verifies that the stored revisions cannot go backwards, syncs a new file and renames it. A concurrent or abandoned staging file blocks publication. The checksum checks accidental damage, not reviewer identity |
| Reopen | A new frozen process reads one immutable snapshot through `CLANKER_ATTRIBUTE_SCHOOL` | The raw lesson input and school path are mutually exclusive. Existing conversations do not refresh their snapshot in place |
| Answer | The current chat alone holds an entity, attribute and value | A supported mapping can bind a new one-word value and retrieve it in a later turn. Dropping the chat discards the value. A withdrawn mapping does not by itself suppress all ordinary voice guesses |

The school does not consume idle thoughts, dreams, guessed replies, votes from the public site or private archives. It does not write the underlying word bank. The reviewed lesson path demonstrates supervised retention and correction. Generalizing a predicate from chat without review is still open.

Run `tools/check_school_restart.py TEACHER FROZEN_CHAT BANK ENGINE PREFIX` with the two release examples and a disposable bank. The check launches fresh processes for each review and conversation phase and compares selected replies, drafts, scores and retrieval flags. The captured synthetic conversations are evaluation output outside learned memory.
