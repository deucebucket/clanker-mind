# Deep research prompt for Clanker Mind

## Mission

Act as a research lead with access to primary literature and public source code. Investigate how a small deterministic, non-neural conversational mind can learn what to bring into focus, preserve the direction of a conversation, and use that information to construct a grounded response. Design a system that can improve from experience without keeping a library of sentences. The intended deliverable is an engineering research report that a Rust team can implement, inspect and disprove.

Start with this paradox. The mind can have the right words, the correct topic, an estimate of the speaker’s mood and even a complete answer in its candidate pool, and still choose an unfinished sentence. What is missing between perception, memory, planning and choice? How can it tell the difference between helpful context and interference before it knows what the best answer is?

Explore widely before converging. Follow surprising connections, reason from failures, build competing causal explanations, and challenge the framing itself. Broad curiosity and exacting attention to detail are welcome. Give us the reasoning behind conclusions, equations, counterexamples and audit evidence. Avoid unsupported claims about human neurotypes, brain regions or consciousness.

## Read the actual project first

Inspect these public sources. Record the exact revisions reviewed and flag anything inaccessible. If code access fails, use this brief and explicitly label unverified assumptions.

- [Public implementation at the time of the observations](https://github.com/deucebucket/clanker-mind/tree/da25b2c8d79b636ed7fb9d9de8fd765e7aa57116). Read docs/memory-map.md, docs/cognitive-processes.md, docs/lambek-vadugwi.md and docs/source-audit.md. Trace crates/mind/src/mind.rs, history.rs, bin/clanker-mind.rs, crates/memory/src/company.rs, store.rs and the voice and word-web code.
- [Experimental code snapshot](https://github.com/deucebucket/clanker-mind/tree/b77c4483a84e34648a5b600089194476ea4eb381). Read crates/mind/src/mind/acts.rs and presence.rs, crates/memory/src/store/presence, the frozen_chat example and the evaluation tools mentioned below. Check feature flags. Distinguish research paths from the running site.
- [VADUGWI engine](https://github.com/deucebucket/clanker), [open experiment PR 82](https://github.com/deucebucket/clanker-mind/pull/82), [testing dashboard](https://clanker.deucebucket.com/tests#answered), [issue 203](https://github.com/deucebucket/clanker-mind/issues/203) and [issue 204](https://github.com/deucebucket/clanker-mind/issues/204). Also check issues 2, 29, 50, 56, 58, 61, 65, 68, 79, 85, 87 and 140 before proposing new work.
- Credit Joachim Lambek’s [The Mathematics of Sentence Structure (1958)](https://doi.org/10.1080/00029890.1958.11989160). Distinguish what the original calculus proves from later grammar research and the project’s proposed extensions. Treat prior AI-generated synthesis as a hypothesis. Cite actual sources for tense, reference, discourse, memory and affect.

Trace one complete input through the code. For each transformation show what survives, what is lost, which consumer actually reads it, when it is updated, and whether it can affect this decision or only a later one. Identify anything displayed by the interface but absent from scoring. Check if the team is solving the wrong problem.

## Constraints that define the project

- Deterministic CPU execution in Rust with reproducible arithmetic, explicit tie breaking, inspectable learned weights, word associations, grammatical evidence and VADUGWI. No neural inference, pretrained generative model, hidden LLM judge in the runtime, vector service or web dependency for chat. Researching neural work for transferable principles is fine. Derive the implementable non-neural equivalent and name its limitations.
- No scripted dialogue, answer templates, per-example patches, stored reply retrieval, sentence bank or reversible sentence encoding disguised as a barcode. Existing ephemeral text and the private review archive are separate. Keep the archive out of inference. No transcript replay as a memory solution. Explain the minimum transient information required for a turn, what expires, and how to prevent a sequence of word IDs from becoming a disguised transcript.
- Learn reusable structure and meaning from varied, complete, contextual examples. Interpret incomplete user input without teaching fragments as correct language. No forced short reply limit. Bound work by evidence, uncertainty, compute and grammatical completion. Explain how to handle failure to find a supported completion.
- Separate conversation, person and shared knowledge. A browser name is insufficient proof of identity. Never leak one person’s report into another chat. Keep source, certainty, time, correction and attribution distinct. A generated answer, repeated thought, prediction or dream is never independent confirmation of itself.
- People take priority over idle work. Use isolated read-only copies before any adaptive trial. No production changes. The aspiration is a coherent, continuously learning mind. Behavioral gains cannot establish subjective experience.

## What we have observed

Verify each point. Report discrepancies instead of silently reconciling them.

1. The live path keeps the previous visitor line, previous reply and its VADUGWI, and recent exact reply strings with decaying freshness. The direct drafting cue contains the new visitor line and the preceding mind reply. The previous visitor text also participates in later learning. Recent exact reply matching misses repeated clauses inside differently worded replies.
2. The subject tracker takes up to 32 distinct telling words per line, holds up to 64, applies 0.85 decay per line from either participant and drops weights below 0.1. It flattens order and refreshes words from the mind itself. Recall can return up to 12 words. These are separate limits. The word web is available knowledge, not a transcript of the active conversation.
3. VADUGWI represents valence, arousal, dominance, urgency, gravity, self-worth and intent on seven byte scales. The visitor has a smoothed state. The last eight visitor readings and whole-chat mean feed display context. Verify their actual scoring reach. Affective similarity cannot uniquely identify a proposition, actor or truth value.
4. The experimental reader separates a salutation, check-in, answer, reciprocal request, contrast, reminder and uncertain speech. The first tracker preserves only a few turn numbers and flags. Later comma clauses can invalidate an apparent answer. No universal semantic parser exists here.
5. In a controlled comparison of generated third replies after a visitor state report, visible repeated check-ins fell from 12 to 2 in 24 larger-bank histories. The smaller bank went from zero to zero, while 16 requests remained open. On a different 48-history comma trial every smaller-bank final winner was “Well, I’m doing.” A recognized complete draft, “Thanks, I’m feeling good.”, was available in every pool. A grammatical state report can still be false about the mind. Treat these as generated observations, never as desired reply strings.
6. A reader that passed 696 constructed boundary cases subsequently made 225 errors in 625 variants of later qualification. A repair passed the expanded 875 development cases. On two independently authored sets totaling 100 lines, the banks detected only 27 and 28 of 50 genuine answers, with zero false bindings among 50 controls. After inspecting those sets, modifier work raised recognition to 36 and 38. Those gains are now in-sample. Inspect tools/check_exchange.py, check_comma_links.py, audit_comma_transfer.py, check_unseen_answers.py, check_answer_replay.py, audit_answer_pool.py and check_topic_carry.py.

## Investigate the entire loop

Build a causal diagram from text through competing interpretations, reference resolution, active context, retrieval, intention, draft construction, verification, ranking, delivery, feedback and offline consolidation. For each interface give an input type, output type, invariants, error modes, confidence representation and an example of a downstream consumer. Explain exactly how the same evidence affects two different decisions without double counting it.

### 1. Define context pollution in measurable terms

Distinguish unused information, distracting information, stale but retrievable evidence, missing evidence, contradictory evidence, repeated self-generated evidence and genuinely harmful influence. A changed winner can be an improvement. An unchanged winner can mean that retrieval or the topic term is disconnected.

Define the marginal value of a memory conditional on the present request. Derive a practical estimate of utility, uncertainty and interference. Compare removing one item, removing a related group, swapping speakers, changing time, adding irrelevant but emotionally similar facts and varying the order of the same words. Include a case where neither of two memories helps alone but both together resolve the question. Explain how to approximate this without exponential search.

Design an active set organized around open obligations, people, events and goals, with a colder set accessible by cues. Compare this against a recency window, fading bag of words, compressed episode summaries, a graph of role-bound events and a system that reconstructs context on demand. Determine when to evict, suspend, resume, revise or deliberately forget. Derive adaptivity from measured benefit and cost. Do not assume a universal context length or choose a count because it sounds human. Test zero context and excessive context as controls.

### 2. Preserve structure without storing sentences

Show a compact representation for subject, predicate, object, modifiers, question variables, references, speaker, experiencer, target, polarity, modality, time, discourse relation, evidence source, confidence and revision history. Specify which fields may be absent. Distinguish unknown from contradicted, ambiguous, withheld, hypothetical and no longer true. Address collision, identity reuse, uncertainty, decay and recovery. Explain exactly which transformations are lossy.

Can a sentence have a useful structural signature that generalizes across paraphrases yet separates two names, subject swaps, negation, changes of tense and two senses of the same word in one sentence? Compare typed composition, dependency-based representations, event semantics, unification, weighted charts and relational or hypergraph approaches. Test the need for each component. Avoid treating a hash, word similarity or emotional match as proof of semantic equivalence.

Treat punctuation as evidence. A comma can introduce a request, separate options, enclose an aside, change attribution, attach a condition or reverse the point of a clause. Show how evidence on the right changes an interpretation on the left. Handle informal spelling, missing punctuation, lists, numbers, quoting, corrections, complicated subjects and genuinely incomplete messages. Explain how the system could learn which interpretations are useful from complete examples.

### 3. Combine systems into one testable design

Research at least five distinct traditions. Include dialogue grounding and questions under discussion, formal or statistical non-neural parsing, cognitive models of working memory and interference, information retrieval or truth maintenance, and feedback control or decision theory. Follow at least two less obvious connections, such as database incremental view maintenance, cache admission, sensor fusion, blackboard architectures, error-correcting communication or causal credit assignment. For each analogy identify the transferable mechanism, an assumption that breaks and an experiment. Reject weak analogies.

Construct three coherent end-to-end alternatives that genuinely differ in where they store uncertainty and when they commit. Include one minimal extension of the current code and one design that challenges its basic decomposition. Compare all three on identical evidence, measurable predictions, computational cost, learnability, failure recovery and privacy. Select a primary design and a fallback. State what result would change your recommendation.

Explain how word weights, learned order, association strengths, grammatical obligations, VADUGWI, the mind’s own disposition, estimated listener state and factual evidence interact. Separate the affect of a situation from the truth of a claim. Explain why a sad memory can be salient without making every later use of the same word sad. Show how to distinguish competing meanings without permanently forcing one category on a word.

### 4. Decide what deserves to be said

Separate understanding the request, retrieving its arguments, forming an answer plan, realizing the plan in words, checking the result and choosing among candidates. Diagnose which stage failed when the right answer is absent versus present but losing. Inspect the existing 14 score contributions and their ranges, correlations, signs and possible double counting. Test whether a warm generic reply can win by satisfying several correlated terms while ignoring the question.

Compare hard validity constraints, lexicographic selection, learned pairwise preference, Pareto filtering, calibrated penalties and abstention. Distinguish grammatical completion, semantic answer coverage, truth, user intent, emotional fit, originality and uncertainty. Explain what to do when every candidate fails. Design a reverse reading of each draft that checks who would be credited with which claim, what it would settle, what it would reopen and whether it invents a personal experience.

Design a small deterministic competition between independent proposals such as answer, clarify, correct, acknowledge or resume an older request. Show how to generate the wording from learned evidence without selecting a script. Estimate the value of asking for a missing variable against answering now. Contrast predicting one next turn with several possible trajectories and explain how wrong predictions are corrected. Keep imagined turns separate from observations. Include latency, stopping and interruptibility.

### 5. Learn without amplifying mistakes

Describe the path from one interaction to temporary belief, correction, repeated independent evidence, consolidation and retrieval. What changes immediately, what requires confirmation, and what can only be learned statistically? Separate explicit feedback, observed later responses, a model’s prediction error and an unobserved counterfactual. Specify a bounded update rule, attribution to the responsible component, decay, conflict resolution and how a later correction changes future behavior. Show how to learn a preference without learning a false fact.

Design useful idle reflection and dream work that can test alternative paths, identify gaps, reconcile duplicate evidence and schedule practice. Require a verifiable improvement on future held-out interactions. Show mathematically why repeating an internally generated idea a thousand times cannot make it a thousand independent observations. Include stability tests for feedback loops, drift, stale beliefs and interference between users.

## A critical result to explain

The [topic comparison](https://github.com/deucebucket/clanker-mind/issues/2#issuecomment-8212057075) held generated drafts and 13 other score terms fixed. Across 32 five-turn histories per bank, counting common prefixes once gives 88 decisions. On the larger copy, removing the mind’s own older topic contributions changed 1,624 of 1,813 scores and 10 winners. Using only the newest visitor line for that one term changed 25 winners. Eight repeated coffee follow-ups moved from an irrelevant apology to a specific but ungrounded claim about taking sugar in coffee. On the smaller copy, removing the mind’s own topic contributions changed none of 1,829 scores.

A follow-up read-only check found **zero topic links in the smaller copy** and 3,076,922 in the larger one. Among 129 telling-word occurrences across the 39 unique input lines in check_topic_carry.py, the topic graph recognized zero and 128 respectively. The smaller copy has other kinds of word and order links. It is a missing-channel control for this measure. Its null result cannot establish robustness to interference. Reproduce with frozen_chat BANK clanker roles topic-support --read-only and the sorted unique lines from histories() on standard input.

Explain how you would distinguish graph coverage, scoring scale, candidate quality, a disconnected signal, genuine beneficial continuity, and harmful interference. The same coffee prompt across eight backgrounds is one family. Never report 25/88 as a pollution estimate. Give a numerical definition for net harm, help, uncertainty and cases where the right answer was never available. Include a positive control that must move the score if the machinery works.

A [real public conversation](https://github.com/deucebucket/clanker-mind/pull/209) on build cf7d5c99 exposed a different failure. The test visitor mentioned a conversation about coffee. Two turns later it asked what the conversation was about. The first recalled word was coffee, linked through conversation at strength 0.5374. Zero of 21 drafts contained the word coffee. The winner was “That was really scary!” Contrast this with the unfinished check-in where a complete answer was already in the pool. Show how to distinguish failed recall, failed transfer from recall to candidate generation, and a ranking failure. A cue appearing in the web does not establish the relation being asked about.

A second measurement trap concerns identity. The site counts name-plus-browser profiles. Automated chats and fresh test browsers can dramatically inflate apparent social experience. Explain how to partition testing, trusted teaching, unknown visitor interactions and independent human review without fingerprinting people, merging by display name or assuming every new key is a new human. Include a protocol that avoids teaching on evaluation traffic.

## Work through concrete cases

For each case show the whole input, competing interpretations, which observations resolve them, temporary variables before and after, active and inactive memories, relevant numerical values, evidence status, plan, candidate constraints, predicted failure and a minimal pair that should reverse the decision. Use invented numbers only when labeled illustrative. Specify what should remain unknown. Give acceptance criteria in terms of meaning and provenance. Do not prescribe a target reply string.

1. “Hey, how are you?” The mind returns the greeting and asks back. “I’m fine, but you didn’t answer my question.” Then “How are you?” Keep the two obligations independent. Repeat with a later explicit invitation to ask again and a genuinely changed situation.
2. “The work is rewarding and frustrating.” Then “It can be, but it’s one of the best jobs I’ve had.” Compare the reverse order and a case where the negative experience concerns someone else. Carry both the cost and the speaker’s conclusion.
3. Compare “I’m fine, if I sleep,” “I’m fine, she said,” “I’m fine, but she isn’t,” “I’m fine. She said something,” and “Fine, worried, or exhausted?” Explain how punctuation and attribution interact. Include a proper name used as an address, an appositive, a decimal number and a list.
4. “I, Miss Merlot, miss wine!” Identify both uses of the same token. Compare “Who’s finished the work?” with “Who’s finished?” and “The engine won’t start” in a current failure, a prediction and a quotation. Preserve unresolved ambiguity.
5. A visitor identifies their cat, switches topics for many turns, corrects the name, then asks about the cat. A different visitor uses the same name for a sibling. Repeat with a withheld fact and correction of a correction. Show how the old claim remains historically traceable without competing as current truth.
6. A discussion about a sick relative switches to “beating a topic to death,” then returns to the relative. Contrast a dark joke with bereavement. Explain why affective similarity alone can mislead and how to avoid unnecessary intrusion.
7. A paragraph describes a restoration project, asks for a color choice near the end, lists three alternatives and returns to the original project. Repeat with identical nouns but a different final question, an explicit refusal to choose, and genuinely missing information.
8. A numerical request appears inside unrelated conversation. Separate the learned wording and binding of operands from exact counting or arithmetic. Repeat with a missing operand, a negated request and a quoted question.
9. The visitor asks what came after the mind’s first greeting. Distinguish knowing a prior speech act from reproducing exact text that is no longer present. Show how to avoid fabricating a quotation or an apology.
10. Construct three entirely new adversarial cases where your best design fails, including one that only fails after a long conversation. Repair one and report the new failure that the repair could introduce.

## Evidence and experiments

Search primary papers, replication studies, negative results, implementations and relevant historical systems. Trace citations across disciplines. Aim for at least 20 strong sources if available, including foundational and recent work. Cite each substantive claim inline with DOI or stable URL and a relevant section, page or table. Include a table of mechanism, source, original task, measured effect, limitations, transfer assumptions and a test in this project. Separate direct results, engineering extrapolations and original hypotheses. Never invent a citation, quote, benchmark run or numerical result.

Design a preregistered evaluation with independent scenario families, unseen authors, withheld constructions and domains, multiple frozen banks, blank and taught controls, and spontaneous multi-turn user interactions. Compare fixed-pool rescoring, regenerated conversations that can diverge and long-term learning in separate experiments. Randomize and blind quality comparisons. Treat paraphrases and repeated backgrounds as clustered data. Give power assumptions, uncertainty intervals, practical effect sizes, failure costs, correction for repeated model selection and sample stopping rules.

Measure at least request coverage, subject and role preservation, unsupported personal claims, appropriate uncertainty, false bindings, repeated settled questions, missed legitimate reopenings, useful clarification, emotional fit, candidate availability versus selection, incomplete output, novelty and copying, cross-user leakage, correction retention, catastrophic interference, calibration, CPU time, memory growth and tail latency. State a numerator, denominator and decision rule for each primary metric. Include tests where a new feature must stay silent. Define when to keep an experiment isolated, when to revise it and when to abandon it.

## Required deliverables in order

1. A one-page diagnosis. Specify the single most informative next experiment, its control, prediction, falsifier and which finding would change the next engineering decision.
2. A verified map of the current implementation and a separate proposed architecture in Mermaid. Mark read paths, writes, temporary state, durable state, human feedback and idle-only operations. Show which flows cannot reach the live scorer.
3. A comparison of three full designs, an evidence matrix, and a justified recommendation. Include one creative synthesis that no single source directly proposes. Attribute the borrowed pieces.
4. A mathematical specification with units, ranges, priors, normalization, missing values, cold start, uncertainty, learning rates, saturation, decay, deterministic ties, computational complexity and at least two worked numerical examples. Identify any parameter that must be learned experimentally.
5. Rust-oriented types and pseudocode for a complete turn, a correction, a topic change and return, a background review and an interruption. Give the smallest changes to existing modules, a minimal independently testable prototype, and a migration path with no destructive reset.
6. A reproducible evaluation plan, dashboard fields and proposed issue updates. Assign dependencies, acceptance criteria, risks and a stop condition to each issue. Reuse existing issues where possible. Include a first 48-hour experiment and a longer research program. Do not publish or modify the project.
7. A red-team critique from the perspective of a skeptical computational linguist, a Rust systems engineer and a learning scientist. End with five precise open questions ranked by expected information gain.

If the evidence points away from adding more memory, say so. If better context cannot help until the generator or scoring rule changes, demonstrate why. The goal is to discover the smallest connected change that lets the mind learn from an experience, apply it in a genuinely new conversation, explain the evidence it used and correct itself when shown it was wrong.
