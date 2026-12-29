# How Clanker can learn between turns

The design goal is continuous learning with traceable calculations. Human abilities suggest questions to test. The names of processes on the display are descriptions of software work. No test here establishes consciousness, subjective experience or a complete model of a human brain.

## What carries between events

An observation comes from a real input. A prediction is a calculation made before the outcome is known. A hypothetical outcome has no observation attached. Only observed evidence enters the learning paths. An idle thought can direct attention to an existing word. Neither its generated wording nor a hypothetical outcome goes into the learner.

For the same weights, ordered turns, completed tick numbers and quiet intervals, idle selection uses deterministic graph traversal and seeded sampling. No browser supplies the words. Elapsed time schedules the nap. Arrival times, contention and server restarts can change which computations run. The worker checkpoints its search position and a separate numeric trail of settled word references, cue times and nap phase. Offline time pauses this clock. An accepted chat or book clears the trail. When the trail is damaged, the counter differs, the bank checksums change or a word no longer qualifies, exploration starts from the next available position without the old cues. Missing or damaged counters start at zero. Pending reviews still start empty. The journal remains an output for readers.

| Process | Evidence and calculation | Status and next test |
|---|---|---|
| Perception and emotion | Engine classes, phase and seven VADUGWI values of a complete remark | Active. A strong feeling alone cannot resolve the subject of a claim. Check contextual errors separately. |
| Attention and association | A subject carries weighted words. Graph links reflect co-occurrence above chance. Independent two-step routes add their products. | Active. Compare against the same conversation with the order changed and the same words present. |
| Working memory | The speaker, earlier turns and decaying topic evidence influence the next turn. Idle attention holds up to 16 individual middle words and a bounded trail. | Partial. The reversal test in #65 shows that a topic can survive while the identities switch incorrectly. |
| Roles and speech | A contextual tagger records uncertain roles. Word-order counts and earlier pairs guide generation. The chat scorer compares whole drafts. | Partial. Check entire propositions, polarity, corrections and references across speakers. A likely ending can still be nonsense. |
| Prediction and feedback | The chosen draft predicts a listener state. The next measured turn adjusts the listener model. | Active. The state is an estimate from text. The predictor evaluated in #65 for longer horizons stays off. |
| Review of past decisions | A measured follow-up completes a numerical observation. Larger prediction errors are considered first. The current listener model is applied again to the original readings. | Read-only. Compare calibration on later unseen turns before letting a review influence choice. |
| Rest and recombination | After 60 quiet seconds an 18-second nap uses a smaller graph window. It starts from a recently reinforced settled word or a prior bridge, and tests fresh routes. | Read-only. Test a full night against a matched awake copy before proposing a change to learned memory. |
| Quantities and causal reasoning | Exact operations and learned cues have separate development evidence. | Experimental. Compare novel wording and role changes, verify answers, and preserve the original operands through drafting. |
| Curiosity and planning | A missing relationship, a contradiction or an unresolved goal could direct attention. | Partial. The input trace checks possible missing information against existing question drafts. Predict how an action changes the remaining uncertainty, test against later evidence, and discard imagined events. |
| Self-model and social understanding | Compare predicted and observed behavior across turns, tracking the speaker and source of each claim. | Open. Test retractions, viewpoint, uncertainty and identity isolation. No personality scripts. |
| External perception and action | #64 describes a possible future evidence source. | Disabled. Require provenance, correction, bounded access and privacy tests first. |

## Reading the review numbers

For seven-coordinate vectors, the distance between two readings is the square root of the average of the seven squared differences. The prediction error compares the original prediction with the estimate after the same participant's next measured turn. The alternative difference compares two predictions recalculated under the same updated model. The score gap is the original winning score minus the strongest retained alternative score. A large difference cannot tell us that a different answer would have helped.

A pending comparison holds a participant key and numerical draft information for at most 64 participants. Starting a new conversation removes that participant's pending comparison. Completed comparisons drop the key, retain at most 128 observations in RAM and are consumed once. Chat text and alternative wording do not enter this queue or its public results.

## Reproduction

Use isolated development weights on the test system and leave sealed tests alone. The active experiment is #66. The broader acceptance tests belong to #10, #11, #56, #58, #61 and #65. See [WORKLOG](../WORKLOG.md) for measured results. A simulated day checks scheduling, repeatability, work bounds and observations. It cannot establish 24-hour operational stability, language understanding or an improvement in future replies.

## What a thought can demonstrate

A word-web edge counts meetings while a topic is active. It can cross turns. An indirect route has two of these edges. If multiple intermediate words support the same endpoint and the two endpoints have no direct settled edge, Clanker adds the products of route strengths. The display shows the strongest intermediate word on the best supported indirect link, or the strongest individual route if no such link qualified. The number of possible links describes this search.

The voice does a separate calculation. Starting from a word in that path, it tries three seeded continuations. A neighboring pair needs a settled count of at least two. The next word can gain weight from the immediately preceding pair or from an earlier pair in the context. For each candidate stopping point with at least two recorded endings, the score averages the log probabilities of its joins and ending over the word count. A missing supported ending is shown explicitly. Three attempts can converge on the same wording.

Word order is directional. A three-word count measures how often the last word followed the preceding two. Overlapping triples can all be familiar even when their combination is new. Zero means the current settled counts lack that sequence. Filtering and past changes to the weights make claims of historical novelty unreliable. The journal records counts at the time of generation. Older records omit data that was never measured.

## Incomplete input and curiosity

The web service excludes all unreviewed chat from direct grammar, order, shape and ending training, even a well-punctuated message. It still learns word associations, individual classes, facts, topic links and listener feedback. The offline training paths apply structural checks before learning. A suspect turn holds its whole group out so the two surrounding turns never become an invented exchange. Ordinary chat without punctuation can be perfectly meaningful.

The input trace distinguishes an open boundary, an apparent cutoff, a missing role or operand and a possible reference without earlier turns. On a suspected gap, Clanker checks its actual drafts for an interrogative sharing a content word with the input. Earlier-turn availability is scoped to the current participant. Availability does not guarantee that those turns resolve the missing information. Lexical overlap can miss a paraphrase or surface an irrelevant question. No question gains a score bonus. A follow-up needs evidence that it resolves the gap before it can count as a successful clarification. See #67 and #68.

## Inspecting a turn

Open **Context** under a remark for its valence, estimated speaker state, listener reading, disposition, current state, desired message, selected message and forecast. The target is calculated separately from the observation. The existing solver aims toward baseline without lowering valence, dominance or self-worth below the current estimate. The reply scorer already considers affect and topic. The new display cannot decide that a particular event was happy, sarcastic or sad.

Open **Word web**, choose a focus and compare **Learned**, **In context** and **Previous turn**. The last option needs a matching focus. Select a circle to see actual counts and the projected weights. Labels set a minimum circle size. Its strongest visible link increases that size. The neighborhoods use settled counts of at least 20 per endpoint and at least three meetings with a positive excess over chance. The display shows up to six focus words, six neighbors each, two new neighbors per branch and four cross-links. The previous comparison exists only in the browser.

The inspection calculation gives the current reading 60% influence, the last eight participant readings 30% and the earlier participant mean 10%. The recent window overlaps the mean. Without history it uses the current reading alone. All seven coordinates are accumulated as numbers. Reset and restart discard this temporary context. It does not replay old messages or recover who did what from an average.

For each edge let B be normalized excess co-occurrence, F the exponential of negative six-axis feeling distance divided by 64 and S the summed support from other current cues and up to twelve faded topic words. The display computes B × (0.4 + 0.6 F + 1.3 S / (0.04 + S) + P). P is 0.4 when this participant has supplied the link twice, including the latest input, otherwise zero. These are illustrative coefficients. The projection neither updates the learned links nor chooses replies. Reversing two roles can preserve the same association. See #56 and #65 for the separate role-order tests.
