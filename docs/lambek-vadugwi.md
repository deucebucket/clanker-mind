# Lambek–VADUGWI Unified Architecture

**Version 0.3 · 30 December 2026 · Engineering decision record**

Clanker can recognize a word, assign it to the right person and still fail to answer. This revision separates those checks. It records what runs today, what we tested on isolated copies and what still needs evidence. The version belongs to this guide. It is independent of the running mind’s build number.

## What changed since v0.2

| Decision | Status | Consequence |
|---|---|---|
| Keep the current seven VADUGWI axes and momentum equations | Live, unchanged | A feeling can influence attention. It cannot establish a fact. |
| Separate speaker, recipient, experiencer, cause and target | Offline prototype | We can compare grammatical roles without altering a reply. |
| Keep reviewed evidence across lessons | Offline prototype | Corroborating sources can establish a grammatical use after ordinary rest would discard individual examples. |
| Track what a question still needs | Partial experiments | A retrieved word and a correct answer are measured separately. |
| Reject every incomplete draft or replace the scorer | Deferred | A short response may be complete in context. Coverage and false rejection both need measurement. |

A real exchange on public build `0.1.0+29d123d1` illustrates the gap. The speaker gave an example in which Nora reported that Alice was nervous. Alice appeared among the retrieved words. Asked who was nervous, Clanker answered about toughness. The [public capture](https://github.com/deucebucket/clanker-mind/pull/217) shows what happened. It cannot tell us which draft should have won.

## Follow one statement through the system

Compare “Nora told Lee that Alice was nervous.” with “Nora told Lee, ‘I am nervous.’” Both reports come from Nora and both address Lee. Alice experiences the state in the first. Nora experiences it in the second. Changing who reads the sentence must preserve those identities.

1. **Read the clause.** Identify its quotation boundaries, reporting verb, subject, predicate and modifiers. For a simple transitive clause, the Lambek categories `n · ((n \ s) / n) · n` reduce first to `n · (n \ s)`, then to `s`. Here the backslash requires an argument on the left and / on the right. That reduction establishes grammatical fit. Assigning an experiencer or a cause needs additional evidence.
2. **Bind roles.** The [shadow reader](https://github.com/deucebucket/clanker-mind/blob/4a0776c2f971a9b6774a9219db38db4fddfc7c7e/crates/memory/src/store/presence/frames.rs) returns candidate records for a restricted set of complete clauses. Each has a source, recipient, experiencer, predicate, negation flag, past flag, stimulus, target and quotation flag. The past flag describes the local verb. It cannot predict how long the state lasts.
3. **Keep uncertainty visible.** In “I am angry” no target is supplied. In “I am angry at them” the target is unresolved. In “I am angry at myself” it is explicitly reflexive. An unsupported parse yields no record. A negated description does not assert its opposite.
4. **Evaluate feeling separately.** The live reader still computes speaker and listener readings using the [VADUGWI equations](vadugwi.md). The older restricted experiment encoded a self-report by setting the target equal to the actor. Version 0.3 distinguishes that numerical shortcut from evidence of a reflexive action. The shadow records do not feed the live force calculation.
5. **Test the answer.** Track whether the needed participant was recovered, entered search, appeared in a complete grounded draft and survived selection. The new reader currently stops before drafting. The next experiment must show whether an answer preserves the role, polarity and source.

## What the tests found

The [dashboard](https://clanker.deucebucket.com/tests#role-swaps) reports constructed development cases. Each copy saw 18 predicates in 64 variants each. Repeated constructions share assumptions, so 1,152 cases do not constitute 1,152 independent discoveries.

| Check | Smaller copy | Larger copy |
|---|---:|---:|
| Exact role records | 832 / 1,152 | 896 / 1,152 |
| Supported examples left unresolved | 320 | 256 |
| Unsupported examples left unresolved | 1,728 / 1,728 | 1,728 / 1,728 |
| Other descriptions accepted by the same grammar | 36 / 48 | 36 / 48 |

The extra 64 matches came entirely from “afraid.” It had five endings in one linking context on the smaller bank and 18 across three on the larger. Both banks abstained on “pleased,” “elated,” “optimistic” and “furious.” The grammar also accepted “Jules is tall” and treated “Water” in “Water is calm” as a potential participant. Capitalization and grammatical fit cannot certify a person or an emotion.

In a separate test, 180 pairs of three-turn histories exchanged two names without changing the word inventory. The smaller copy produced the same final winner in every pair. No final pool contained the requested name without the competing name. Repeating the run with the restricted reader changed none of the 360 histories. This checks explicit naming and misses paraphrases. See [the role trial](https://github.com/deucebucket/clanker-mind/issues/65#issuecomment-8212975061).

## Why rest can erase a lesson

The ordinary voice counts endings after each word pair. For a candidate predicate, let S be the number of supporting endings, D the number of distinct linking contexts and C the number of competing endings. The current experimental permission requires `D ≥ 2` and `S > C`. Ordinary rest drops individual transitions observed fewer than twice.

Four initially empty minds each received two sets of 36 complete statements covering 12 predicates. After both varied sets and one rest, 12 of 12 words supported a new quoted construction. Adding rest between the same sets left 0 of 12. Repeating just one linking context also left 0 of 12 under either schedule. The first failure loses evidence. The second keeps evidence without enough variety.

### A separate record for reviewed word roles

The [PredicateSchool prototype](https://github.com/deucebucket/clanker-mind/blob/4a0776c2f971a9b6774a9219db38db4fddfc7c7e/crates/memory/src/store/presence/predicate_school.rs) uses each reviewed source’s latest revision. It stores one word and a mask covering 15 supporting and 10 competing contexts per relevant word, grouped by source ID. A bit says that a use occurred. No sentence, ordered word sequence, author text or response is retained by this record.

- Let `b(s,w,c)` be 1 when active source s supports a use of word w in context c, otherwise 0.
- Let `P(w)` count supporting contexts c for which `Σs b(s,w,c) ≥ 2`.
- Let `N(w)` count competing contexts c for which `Σs b(s,w,c) ≥ 1`.
- A candidate grammatical use passes when `P(w) ≥ 2` and `P(w) > N(w)`.

For example, two sources each using “felt” and “were” before the same word give P = 2. Repeating one source alone gives P = 0. Two distinct contrary contexts give N = 2 and suspend the permission. A newer review replaces that source’s contribution. A withdrawal retains only the revision to prevent stale replay.

The experiment tests reordering, duplicate reviews, correction, withdrawal, corrupted snapshots and held-out quoted subjects. It relies on the caller to establish independent origins. Two IDs assigned to copies of the same book would defeat that assumption. The snapshot codec is tested separately. No automatic import or change to live weights is enabled. See [the rest experiment](https://github.com/deucebucket/clanker-mind/issues/215).

## Decisions from the architecture review

The December engineering report on deterministic focus and grounded structure motivates three separate checks. Does retrieval find the right relation? Does generation produce a valid answer? Does selection pick it? This separation is now part of the evaluation plan.

- **Measure generation before tuning rank.** On 36 topic questions per copy, raising the requested seed to the strongest existing priority reached 36 searches on both. Only 27 and 19 final pools included the word. One winner per copy mentioned it. Neither winner reliably answered the relation. These are lexical counts from the earlier expanded search.
- **Do not infer truth from agreement.** The current agreement term averages normalized word overlap. Its contribution lies between 0 and 3. In a [fixed-pool replay](https://clanker.deucebucket.com/tests#score-replay), removing it alone changed 49 and 35 winners out of 72 per copy and recovered zero correct names. The eight displayed subject words are selected after ranking.
- **Keep rehearsal separate from observation.** A dream may suggest a hypothesis for testing. Its repetition supplies zero independent confirmations. The proposed effective sample size `k / (1 + (k − 1)ρ)` equals one when correlation ρ equals one. That model cannot identify duplicates on its own. Origin tracking and correction remain necessary.

Full truth maintenance, multiple competing parses, answer verification, a replacement ranking formula and automatic dream-driven updates remain proposals. The [experiment plan](https://github.com/deucebucket/clanker-mind/issues/210#issuecomment-8213077897) separates candidate availability from selection, includes controls for valid short replies and requires independent evaluation before promotion.

## Reproduce the offline comparisons

Use [the archived source](https://github.com/deucebucket/clanker-mind/tree/4a0776c2f971a9b6774a9219db38db4fddfc7c7e) with the engine at `f021c82`. Run inside a disposable checkout with Python 3.11 or newer. Set BANK to a frozen development copy. Exact replication depends on the original weights.

```sh
cargo test --release -p clanker-mind --features experimental-presence \
  --test affect_school \
  --test state_scope
cargo build --release -p clanker-mind --features experimental-presence \
  --example frozen_chat --example teach
BIN=target/release/examples/frozen_chat
python3 tools/check_affect_frames.py "$BIN" "$BANK" clanker
python3 tools/school_affect_frames.py "$BIN" "$BANK" clanker
python3 tools/audit_role_swaps.py "$BIN" "$BANK" clanker
```

## Version history and credits

- **0.3 · 30 Dec 2026.** Added the implementation status, typed role examples, rest comparison, reviewed evidence math and separation of generation from ranking. The [earlier repository guide](https://github.com/deucebucket/clanker-mind/blob/49c183fa25a006c7ca391693046e6c41c9b7d428/docs/lambek-vadugwi.md) is preserved below.
- **0.2 · 30 Dec 2026.** *Role Binding, Scoped Affect, and Perspective* proposed stable participants, scoped modifiers and unresolved question roles. The original Markdown and PDF remain separate source documents.
- **0.1 · 29 Dec 2026.** The initial Gemini synthesis proposed combining categorial syntax and affect. Joachim Lambek’s [1958 paper](https://doi.org/10.1080/00029890.1958.11989160) supplies the grammatical foundation. The affect model and these experiments are Clanker project work.

Additional influences include [SRL4E](https://aclanthology.org/2022.acl-long.314/), [REFLECT](https://arxiv.org/abs/2610.13797) and [bounded-order Lambek parsing](https://aclanthology.org/2025.iwpt-1.1/). None validates Clanker’s implementation. The project review *Deterministic Focus, Grounded Structure, and Safe Learning for Clanker Mind* supplied the proposed comparison design. Its simulated examples are separate from the measurements here.

## Appendix · Earlier experiments and original implementation plan

**Offline research.** The commands below refer to the [experimental implementation](https://github.com/deucebucket/clanker-mind/tree/4b33314fdb692d5b0ad2e672e91777d97b857bf4). See the [sentence structure guide](sentence-structure.md) for the original grammar and the [math guide](vadugwi.md) for the deployed equations.

Jerry supplied *Lambek-VADUGWI Unified Architecture* (Gemini synthesis, 29 Dec 2026). Sections 2–3 motivate separate role binding and affect evaluation. Sections 5–6 motivate checking the meaning of generated questions and testing perspective errors. The document is a research proposal. The original grammatical reference is Joachim Lambek, [The Mathematics of Sentence Structure](https://doi.org/10.1080/00029890.1958.11989160), 1958. The affect extensions and experimental results below are separate from Lambek's work.

## What happened in V8

Run `python3 tools/check_perspective_scope.py` with the pinned engine f021c82. This paired ablation temporarily omits only DIRECTED_POSITIVE from the detector output in the test process. It does not change role recognition, train anything or implement the proposed calculus.

On the test system the 156 constructed inputs gave 312 readings across both perspectives, each compared with and without the detector. For “I am happy.” the listener trace assigns the actor OTHER_REF and an implicit SELF_REF target, reaches V 169 at the adjective and applies DIRECTED_POSITIVE with confidence 0.65. The final listener V changes from 103 to 167 when omitting the match. Speaker V stays at 171. Six of twelve first-person state reports crossed from below neutral to above neutral for the listener. None of the twelve negative controls changed. Three negated self-reports, six contrasts and two embedded cases also changed on the listener pass. These are sensitivity measurements. We have no independent labels for the correct listener affect.

The paper’s other example, “The engine won't start.”, does not exercise high-valence mundane damping in this revision. The loaded force for start is (0,5,0,0,12), below the absolute valence threshold of 25. Neither the absence of a large valence shift nor the negation alone establishes how long the failure will last.

## Original implementation plan and open tests

1. Keep source identity, addressee and third party distinct. When Alice tells Bob that Claire is happy, changing viewpoint must leave Claire as the experiencer. The paper's single other category would also swap Claire into self. Keep kinship and object attributes independent of identity.
2. Bind a state to its experiencer before looking for an external recipient. Preserve multiple plausible parses with their evidence. Mark missing arguments as unresolved. Separate self-reports, praise, directed exclusion, reported speech, negation, quotations and multiple clauses in paired tests.
3. Scope modifiers over the selected constituent. Fold the resolved forces in surface order through the current momentum math. Compare coefficients and score changes against the existing reader. Direct depth zero versus adjacency one changes coefficient values, so retaining old constants does not guarantee calibration.
4. Keep the question's missing role as a constraint on generation. Require completion of the grammatical obligations and preserve the relation and evidence status. Compare completed candidates with the predicted listener outcome. The seven-byte target cannot uniquely recover a sentence or even an actor. Searching a subset of word combinations cannot guarantee the global optimum over English.
5. Separate partial understanding from eligibility to teach. Neither a partial parse nor a guessed completion becomes an observed sentence or confirmed memory. Keep this work separate from live ranking until independent conversation trials measure errors, copying, latency and emotional fit.

## Why a question mark and a matching word are insufficient

On the test system, tools/check_question_paths.py compared two read-only searches on a frozen development voice across 120 histories. The local run uses the optional final argument `local`. Both search only observed question transitions, with the current action and object as the permitted content words and the incoming query excluded. The stricter run also requires a single initial question word, no repeated tokens and evidence for each later token after each earlier pair. This is a joint filter. It cannot isolate the contribution of distant context alone.

| Group | Local, any anchor | Stricter, any anchor | Local, both | Stricter, both |
|---|---:|---:|---:|---:|
| 36 recognized original gaps | 18 | 0 | 0 | 0 |
| 24 additional gaps | 22 | 12 | 8 | 0 |

The other histories include 48 controls and 12 missed qualifications. Both searches stayed silent for them. The stricter search still proposed “What is your car?” about a repair. The local search linked a door and opening in a question that failed to ask who performed the action. Neither result demonstrates useful clarification. No search result enters the normal draft competition, memory, or training. The stronger constraint to test next is whether a question seeks the unresolved participant or the relevant source confirmation.

## Test a restricted binding in the actual reader

The optional frozen-chat reader in this branch treats a positive predication as having one experiencer when both syntax and learned word use support that reading. It reuses the engine's existing pipeline hook after computing coefficients and before applying forces. The default bridge keeps its original calculation.

For each word, count the voice's learned triples ending in a period or exclamation. Let S count endings with a linking or intensifying predecessor and C count endings with a competing modal, infinitive or noun predecessor. Require S > C and at least two distinct supporting predecessors. The cue classes are supplied grammar. Membership of each candidate word comes from observed counts. These are counts of uses, not independent reviews. The 32,510-word development bank supplied 439 candidate words. Being a candidate does not establish a word's meaning.

Require a complete first-person report with a copula or present feeling verb, optional amplifier roles and one licensed positive emotional head. On the listener side only, require an implicit or absent target and a single DIRECTED_POSITIVE match spanning exactly the experiencer and head. Bind the target to that actor, recompute direction modifiers and remove that incompatible reversal. The reader then computes the ordinary momentum, intent and saturation. Questions, quotes, mixed clauses and incomplete inputs stay on the original path. This is a small grammatical experiment, not a general Lambek parser. Time, ambiguous identities and incident attribution still need their own evidence.

For “I am happy.” the listener moves from 103 to 164 on V and from 161 to 128 on I. The earlier ablation reached V 167 because it left the implied listener target in place. The speaker reading remains at V 171. In a fresh bank the repeated same-context examples alone do not enable a new interpretation. The state_scope test adds distinct contexts, saves and reopens the bank and tests eight words with different grammatical subjects from training. It also checks that conflicting evidence and fragments cannot establish the tested permission.

## Reproduce the restricted reader trial

Run on an isolated development copy from the root with the pinned engine available.

```sh
cargo test --release -p clanker-mind --features experimental-presence \
  --test state_scope
cargo build --release -p clanker-mind --features experimental-presence \
  --example frozen_chat
python3 tools/check_scope_bridge.py target/release/examples/frozen_chat \
  PATH_TO_COPY.words clanker
```

On the test system the paired read-only pass changed 46 of 72 candidate listener readings. Of 44 initially below-neutral readings, 41 crossed above neutral. All 328 controls were unchanged, as were all 400 speaker readings. No listener labels from human raters were available. Invariance and sign changes alone do not prove a more appropriate response.

In 24 three-turn synthetic chats, 12 positive reports and 12 negated controls were followed by either a topic shift and a direct recall question or a repair and an interpretation request. The listener change reached Clanker's own state in all 12 positive histories and persisted to turn three. All 72 draft lists, scores and winners were identical between the baseline and scoped readers. Across opposite reports the final draft scores or lists differed for each of 12 pairs, but each pair still got the same final reply. No final draft used the original state word. This lexical measure misses synonyms. The tank question also does not prove the preceding state was caused by the repair. The three bank files remained byte-identical.
