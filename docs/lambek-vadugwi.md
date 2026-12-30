# Where syntax can improve VADUGWI

**Offline research.** The commands below refer to the [experimental implementation](https://github.com/deucebucket/clanker-mind/tree/4b33314fdb692d5b0ad2e672e91777d97b857bf4). See the [sentence structure guide](sentence-structure.md) for the original grammar and the [math guide](vadugwi.md) for the deployed equations.

Jerry supplied *Lambek-VADUGWI Unified Architecture* (Gemini synthesis, 29 Dec 2026). Sections 2–3 motivate separate role binding and affect evaluation. Sections 5–6 motivate checking the meaning of generated questions and testing perspective errors. The document is a research proposal. The original grammatical reference is Joachim Lambek, [The Mathematics of Sentence Structure](https://doi.org/10.1080/00029890.1958.11989160), 1958. The affect extensions and experimental results below are separate from Lambek's work.

## What happened in V8

Run `python3 tools/check_perspective_scope.py` with the pinned engine f021c82. This paired ablation temporarily omits only DIRECTED_POSITIVE from the detector output in the test process. It does not change role recognition, train anything or implement the proposed calculus.

On the test system the 156 constructed inputs gave 312 readings across both perspectives, each compared with and without the detector. For “I am happy.” the listener trace assigns the actor OTHER_REF and an implicit SELF_REF target, reaches V 169 at the adjective and applies DIRECTED_POSITIVE with confidence 0.65. The final listener V changes from 103 to 167 when omitting the match. Speaker V stays at 171. Six of twelve first-person state reports crossed from below neutral to above neutral for the listener. None of the twelve negative controls changed. Three negated self-reports, six contrasts and two embedded cases also changed on the listener pass. These are sensitivity measurements. We have no independent labels for the correct listener affect.

The paper’s other example, “The engine won't start.”, does not exercise high-valence mundane damping in this revision. The loaded force for start is (0,5,0,0,12), below the absolute valence threshold of 25. Neither the absence of a large valence shift nor the negation alone establishes how long the failure will last.

## What to implement and what to test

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

Run on an isolated development copy from the root with the pinned engine available.

```sh
cargo test --release -p clanker-mind --features experimental-presence --test state_scope
cargo build --release -p clanker-mind --features experimental-presence --example frozen_chat
python3 tools/check_scope_bridge.py target/release/examples/frozen_chat PATH_TO_COPY.words clanker
```

On the test system the paired read-only pass changed 46 of 72 candidate listener readings. Of 44 initially below-neutral readings, 41 crossed above neutral. All 328 controls were unchanged, as were all 400 speaker readings. No listener labels from human raters were available. Invariance and sign changes alone do not prove a more appropriate response.

In 24 three-turn synthetic chats, 12 positive reports and 12 negated controls were followed by either a topic shift and a direct recall question or a repair and an interpretation request. The listener change reached Clanker's own state in all 12 positive histories and persisted to turn three. All 72 draft lists, scores and winners were identical between the baseline and scoped readers. Across opposite reports the final draft scores or lists differed for each of 12 pairs, but each pair still got the same final reply. No final draft used the original state word. This lexical measure misses synonyms. The tank question also does not prove the preceding state was caused by the repair. The three bank files remained byte-identical.
