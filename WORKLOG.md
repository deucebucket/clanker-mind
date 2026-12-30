# Work log

One file to read, or to send, for what Clanker Mind is, what was measured, and what did not work. New entries go on top. Every number here was measured; where it was measured is said beside it.

### 30 Dec · #210 · Where the requested topic disappears

The live coffee example had a personal link absent from the frozen trials. The offline trial is a mechanism comparison. It cannot reconstruct the live history. Run tools/audit_topic_route.py BINARY BANK clanker with no flags, --visitor-subject and --topic-binding separately. Each copy gets 60 three-turn histories from 12 topics. All replies are generated. The words used for evaluation stay outside the search. The probe traces presence in the search input, vocabulary, learned use, positive gain, selected seed, completed paths before pruning, final candidates and winning text. A word match can be incidental or misleading.

On 36 direct and two-source questions per copy, ordinary search delivered a draft containing the target once in each bank. None of the 12 direct cases on either copy reached a draft with the target. With all visitor topic words active both requested and competing topics entered search on every two-source question. All 12 hypothetical topics also entered search on each bank. The correct word appeared in three of 36 pools on the smaller copy and two on the larger. No winner contained the requested word. Topic weight alone left the generator mostly unchanged.

At d7d3806 the alternative stores only a referent word, one topic word and its source turn in a private frozen conversation. Conflicting reports suspend retrieval until explicit correction. This is a programmed English grammar for explicit about-relations with a single content word. The graph supplies the weight. No new claim or response wording is supplied. tools/check_topic_binding.py BINARY BANK clanker passed 1,056 development cases per bank including 18 intervening questions, changed subjects, quotes, incomplete input, negative and conditional reports, conflicts and corrections. This does not establish general reference resolution or withdrawal safety.

With selective binding the right topic entered all 36 searches on each copy. The competing topic entered four of 24 two-source searches on the smaller copy and seven on the larger, down from 24 on both. Every supported topic was known and used. Positive gain held for 30 and 31 of 36. Only three became seeds in each bank. There were seven and four completed-path hits before pruning and just three pool hits on each. All six pool hits concerned the same word, history. The smaller copy’s one matching winner was “I was the history.” The larger copy claimed personal experience and asked which book. Neither is a reliable answer. This is a search bottleneck even with the right relation. No complete visitor line was copied by a final winner. The 24 controls per copy did not receive a new relation.

At 4b33314 add --topic-focus alongside --topic-binding. Matching the requested seed’s attention to the strongest existing one put it among the selected words in all 36 target searches per copy. In 27 and 21 searches the completed paths contained the target, with 27 and 19 surviving into draft pools. Only one winner per copy mentioned it, the same two history cases. Each copy also gained one winner mentioning the competing word. For coffee the smaller copy proposed an evaluation of coffee and a question about a coffee place, then chose “I think it was.” Increased word coverage did not resolve the relation. Strict Clippy, 135 memory and 17 mind tests passed with one mind test ignored. Keep this comparison off production.

### 30 Dec · #2 #65 · How much old context can influence a choice?

At b77c448, tools/check_topic_carry.py BINARY BANK clanker compared both speakers’ topic words, only visitor topic words with the same elapsed decay, and only the newest visitor line. It recomputed just the topic term on identical generated candidates with all other terms fixed. The original score had to match exactly. There were 32 five-turn conversations per frozen copy across eight topics. Counting the shared prefixes once gives 88 decisions, including eight opening controls.

On the larger copy 777 of 2,033 active word entries across decisions came only from the mind’s replies. Removing that contribution changed 1,624 of 1,813 draft scores and 10 of 88 winners. Removing all older topic words changed 25 winners, including eight of 16 turns in the switch condition and zero of 16 in the contrast condition. On the smaller copy 345 of 1,601 entries came only from the mind, yet removing those words changed zero draft scores out of 1,829. Neither intervention changed any winner there. Check the coverage of the learned topic graph before interpreting that null result.

These are influence counts. They cannot establish a pollution percentage. The current-only comparison still retained the previous reply cue, smoothed affect, word recall and generated pool. On a repeated coffee follow-up it promoted a topically specific answer with an ungrounded personal claim. Removing context does not guarantee a true answer. No independent quality labels or deployment.

### 30 Dec · #50 #203 · A complete answer was available

At bf4893f, tools/audit_answer_pool.py BINARY BANK clanker ran 72 three-turn histories per frozen copy. The audit checks the exact winner and all 14 terms. It asks separately whether the experimental reader would count each candidate as settling the final request if presented alone. This is a mechanical check, not a quality or truth judgment.

On the smaller bank all 48 comma histories produced the same unfinished winner, “Well, I’m doing.” The highest scoring recognized answer that lost was “Thanks, I’m feeling good.” in every case. All 1,104 drafts were generated, with 48 pools containing a recognized answer and zero recognized winners. On the other 24 histories all pools also contained one and only eight won. On the larger bank the corresponding figures were 47/48 and 20/24. Even recognized winners can include unsupported claims about bodily sensations. Avoid giving any first-person claim a bonus simply because it would close an open request.

The recognition checks on the earlier 100 comparison lines after adding degree, time and coordinated descriptions reached 36/50 and 38/50 answers with zero false bindings among 50 controls per copy. The next comparison isolates the topic contribution to the score. No public scoring change.

### 30 Dec · #204 · What does the comma connect?

At 97a0325 the isolated exchange reads the byte gap between parts. It keeps sentence membership, distinguishes an introduction, aside, contrast, addition, alternative and list, and leaves other continuations unspecified. A numeric separator between digits does not break the number. The label is a grammatical hypothesis. It does not prove the meaning of a clause. The reader uses those links to withhold state evidence from a choice. A detached opener can precede a short answer. Nothing is written back to the bank.

tools/check_comma_links.py BINARY BANK clanker passed 696 combinations per frozen copy. Comparing tools/check_answer_replay.py BINARY BANK clanker --answer-parts summaries and third-turn state decisions to 202b672 showed no change on either original set of 48 conversations. This prompted a separate test of backward scope. At 4cd4981, tools/audit_comma_transfer.py BINARY BANK clanker found 225 errors in 625 cases on each copy. Nine of ten qualification families settled a question prematurely. The examples include a condition after the report, a speaker attribution at the end and a choice without a final list comma.

At f4fdea0, an attached qualifier can withhold the earlier state before either speaker consumes it. With 250 additional controls for independent clauses the development result was 0 errors in 875 cases on each copy. The 696 boundary, 966 exchange, 60 opener and 596 candidate checks also passed per copy. Strict Clippy passed. The mind library passed 17 tests with one ignored. The counts reuse forms systematically and are not independent estimates of conversational success.

Two agents independently wrote and labeled 50 replies each before seeing the implementation or the other set. tools/check_unseen_answers.py BINARY BANK clanker runs each in a fresh exchange with a supplied question. Set A included one punctuation-free non-answer, retained as written. Of 25 genuine answers per set the smaller copy detected 11 and 16, the larger 11 and 17. Both rejected all 50 non-answers. The main failures include degree modifiers, coordination, time adjuncts and indirect answers. These are synthetic evaluation lines with author-provided labels, never training or reply candidates. Once these failures have been inspected, reusing the sets measures regression only.

In tools/check_answer_replay.py BINARY BANK clanker --answer-parts --commas at ca84597, both copies left all 24 qualified reports unbound. The larger copy kept all 24 reciprocal questions there. In 24 direct-report histories, 23 had evidence for an answer on the larger copy and 20 on the smaller. A short answer required a prior question. The first harness assumed the generated opening always asked one. The results above use the corrected harness. On the larger copy the visible question forms fell from 24 to 5, including one exchange without a supported answer. Of 96 added candidates 19 won. The smaller copy never asked and produced the same unfinished final reply in all 48 cases. No third-turn winner exactly copied an input. The question counts include several paraphrases and cannot by themselves show a question was redundant.

After inspecting the two evaluation sets, the reader gained degree and time modifiers and a check for every coordinated description. It still needs learned state evidence for each head. On replay recognition rose to 36 and 38 of 50 respectively with no false bindings among 50 controls on either copy. These are development gains. We need new unseen trials before making any claim of generalization.

### 29 Dec · #203 · Which participant still needs an answer?

Live build b6ff3b0b uses a per-conversation map keyed by the whole recent reply. An exact match costs 2 points at the next turn and fades by a factor of 0.85 per turn. A different opening bypasses that comparison even if the last question is identical. The visible count of earlier turns does not prove each question has been resolved.

In draft #82 the experimental presence can also keep independent turn numbers for the visitor’s question about the mind, the mind’s question about the visitor and the visitor’s latest reported state. The reader marks UTF-8 spans for greetings, questions, reports, acknowledgments, contrast, reminders and uncertain speech. In the reported example, the greeting did not settle the state request. The visitor’s answer cleared only the reciprocal request. One turn later the repeated question cost 1.7 points while the separately complete answer received no such penalty. No new sentence is kept by this tracker. The existing exact-repeat mechanism remains unchanged. Short state readings depend on learned word evidence and the programmed grammar is limited to present check-ins.

The first split at 191c75c lost the referent after a thank-you and misread reported and conditional speech. The first repair at 54943b4 revised 10 of the larger copy’s 24 third turns with state reports. It sometimes substituted another reply with the identical question after a detached qualification. This is why the final comparison also counts visible questions independently of the tracker.

At a8663bf, tools/check_exchange.py BINARY BANK clanker --verify checked 966 controlled histories per copy, including 432 repeats, 384 different requests and responses, 120 unresolved cases and 30 explicit reopenings. tools/check_answer_parts.py BINARY BANK clanker checked 596 unique histories per copy. On 80 it returned a complete independently punctuated answer preceding a redundant question. It declined the other 516, including incomplete or joined clauses, quoted and conditional reports, unrelated questions and requests to ask again. All passed. These are development tests using supplied lines. They do not establish spontaneous success.

At 202b672 the same checks passed with 60 extra opener and time controls per copy. A detached “Well,” no longer settled a request by itself. tools/check_answer_replay.py BINARY BANK clanker --answer-parts compared 48 three-turn conversations on each frozen bank against the unchanged scorer. The prompts were supplied and all replies generated. In the larger copy, among 24 third turns after a state report, visible repeat forms fell from 12 to 2. Of 55 extra candidates, ten won. Both remaining repeats followed an intervening remark about the weather. The smaller copy went from zero to zero with no additional candidates. The tracker still showed 16 requests pending there and four on the larger copy. The smaller copy produced twelve unfinished replies ending in “I’m doing.” Counting repeats alone hides this failure.

All 24 third-turn controls on each copy kept their winners, including the larger copy’s 12 check-ins after unresolved reports. None of the third-turn winners exactly copied a complete supplied line. This comparison checks a limited set of question forms, the 14 score components and bank snapshots. No test here establishes emotional fit, general semantic coverage or successful correction of a mixed appraisal. No live ranking change.

### 29 Dec · #68 #203 · Asking about missing words, and when to stop asking

Draft #82 at 58691c4. Run tools/check_nominal_search.py BINARY BANK clanker with and without --fresh. A position becomes available when at least two other distinct nouns with learned noun evidence support a question ending there. The graph supplies each prefix. The experimental reader supplies the grammatical constraints and the unresolved word or modified noun. It rejects address punctuation and separates yes-or-no questions from questions starting with an interrogative word. Only the offline comparison sees these proposals.

On 16 new supply gaps the old top path included the target in two smaller and four larger cases, including two larger address matches. The new candidate included it in all 16 per copy. Both stayed inactive on the 48 fresh controls. On the earlier 72 gaps both went from 14 literal target matches to 68, with no searches on 44 controls. These trials checked identical winners, 14-term pools and proofs between the two searches and unchanged word banks. Word coverage cannot establish usefulness. Every new supply result used the same opening. In tools/audit_question_competition.py BINARY BANK clanker the opening had 42 and 52 distinct noun witnesses. Ranking by graph score alone left all 24 inventory winners unchanged on each copy. The grammar still limits the competition.

The early version dropped an article and excluded “can” because of its usual role as a helper verb. At 224504c, tools/check_reference_search.py BINARY BANK clanker PRIOR compared 100 histories per copy with 58691c4. Before, 38/44 had a candidate and none had the definite article. After, all 44 per copy had one, including eight new examples. No search fired on the 56 controls per copy. The leading question can still be vague. Changing training counts in both directions changed the question structure in isolated tests. All 154 memory release tests and strict Clippy passed. No live scoring change.

### 29 Dec · #68 #140 · Can a missing role reach a learned question?

At 732df16, rerunning tools/check_packed_choices.py BINARY BANK clanker --guarded on both frozen copies kept all 96 continuing pairs and cleared all 48 interrupted pairs per copy. Neither proposed a choice, including all 36 cases previously answerable on implicit transport assumptions. The live picnic replay now kept strawberries and tea from turn two and attached the reported concern to the thermos on turn three. Both copies still had zero relevant final drafts or separate question paths for this particular gap.

At 5b26a08, tools/check_gap_search.py BINARY BANK clanker replayed 116 histories twice per copy, once with ordinary diagnostics and once searching learned question paths after the decision. Pair, winner, full scored pool, proof and gaps matched byte for byte on every turn. Word bank snapshots stayed unchanged. All 44 controls per copy ended without a gap or a question search. No search output entered chat or became a new observation.

Of the 72 unresolved requests per copy, ordinary draft pools contained a question with a relevant label in zero smaller and two larger cases. None won. The separate search returned a question sharing at least one label in 16/72 smaller and 20/72 larger cases. Both returned six on 16 missing resources, two on 16 missing relations and zero on 16 contradictions. For 24 container reports they returned eight and twelve respectively. No top path covered both labels where two were present. None copied a full input turn. Option orders repeat the same vocabulary, so these counts are paired observations and do not represent independent meanings.

“What about eggs?” appeared for a missing ingredient. “What do you have any pictures?” was malformed. “What is it, honey?” treated the contents of a jar as a form of address. A path is neither an answer nor proof of useful curiosity. The next evaluation needs to distinguish address from reference, competing question structures from a single coherent structure, and asking what is missing from merely naming a familiar subject. Test on unfamiliar senses, both orders and already resolved controls before using any output in ranking. The release memory suite passed 150 tests and strict Clippy passed.

### 29 Dec · #68 #140 · What went wrong at the picnic?

The live picnic in #200 ended with “Well, we can get!” after a question about packing something else because the thermos had a crack. At 8e821c0 the two frozen replays had 48 final drafts between them. None named strawberries, thermos, tea or crack. Draft #82 keeps the following experiments off the live engine.

With tools/check_packed_choices.py BINARY BANK clanker, the original reader missed the offer on all 144 histories per copy. These are six sets of words in two orders and twelve conditions. At 95f67db add --assert. Both copies tracked the two heads and their offer turn in all 96 continuing decisions and dropped them on 48 interruptions. On 36 reports involving a possible problem per copy, the smaller copy had zero and the larger four pools with a question naming either relevant word. Neither sent one. A lexical overlap would still need independent review. On 36 direct inventory decisions the smaller copy said the expected word 32 times and the larger 36.

That apparent success hid a serious error. In tools/check_of_scope.py BINARY BANK clanker both proposed an answer on all 32 misleading cases per copy. Having dogs cannot establish possession of a photo of dogs. The first model treated the second noun of every accepted “of” phrase as contents. On 16 ordinary transport cases it proposed the expected word 16 times and said it 12 times per copy. At 732df16 we required explicit evidence for the relationship. Both the 32 unsupported proposals and the 16 useful ones fell to zero per copy. This is a costly abstention rule. It cannot use general knowledge to infer a likely relationship.

With tools/check_relation_lesson.py BINARY BANK clanker, the speaker states the inventory, then explains a use, changes the inventory, reports a problem or confirms the container can still be used. Four unrelated word sets in both orders and ten conditions yielded 80 histories per copy. The test checks the exact source of the association, the inventory and both option roles. All 24 supported words entered the pool per copy. The smaller voice said 8/8 after an explanation, 8/8 after a correction and 8/8 after confirmation. The larger voice said 6/8, 8/8 and 4/8. Neither proposed a decision or answered with a lone option on the other 56 histories per copy. Those include quotation, withdrawal, wrong item, wrong owner, wrong contents, missing relation and new damage. No final reply matched a whole input turn. That does not rule out copied spans or irrelevant replies.

The experiment uses programmed grammatical forms and speaker-local evidence. It never treats a generated question or a defect as evidence of stock. A new report can suspend a choice and an explicit confirmation can clear the concern without creating an inventory. Unrecognized wording can still erase the decision. A separate source for the confirmation is not exposed in the winning proof. No durable semantic change, open conversation gain or useful spontaneous clarification has been established. The memory release suite passed 150 tests and strict Clippy passed for memory and the frozen example.

### 29 Dec · #140 #145 · What did art night reveal?

In the live exchange recorded in #198, the speaker had paints and blank cards and linked a shortage of glue to lanterns. Clanker apologized. The reader needed to distinguish a missing requirement for postcards from missing stock. Neither the comparison nor these tests teach a permanent preference or a reusable reply.

Draft #82, tools/check_project_choices.py BINARY BANK clanker at 16d4a02, then add --choice-gaps at 6d477bd. Each run starts 160 separate conversations per frozen word bank. The earlier reader found zero of the 64 supported pairs per copy. The revision matched all 64 and supplied the expected word to every draft pool. It binds an action, modifier and head to each option and checks all three requirements and inventory sources. We checked the option order, source turn numbers, all 14 score contributions, the actual winner and unchanged word banks. The smaller copy gave the exact word 60/64 times and the larger 58/64. All ten misses occurred in both orders. For example, when the facts supported muffins, the larger copy said “Sounds delicious!” No winning text equaled a full input turn. That check cannot rule out shorter copied spans.

Neither comparison proposed an option in the other 96 histories per copy and no winning reply named either option there. The gap checks covered 16 missing resources, 16 missing relations and 16 conflicts per copy. The remaining 48 involved a misdirected shortage, quotation or withholding. The reader can lose the entire decision on unfamiliar wording. Silence on a control alone does not demonstrate understanding.

On the six-turn replay, both readers identified the postcard gap from turn one. The smaller voice still answered “I can get.” and the larger “Sure. Let's go.” After the speaker explicitly connected paints and blank cards to postcards and glue to lanterns on turn four, both said “postcards”. After the speaker acquired glue and ran out of paints on turn six, both said “lanterns”. The public conversation remains unchanged. The reader cannot yet turn its evidence gap into a useful question.

On tools/check_project_transfer.py BINARY BANK clanker at bb8ec3a both copies gave 6/15 exact answers and made no proposal on nine controls. All nine changed forms failed. We added parsing for offers as questions, resources before actions and standalone statements of shortages. These are programmed grammatical changes. This set now measures regression. The next 24 cases in tools/check_project_combinations.py combine new activities with switched order and corrections. All 146 release memory tests and strict Clippy checks passed for the revised reader and frozen example.

For #145, replaying the corrected muffins request in offer order muffins then pancakes at 6d477bd showed both copies said “pancakes” first. After correction, “I think I'll try to be.” beat “muffins” by 0.080 on the smaller copy. On the larger copy “Sounds delicious!” won by 1.026. Relative to the supported word, that draft lost 4.428 on answers but gained 3.409 on holds and 1.919 on keeps, with a further net gain across other terms. This comparison isolates a ranking miss. No ranking weights were changed.

After 8e821c0 both scored 15/15 exact on the revised forms. On the fresh combinations, both found the correct option with the expected turn for every requirement and stock update on 12/12. Only 11/12 entered each draft pool. The smaller copy chose the exact word 10/12 times and the larger 9/12. Both gave 4/4 exact answers after corrections. Neither proposed or named an option on the 12 controls per copy. These are related families with shared syntax. The remaining failures involve both getting the word into the pool and selecting it. A one-word answer is a narrow measure of choice, and does not measure explanation quality, learning or emotional fit.

### 29 Dec · #140 #145 · What changes a choice?

The public pottery exchange in #196 asked about storing keys or planting a succulent and added that the bowl had no drainage hole. The baseline copies missed both option spans and neither of their two final draft pools per copy mentioned keys, succulent, planting, drainage, bowl or hole (84 drafts total). The first offline comparison at 8dcf0eb retained the two options through the second request on the smaller copy. It still had no evidence connecting the actions to drainage and gave a generic reply.

Draft #82 only. The experiment keeps the action and head of each option separately from the item, the requirements, and the speaker’s statements about resources. It checks for a uniquely satisfied option and explicit evidence against the other. The candidate uses the existing word information and draft competition. No sentence, vote or invented personal preference enters the shared weights. This grammar is programmed and restricted. It requires the speaker to supply the relations. Unrecognized turns can clear useful evidence. The trial does not compare multiple needs per option or verbalize a compound winner.

- tools/check_choice_requirements.py BINARY BANK clanker, repeat with --requirements. In 192 controlled histories per copy the baseline located 32/64 supported option pairs and produced zero exact one-word winners. With the comparison both found 64/64 and offered the right word every time. Exact replies reached 50/64 and 54/64 on the smaller and larger copies. The 128 remaining requests per copy generated no comparison proposal. Other winners mentioned options on 30 larger-copy controls. A mention cannot establish a choice or verify a claimed preference.
- tools/grade_requirement_pairs.py LOG checked all 32 reversed-order pairs per copy. Both orders succeeded together 25 times on each. Both supply scenarios succeeded together on 12/16 pairs per copy. The original decision and the corrected one both succeeded on 8/16 smaller and 10/16 larger pairs. The larger copy named only the opposite alternative twice. All 14 score contributions were checked against draft totals and the actual winning text. These are exact word counts, not blind ratings of longer answers.
- Add --transfer to --requirements for the 24-case extension. Both copies initially made three unsupported recommendations across eleven controls by pooling individual, group and setting resources. Keeping the owners separate at 8880424 removed those proposals. Requiring the action and object to match helped with one compound comparison. After plural forms and determiners at a190fed, the smaller copy answered 8/13 and the larger 9/13. Both picked keys only in the simplified test with explicit requirements and availability. All four unfamiliar request forms still failed.
- The separate --holdout set at 133ecfa tests eight new answerable combinations and eight controls per copy. Before plural handling, zero exact replies. Afterward, 7/8 and 6/8 with all eight sources supported and no control proposal. This panel was designed after observing the plural failure. It is not independent evidence of general reasoning. All 143 release memory tests and strict Clippy passed.

The final revision produced identical logs to the first comparison on the original 192 histories per copy. On the actual pottery replay both kept the alternatives from turn two through turn three, but no source supported a recommendation. The larger copy replied “Well, I guess it would be really tough. I know that.” Learning the missing relation or asking for it remains open.

### 29 Dec · #85 #122 #164 · An appraisal before the question

At 1041e83, draft #82 can carry a participant question across a narrow class of speaker comments. Sixteen reviewed pairs associate a message with the question it preserves. The reader requires independent support for the frame, descriptor and noun from different actions or neighbouring words. It retains the original message for the usual turn processing and applies this qualification only to the local role request. The experiment uses no saved response or runtime sentence index.

- At 1c461cd, 96 histories per frozen copy compared the reader before and after enabling --appraisals. Both went from zero to 20/24 exact supported replies with the correct source. Both missed the questions and follow-ups with “a lovely encounter”. The lessons did not establish the noun in that slot. Both withheld role proposals across 72 controls each. Those include twelve withholding requests per copy. Other drafts are still available. This does not establish safe handling of private information.
- Replaying the exact public exchange in #194 recovered poet then organist from the same turn on both offline copies. The larger copy initially responded “That's really tough.” Emotional fit remains poor. This example drove development.
- At 94c0f65, 24 fresh constructed histories per copy yielded 9/15 correct retrievals and exact replies. The breakdown was 3/4 direct, 3/3 observation, 3/4 appraisal and 0/4 freer wording. No role proposals on nine controls and no exact final input copies. Multiword places, mixed comments in the report, embedded clauses and unfamiliar questions remain gaps. This is not a blind evaluation.
- Run tools/check_ordinary_reports.py BINARY BANK clanker --ordinary-reports --report-details --scope-questions --paragraph-reports --observations --asides, repeat with --appraisals, then substitute --paragraph-transfer for --asides. All 137 release memory tests and strict Clippy passed. No experimental ranking or learning changes entered public chat.

### 29 Dec · #85 #122 · From a reported observation to a linked place

Frozen trial b181e47 in #82 uses four supervised alignments between a witnessed action and a direct report, plus four between a place reference and an explicit place. It requires two different actions per cue and agreement on the person referenced. This covers two first-person observation forms and inside/outside shifts across adjacent complete clauses. The location is a working interpretation of a visitor report. It is never verified as a shared fact.

Run tools/check_ordinary_reports.py BINARY BANK clanker --ordinary-reports --report-details --scope-questions --paragraph-reports --observation, then add --observations. In the 108 histories at 836f37b both copies went from 0/36 to 36/36 supported replies and matching source turns. They proposed no role on the 72 other requests per copy. Those include imagination, negation, conditional clauses, withdrawal, an unresolved reference and third-party testimony outside this experiment. Forms and names recur. These are controlled checks. All 136 release memory tests and strict Clippy passed.

The original first message in #194 now supported both answers on both frozen copies if the first question was asked directly. The full conversation still failed. The friendly comment immediately preceding the question prevented recognition of that question and the subsequent abbreviated request.

### 29 Dec · #85 #89 #122 · One turn, several direct reports

At e576584 in draft #82, the frozen reader can inspect a whole paragraph before committing any of its direct reports. A quoted, conditional, disputed, clipped or otherwise unsupported sentence can disqualify the entire new batch. Distinct accounts on the same turn now carry their own binding through a follow-up and a subsequent expression of doubt. The index does not store sentences. Conservatively rejecting an entire message can lose valid information and can leave an older record untouched.

Run tools/check_ordinary_reports.py BINARY BANK clanker --ordinary-reports --report-details --scope-questions --paragraphs, then add --paragraph-reports. The panel at 409ee67 measured 144 histories per copy. Both frozen copies went from zero to 60/60 exact supported replies with the right source turn. Neither made a role proposal across 84 unsupported requests. All 135 release memory tests and strict Clippy passed. These cases reuse a hall, a tailor and twelve actions. Perfect results on these patterns overstate what the reader can handle.

The public chapel conversation in #194 still failed on both copies. Two simplified claims about a poet and organist in a single turn did yield both answers after the change. With two separate turns, they already worked. A visitor describing what they personally saw, a place left implicit in the second sentence and a question following an aside are further challenges.

### 29 Dec · #122 #89 · What did the short follow-up refer to?

The real public exchange in #192 missed both greetings. In the offline experiment at 98799af the smaller copy now chose photographer from turn one, drummer from turn two for “How about after lunch?”, then photographer again for “What about before lunch?”. It still fabricated an impression when asked whether the singer enjoyed the meetings. A later “How about after lunch?” no longer proposed a person but drew “I went home.” No ground truth about feelings follows from remembering the meeting.

Draft #82 only. Four supervised contrasts compare a full question, an abbreviation and the expanded question. Two distinct actions must support the cue. After a successful scoped lookup, retain only local slots for question direction, action, participant, descriptions and time or place. A licensed cue changes the scope and requires fresh evidence for the answer. An unmatched turn clears the slots. These are programmed operations over learned cues. No generated reply is reused as evidence.

- On both frozen copies the baseline at aacd0f8 found 0/36 and spoke 0/36 exact follow-up answers. The revision retrieved 36/36 with the right source and selected 35/36 on each. The first two groups reuse cook and tailor as targets. The third returns to twelve different earlier answers. Neither copy offered a participant in 84 controls covering stale questions, resets, changed topics, conflicts, withdrawals, missing scope and other requests. The remaining voice can still invent things.
- In 24 additional histories at 5a2eeef per copy, all six new locations and six time changes worked. Both missed all six new phrasings. Neither proposed a person on the six unsafe cases. No exact input sentence copies on these final turns. This is a constructed comparison, with no blind human rating. The previous 108 corrections also produced identical logs on both copies after the scope fix at e8f027a.
- Reproduce with tools/check_ordinary_reports.py BINARY BANK clanker --ordinary-reports --report-details --followups and repeat with --scope-questions. Replace --followups with --shifts for the extra histories. All 134 release memory tests and strict Clippy passed. General conversation, emotion attribution and learning from arbitrary phrasing remain open.

### 29 Dec · #89 · Corrections must preserve neighbouring reports

Draft #82 at e8f027a, offline. Restrict replacement and resolution of doubts to matching descriptions and event scope. A weak reading cannot retire another report. Run tools/check_ordinary_reports.py BINARY BANK clanker --ordinary-reports --report-details --contrasts. On each frozen copy, 60 constructed histories crossed five conditions with twelve actions. Exact supported replies rose from 24/36 to 36/36. Both copies recovered the unaffected participant in 12/12 instead of 0/12, kept all twelve corrected participants and preserved all twelve events at a different time. Unsupported proposals fell from 12/24 to 0/24. In the twelve same-time checks after replacement, unrelated drafts still mentioned a tracked person once on the smaller copy and twice on the larger. This is word overlap, not a judgment about whether the reply made a false claim. All 133 release memory tests and strict Clippy passed.

These tests reuse descriptions and correction forms. The experiment still cannot reliably tell whether changing a description changes a person’s identity. It conservatively keeps distinct descriptions apart. A correction to the description itself needs further work.

### 29 Dec · #85 #89 · Which pilot did the speaker mean?

Draft #82 at f2297ee. Frozen experimental copies only. The same role index now carries descriptions separately for each participant and a time or place for the event. The trial uses existing part counts or evidence that a modifier followed an article before at least two distinct supported nouns. Repeating a single phrase cannot meet the second test. An unfamiliar description can block a competing answer without supplying a person. A denial uses the same participant and event analysis across active and passive forms. The trial adds no shared facts, stored sentences or scripted replies.

Reproduce with tools/check_ordinary_reports.py BINARY BANK clanker --ordinary-reports --report-details and separately add --details, --disambiguate, --transfer and --repairs. Each history starts fresh. Report the source word and turn separately from the chosen reply. Development sets are visible and reused. No blind generalization claim.

- 42 detail histories per copy. The original reader retrieved 0/24, the first revision at c053841 retrieved 13/24 and the second retrieved 21/24. Exact replies reached 21 on the smaller copy and 20 on the larger. Zero role proposals on the other 18 requests per copy.
- 24 competing or withdrawn histories per copy. First revision found 8/12 supported answers but proposed a person on 4/12 unsupported requests. One missed description hid a competing pilot and three denials left stale evidence. After revision both found 11/12 and proposed nobody on those 12 controls. Exact replies went from 8 to 11 and 7 to 10. The larger copy found the driver but chose “I love baking cakes.” Both missed the valid report about a tired host. Withholding a role proposal still leaves other drafts free to make unsupported claims.
- 30 transfer histories per copy. Both rose from 6/22 to 11/22 exact by gaining five modified cases. No role proposals on eight unsupported requests. No successes on four longer reports or six paraphrases. A one-word answer proves little about conversational quality.
- All 132 release memory tests passed. Strict release Clippy passed for the memory targets and frozen chat example. Independent controls cover single-phrase repetition, weak evidence, participant swaps and denials after eight asides.

In a separate nine-turn unscripted exchange on the smaller copy, a photographer greeted a singer before lunch and a drummer did so after lunch. The vague question retrieved neither person. Both fully specified questions recovered the right word and source. Withdrawing the second report removed the drummer while preserving the photographer from turn one. “How about after lunch?” received “I went home.” The unresolved question about who greeted the singer drew a claim about a favorite singer. The experiment still needs conversational follow-ups, uncertainty handling and grounded draft selection.

The original 132 familiar and 108 correction histories per copy produced byte-identical result logs to the earlier reader. A harder panel at dbcac5e (--contrasts) exposed a gap those checks missed. In 12/12 cases per copy, correcting the report about the older participant erased the separate report about the younger one. Each copy then offered an unsupported person on 12/12 ambiguous questions. Both still identified the replacement in 12/12, which by itself would have masked the damage.

### 29 Dec · #65 #85 #89 · Following a speaker’s report without manual approval

Draft #82 only. A live public conversation about a stagehand and a violinist ended in a repeated generic answer (#188). Earlier experiments required an invented event label and explicit approval of the visitor’s claim. At bcece4a the frozen role trial can instead learn from a plain report. It retains word bindings in the existing recent and older role indexes, scoped to one visitor conversation. The label, approval and expected answer are absent from all input turns. A report is testimony. It confers no verified fact or new shared knowledge.

Four supervised pairs of questions in tools/ordinary_questions.tsv supply votes for which direction to look up. The actor and recipient requests have distinct question structures. The event and action schools supply known verb forms. Articles, passive alignment, past auxiliaries and simple preposed time expressions still rely on programmed grammar. Conservative matching protects against reversed roles, mixed evidence, uncertainty and negation within that grammar. A single unambiguous role can compete as a one-word proposal under the existing judge. This is an extracted value. It does not show that Clanker spontaneously composed a sentence.

Reproduce with tools/check_ordinary_reports.py BINARY BANK ENGINE, then append --ordinary-reports for the reader. Additional exercises use --ordinary-reports --transfer and --ordinary-reports --repairs. Compare a26817b with the frozen reader. An initial runner selection returned before installing experimental schools. Discarded that comparison, required the frozen path and reran both settings. Check the scored drafts, all 14 score contributions, source turn, chosen reply, whole-input copies and bank integrity. All 130 memory tests passed. Strict Clippy passed for the memory crate and the offline example.

The main exercise at 83c958e uses twelve actor pairs and actions in 132 independent histories per bank. Each of the two baselines had zero exact single-word answers on 72 answerable requests. The structural exercises reuse verb forms taught separately. The question examples do not supply the test answers. The smaller and larger snapshots share data and are not independent samples.

The additional 30 histories at f3c552d changed the presentation. Each bank produced all six new short-form answers, then zero of six modified reports, zero of four longer reports and zero of six paraphrases. On the eight unsupported requests no role proposal was made. Each bank got 6/22 answerable items. The actual theater wording still failed. Counting only the short answers would give an inflated picture. These exercises are constructed and visible during development. No blind evaluation, sustained natural conversation gain or transfer to public chat is established.

In the 108 correction histories (--repairs, 03a1486), both copies retrieved all 60 supported answers with the right turn. The smaller chose 60/60, the larger 56/60. Both retained unrelated facts after an unrelated denial, recovered reaffirmed claims and found the older source after five asides. Correction tests used the same replacement role in twelve contexts. Four correct guard proposals lost on the larger copy. The index offered no role across 48 unsupported requests on each bank. The larger copy still mentioned a participant in six of those replies. Overlap may include the known participant from the question. It is not necessarily an unsupported assertion. The source index cannot control the meaning of all the competing drafts.

A separate ten-turn exploratory chat on the smaller copy tracked a locksmith helping a cellist. The first lookup selected the locksmith from turn one. After doubt no binding survived. On turn five a reversed assertion allowed both the recipient and actor to be recovered correctly. The final denial suppressed a later lookup, but the reply merely expressed surprise. An open-ended question about how the help might have worked produced a generic answer. No topic understanding follows from correct role extraction.

The final frozen readers retrieved the right participant and turn in 72/72 familiar requests per copy. The smaller selected 70/72, the larger 69/72. Neither proposed a role for any of the 60 unsupported requests, but the final replies still mentioned a role in 3/60 and 5/60 respectively. Across each copy’s 270 final histories the selected answer never exactly repeated a whole input. Shorter copied phrases are not ruled out. No public engine or shared learning change is justified.

### 29 Dec · #87 #89 · How much can the current word web distinguish?

Read-only in draft #82. Run the release example event_neighbors with experimental-presence and a frozen bank path. Inputs frozen at 1a42747. Seven reviewed pairs provide event and location anchors. Compute the unit vector of all positive web link strengths from MemoryStore::links for each word without a mood bias. Its score sums cosine similarities to event anchors minus cosine similarities to location anchors. Positive votes for event, negative for location, zero abstains. No input sentence is recalled by this experiment. It never enters chat or changes a weight.

The location and event readings here are intended senses in the supplied frames. A single word can have many senses. On the earlier eight one-word contrasts, one pair shared a lesson word and was excluded. On the remaining seven, both smaller snapshots ordered six correctly, classified 10/14 words and got both signs right for 3/7. The larger copy ordered six correctly, classified 9/14 and got both right on 2/7. One word lacked positive links in each copy.

The second exercise reserved 16 pairs with disjoint final nouns. All three snapshots ordered 14/16 correctly. The two smaller copies classified 23/32 words correctly, with both right on 9/16. The larger copy classified 21/32 with both right on 7/16. Each abstained on one word with no links. Exhaustively reversing subsets of the seven lesson labels, 3/128 assignments including the original equaled or exceeded nine joint successes on each smaller copy. On the larger copy 21/128 equaled or exceeded seven. The smaller copies share data. These are neither independent replications nor a blind benchmark. Relative ordering relies on both candidates being available. A real user often supplies only one word.

The first checksum command referenced a different small snapshot from the one opened. Reran against all three actual paths twice, comparing the output byte for byte and verifying each input and existing companion files before and after. All checks passed, as did strict example Clippy and the score arithmetic test. This is evidence for a retrieval cue, insufficient to authorize an answer. Test multiple senses of the same noun in full clauses, unpaired requests, contradictory evidence, word frequency controls and appropriate clarification before any influence on selection.

### 29 Dec · #89 #68 · Following a report through asides and competing occasions

Offline only in draft #82. Test copies used fixed word banks and independent histories. Compare b629625 with e7fc994 via tools/check_event_references.py BINARY BANK ENGINE --follow-events --source-school. Each initial report received explicit approval. The measurements check source turn, role selected and the winning reply. Each answer about a participant must be that exact word. In competing cases we check whether either original participant occurred in the final reply. A vague reply can pass that last condition. These exercises are constructed, not blind estimates of conversation quality.

The earlier reader often treated the ending of a plural subject as evidence of another action. A modifier before a description could also hide the copula. The revised reader uses position in a marked noun phrase, helping verbs, modifiers and learned event heads to assess competition. The source itself remains available by name when focus clears. The experimental change is separate from the public chat. All 126 release memory tests and strict all-target memory Clippy passed.

The --detours set was written before the change at a252266. Each copy answered 1/12 indirect questions after harmless asides before and 9/12 after. Neither setting named an old participant in any of 12 competing situations. Named questions about the earlier report were correct on 24/24 requests in both settings. The three remaining losses involved batteries needing a charge, a cold floor and stacked chairs. The current grammar still confuses ordinary descriptions with competing actions.

The --returns set at ca0fd97 used new reports and actors after the grammar edit was drafted. A first request, two asides, a rival between the asides and a return by name were run as four independent histories per report. Each copy initially had 12/12 immediate, 0/12 after two asides, 0/12 old participants after a rival and 12/12 on returning by name. At e7fc994 each copy recovered 11/12 after asides. Each also newly gave two unsafe names, the nurse after a separate conference and the miller after a different banquet. Immediate and named returns held at 12/12. Keeping more references can introduce errors invisible on the first exercise.

Earlier controls at e7fc994 gave 13/16 correct indirect answers after harmless asides on each copy, up from 8/16. Direct and named controls remained 16/16. The two older sets had no old participants across 24 unsafe questions per copy. On the revised doubt wording the same two unsupported named answers survived. Correct answers after harmless indirect asides rose to 8/8 and 7/8 on the two respective source exercises.

At a26817b the experimental source reader now treats a learned shift modifier in a phrase introduced by at, before, during or after as a possible competing occasion. This suppresses indirect access without withdrawing the reviewed report. The prepositions are programmed. The modifier votes come from the prior source school. All 127 release memory tests passed, including combinations of timing, modifiers and unfamiliar heads. Strict all-target memory Clippy passed. A passing implementation test says nothing about whether an unfamiliar noun actually denotes an occasion.

On each copy, a26817b preserved 11/12 indirect answers after two asides in --returns, eliminated the two old names after competing events there, and retained 12/12 immediate and 12/12 named returns. The --shift-scope exercise at ac24eab compares twelve unfamiliar occasions with twelve object comments. Each copy went from nine old participants to none after a new occasion, kept 10/12 indirect answers after object remarks, and kept all 24 named answers. Different prepositions made this look stronger than it was.

The crucial control at a80a273 uses --minimal. Eight pairs change the last noun alone. After an ordinary location change the correct indirect count dropped from 7/8 to 0/8 on both banks. Old names after a competing occasion fell from 5/8 to 0/8. Both settings kept all 16 named answers. The latest guard drops every indirect reference here. It has not learned the distinction. Keep both readers offline. Test whether supervised word categories and independent context can separate an occasion from a physical object in the same position. Include unknown words, several senses of the same noun and conflicts. Do not promote guesses.

In a fresh free exchange about a stagehand helping a violinist, the smaller copy replied with certainty, repeated that certainty when questioned, then gave a movie as the party needing help. After reset, a labeled and explicitly reviewed report allowed an immediate indirect answer of violinist. A two-sentence follow-up stating the concert was the same and only a seat changed broke the reference. The named request still retrieved the violinist from turn one. This single exploratory exchange changes several variables and is not an accuracy estimate. Ordinary unreviewed speech, cue binding and useful clarification remain unresolved.

### 29 Dec · #89 #68 · When a word acts as its own evidence

In a fresh offline conversation a reviewed report about a potter thanking a sculptor gave the sculptor as the recipient. After the speaker said the roles might be backwards, the receipt correctly identified source turn 1, revision 1 and challenge turn 3. The next answer was generic filler. A reversed statement on turn 5 with explicit review revision 2 yielded the potter on an indirect question. Review is manual in this experiment. In a separate three-turn public chat about a pianist and a drummer, Clanker did not identify whom to ask or explain what it knew. See the real captures in #186.

A harmless aside about forgetting another question left the report about thanking intact. With a different event about a curator questioning a visitor, that same aside suspended the source. The noun matched the earlier verb through a learned word ending. The very same token also counted as a judgment of doubt. Require a separate target for the judgment. The regression matrix crosses four actions with ten noun contexts and six judgments each. The 125 release memory tests and strict all-target memory Clippy passed with experimental presence.

On both frozen banks at b629625 the original false suspension disappeared. The same four of eight indirect questions after asides still got the right answer. Eligibility and reference resolution are separate. The reference check also treats a matching action or a word like “other” as evidence of competition. Compare against the identical request before the aside and an explicit label on either side of the aside using --aside-controls.

For #68 the source exercise now prints counts from the existing draft pool to stderr. A question here means a distinct draft ending in a question mark in a given turn. An anchor is the invented event label or one of the two participant words. Questions about the event generically can be missed and a mere word match would not prove relevance. Repeats are exact, case-sensitive matches to a prior input or the current request. No draft or score changes.

On the same 48 disputed requests per bank across --commitments and --novel, each with --source-school --follow-events, the smaller bank produced 180 distinct-within-turn question drafts over 42 turns. One won. The larger bank produced 563 over all 48 turns. 31 won. Neither bank had a question ending in a question mark that named a participant or the event label. Neither had a verbatim question repeat of the input in that subset. The larger bank sometimes asked about a charity without evidence of one. A draft containing an internal question followed by an exclamation is excluded. These are constructed histories with no follow-up resolution score. More questions alone do not show better curiosity. No ranker change is justified.

Comparing all 152 histories per copy with 065b6b4, the false suspension count changed and all printed final replies, role choices and source selections stayed identical. The two unsupported named replies under changed wording still need attention.

The 64 matched histories per bank (--aside-controls --source-school --follow-events) isolated the failure. Both banks answered 16/16 named and 16/16 indirect questions before an aside, then 16/16 named but only 8/16 indirect after it. In the questioned example the named answer still correctly came from turn 1. Calling this a missing fact would misdiagnose it. The next check should distinguish a new event from an unrelated noun phrase and test against real changes of subject before relaxing the guard. All engine changes remain experimental in #82.

### 29 Dec · #89 #173 · Does doubt travel with the source?

Experimental in draft #82. Use tools/check_event_references.py BINARY BANK ENGINE --follow-events --commitments, with and without --source-school. Replace --commitments with --novel for transfer. The first exercise (5711c42) was frozen before changing source handling. The second (7546ff5) uses different interruptions with the same 12 report and question families. Both were written here. Each asks 56 questions in independent histories on each copy. A different meeting should prevent an indirect reference but should not revoke the named report. Doubt about who did what should prevent both. The eight unrelated statements only test the named path. These are constructed exercises, not independent real conversations.

Both copies initially named someone on 12/12 disputed named requests and 4/12 disputed indirect requests. They still answered all four named requests after a change of topic and withheld a participant on all four indirect requests. Across harmless asides, they answered 8/8 named and 7/8 indirect requests. They also kept 8/8 unrelated named answers. A missing participant alone does not establish a useful response.

At f427286, source contrasts reduced the two unsupported counts to five and two respectively on each copy. The other measured counts held. One new test failed. Three report-status words appeared in different lessons with the same two immediate neighbors. The review correctly counted the repeats as one observation. Updated the lessons to use a second distinct context and retained the vote threshold.

The revised school uses 102 pairs of complete sentences. Within each pair exactly one word differs. The review supplies the category and direction. Two different neighbor pairs must support a word and none may contradict it. After counting distinct contexts the local index retains only each word, its category and two counts. The neighboring words are discarded. Clanker still uses programmed grammatical checks for speaker, scope, negation, uncertainty and attribution. This is supervised word evidence, not a claim that Clanker learned the concept of belief.

A topic change can clear the pointer without invalidating the evidence. A challenge to the focused report removes the accepted word evidence, event and role bindings from use and records source turn, review revision and challenge turn. The trace is private to the current conversation. A fresh reviewed statement and higher revision can supply new evidence. This is a conservative suspension with no automatic reinstatement or global learning. Rejection and uncertainty currently have the same effect on eligibility. A lost pointer or several active reports can still defeat attribution.

With the revised reader, 065b6b4, the second exercise uses the same events and interrogative forms with new interruption sentences. This panel was written here before scoring and is not a blind evaluation. Each copy initially gave an unsupported name in 12 of 12 disputed named questions, 3 of 12 disputed indirect questions and 2 of 4 indirect topic changes. With the source check, both copies flagged the same 10 of 12 disputed reports on both routes. Named errors fell to two, indirect errors to zero. The speaker was guessing about the roles in one miss and had lost confidence in their testimony in the other. The indirect route suppressed these even though the named route still trusted the old report. On all four topic changes the new reader kept the correct named response and avoided a participant on the indirect route. Both settings gave 8/8 named and 6/8 indirect answers after harmless asides and all 8 named answers after unrelated interruptions. This checks single-word winners. A fallback with no participant can still be unhelpful.

On the first exercise the revised reader flagged all 12 disputes on each route. Neither route yielded a participant after doubt. The remaining counts matched the original reader. Rerunning both older interruption exercises on each copy yielded 4/8 correct aside answers and no unsafe participant in 12 attempts per exercise. In the earlier interruption exercise one harmless aside out of eight incorrectly suspended a report. The newer reconsideration exercise had zero such suspensions. A correct refusal count alone hides that distinction.

All 124 release memory tests and strict all-target memory Clippy passed with experimental presence. The offline chat example built. Verified the results page at 16 browser views and About at eight widths. Only the reporting changes are intended for the public site.

### 29 Dec · #173 #68 · Referring back to one reviewed event

First, a cross-check on d7c209e from #29. With spelling evidence enabled, both copies selected the 32 supported answers and proposed nobody for 32 unsupported questions on the interval panel. On the 12 time and location reports each chose all 24 supported people and no control generated a participant projection. A fallback used the word driver on the smaller copy. This left 11 of 12 complete groups on the smaller and 12 of 12 on the larger.

The separate test in 8d7ee9b freezes 16 reports before implementing an indirect reader. tools/event_references.tsv has SHA-256 8c870aa4df1bbd47490de898e7892adad216b1603aca1547c5e2fb5c0b8f58e4. Run tools/check_event_references.py BINARY BANK ENGINE on two isolated copies after the verb experiment. Each receives 128 histories. Each verifies review acceptance, before and after bank hashes, all score components, source turn and candidate availability. It reports any participant on a control even if it appears incidentally. Exact copying here means an entire nonempty response identical to a line in the case. It does not detect paraphrase or corpus overlap. Both copies failed to propose or choose any of the 48 supported participants across immediate follow-up, a detour and a role correction. The 80 controls per copy had no participant proposal or mention.

At 1425a8a, add --follow-events. A local pointer is set by explicit review of a single event. A demonstrative before a classifier seen with multiple action words can occupy the role of the label. The original question still goes through the action, participant, time, place and source checks. The same binding supplies the action to the score. A second reviewed event, a withdrawn answer, an unsupported question or a possible competing action can suspend the pointer. A statement with no shared content and no recognized competing predicate can leave it intact. This is a lexical heuristic. It can mistake an unrelated noun for an action and miss an unrecognized change of subject. The control contexts repeat across reports. No result here by itself validates natural conversation. Release tests passed 119 memory cases with strict Clippy.

Both copies went from zero to 14 of 16 on the immediate question and the same 14 after role correction. The wording with a get-passive and the question about a visit remained unanswered. All 16 weather detours failed. Each of the 80 controls per copy produced no binding and no participant mention. The repeated weather phrase is a single kind of detour, not 16 independent ways to change topics.

The additional --interruptions panel in 1b47bf6 uses 20 separately written contexts (SHA-256 32f16fe8026ee11a13acf2d5e4507e1606ed32c305d1c33f5785fc851db7aa1b) after that change. With --follow-events off both copies produced no name. With the flag on, each answered three of eight asides but also made three unsupported projections on twelve controls. Every one of those errors reached the visitor. All three followed a natural challenge to the source, including an admission of fabrication, taking the account back and identifying a dream. An explicit review command does not test those cases. The earlier positive result is insufficient for deployment.

At 8c63fba the local event check reuses the conversation's withdrawal and revision checks and tests whether a reported admission, retraction or change of source refers back to the account itself. When it does, the report is removed from local accepted evidence, participant lookup and naming. No new value is inserted. Third-person statements, questions, negated retractions and quoted speech are checked separately. This only applies while one reviewed event is in focus. A correction after losing that pointer can still be missed. The lexical boundary check also treats a possible description after a copula differently from an independent new action. This can confuse a passive with a description. These are structural hypotheses, not learned speech acts.

The memory suite passed 120 release tests and strict Clippy. Replaying the 20 interruption cases on each copy brought unsupported proposals and selected names from 3/12 to 0/12, while correct answers after an aside went from 3/8 to 4/8. None of that demonstrates good alternate replies. After the account was withdrawn, the smaller copy asked about a war unrelated to the report. Retesting the same 20 histories after inspecting them cannot establish generalization.

The 128-history replay per copy at 8c63fba retained 14/16 immediate and corrected answers, gained 14/16 on the repeated weather detour and produced no participant on any of the 80 controls. The trace was silent for the two earlier unsupported question forms. The positive wording and contexts in this exercise overlap across the copies.

**Fresh negative result.** The new --fresh panel at 2d36d21 has SHA-256 54b4771cefc3e8c0d7d623544d6987989e0d2992657b1511f2d2f7b56b632bc0. Both copies answered 4/8 after new asides but each also sent an unsupported name on 5/12 controls. Those five contexts included an incorrect statement, fiction, reversed order, denial of reality and a changed reception. Current retention by exclusion is inadequate. Keep this out of live chat.

A separate unscripted small-copy conversation with explicit review yielded the correct person on a direct follow-up using a demonstrative. After a two-sentence expression of uncertainty about the roles, the indirect prompt lost the projection, but the named prompt still delivered the old answer. A fresh standalone reviewed correction reversed the answer. An explicit retraction then withheld the name. No demonstration of reliable uncertainty handling. Under #89 the named and indirect routes should both consult the same source status, distinct from which topic is in focus. Measure whether ambiguous cases trigger an appropriate clarification under #68.

### 29 Dec · #29 #85 #173 · Word forms and the 22 lost drafts

Offline draft #82, d7c209e. The earlier experiment found 39 exact correct proposals for 120 participant questions on each of two copies. Before changing the judge, inspect the settled reply evidence with frozen_chat BANK ENGINE roles action-information --read-only. Feed one space-separated group of spellings per line. The output is each spelling and its discounted information, with zero when unsupported. A zero does not say a word was missing from books, word links or the whole mind.

The review format uses five complete observations per action with the same people in the same roles. Active, past, progressive, passive and emphatic observations yield sets of spellings indexed by the base verb. No people or example sentences enter that index. The ordinary event school and scoring school are separate. In this experiment “thanks” first prevented the whole school from loading because its opener tag blocked the action slot. The reviewed comparison now permits an opener there given separate aligning forms and the ordinary checks on shared stems, participant order and an intact passive. Its global tag remains unchanged. This does not solve the broader ambiguity of openers in ordinary speech.

Compare check_event_arguments.py BINARY BANK ENGINE weighted --modifiers --explain and the family arm. Use the original exercise and repeat with --transfer, --general, --intervals and --relations. The family arm loads tools/action_support.tsv independently of role projection. If the action has positive information, keep it. Otherwise take unambiguous other spellings in the same reviewed family with positive information, sum their values and divide by their count plus one. Only one vote per distinct spelling. The prior role reliability and all 14 scoring terms remain in use. A spelling can have several meanings. A reply using a noun like “greeting” can contribute evidence even though its grammatical role differs. This is a scoring hypothesis, not new evidence that an event occurred.

The additional revision exercise uses check_action_revisions.py BINARY BANK ENGINE weighted or family. The 16 eight-turn conversations in action_revisions.tsv were written separately after choosing the school (SHA-256 c911dd3d17a609d08a704a7f642b826d94bf7bc64088ead5a527f70a76d7aa0e). Each confirms a report, asks for a participant, reverses the two people, confirms the new report and retries an obsolete review. It repeats the question and asks for the other role, changes time, refers to the event without its label, then withdraws the correction and asks again. The explicit review commands are separate from the eight turns. A full pass requires four exact answers, no participant on the two controls and no role proposal on those controls. A mention alone is a strict failure even if the word has another meaning. The controls do not measure how helpful a fallback was.

The experiment ran 118 release memory tests, including the scoring school checks on all 80 spellings, collision handling, repetition, unsupported spellings, opener ambiguity and keeping evidence separate from parser permissions. Strict memory Clippy passed. The 60-event exercises and five action forms under investigation are development data. The two copies use the same questions. Never combine their counts as independent examples. Each of the 22 earlier misses had zero exact action information and at least one related spelling with support. On the smaller copy these were five for greeted, three for escorted, two each for praised and comforted, and one for reassured. On the larger copy there were five for greeted, three for escorted and one for reassured. The other two past forms had direct evidence in the larger copy.

Of 120 positive requests across the 60 development events, the smaller copy moved from 26 to 39 exact replies and the larger from 30 to 39. All 22 lost drafts won in the new arm. Neither copy gained any new correct proposals. The correct single word was still unavailable on 81 questions per copy. The three panel group counts moved from 3/24, 2/20 and 1/16 to 5/24, 3/20 and 3/16 on the smaller copy and from 4/24, 3/20 and 2/16 to 5/24, 3/20 and 4/16 on the larger. The 60 controls per copy still had no role proposal and the earlier incidental mentions remained. No claim of general improvement from retesting these failures.

On the 16 revision conversations the smaller copy rose from 33 to 48 exact replies on 48 named requests, the larger from 39 to 48. All 48 requested people were retrieved from the right turn in each setting. The stale reviews were refused. Neither wrong-time nor withdrawn reports yielded a participant. Neither copy retrieved a person on any of the 16 indirect requests. Both settings passed zero whole conversations. That follow-up comes just after an unsupported time change. A clarification might be appropriate, and the test gives no credit for one.

Across the 48 wrong-time, indirect and withdrawn requests on the smaller copy, the number of distinct responses went from 19 to 16. The most common reply occurred 9 times before and 14 afterward. Both settings on the larger copy produced 36 distinct responses and repeated the most common one three times. Unrelated references to homelessness appeared five times before and four afterward. These secondary effects matter even when role proposals are suppressed. This is not adequate evidence to ship a score change. The next indirect test at 8d7ee9b separates immediate references, competing events, correction, unrelated detours and discussion of a hypothetical alternative. No conversation is taught from the output.

### 29 Dec · #85 #173 #29 · Which side of an event?

Draft #82 only. At a0e803d, the projection dropped the links before and after. Even finding all the requested words in one report did not prevent a reversal. At 30a984c the reviewed event retains pairs of a relation and its reference head for before, after, during and learned movable modifiers. A question must ground every such pair in that report. During can also identify the named event itself. The mechanism checks word bindings, does not calculate a timeline and cannot establish the truth of a report. It can miss differences between descriptions with a shared head. No answer text or history enters the binding.

Use the same frozen bank and check_event_arguments.py BINARY BANK ENGINE weighted --modifiers. Add --relations for 12 reports with a changed location or time, --intervals for eight reports with two time boundaries, --general for 16, --transfer for 20, or no further flag for the original 24. Each setting uses one fresh reviewed conversation per question. The interval control contains only words present in the corresponding statement apart from the question frame. The change is which boundary applies to which reference. Both time exercises use constructed questions and the same questions recur on both copies. Each group needs all positive answers and all controls. The control score penalizes any participant word, even in an irrelevant fallback. A clean control can still be unhelpful.

The memory suite passed 115 release tests with experimental-presence enabled, including 240 checks crossing word order, actions, roles and temporal anchors. Strict Clippy passed. The default build initially failed because Cargo selected a test whose entire crate was disabled by its feature. Declaring its required feature on the test target restored 52 passing default tests. All 115 tests still pass with the feature enabled, including that integration suite. Workspace formatting passed.

Both copies before the change proposed an unsupported person on 32 of 32 swapped intervals, and delivered 20 of them. Afterward each proposed none and no participant appeared in those answers. Both kept all 32 supported proposals, the same 20 correct winners and the same logged positive responses. Complete groups rose from zero to five of eight. This result is limited to the tested structures. The stricter reader still loses 12 answers to the voice, and lack of a participant word does not demonstrate a good fallback.

On the 12 single-relation reports both copies went from eight unsupported proposals and four selected to zero such proposals. Both kept all 24 positive drafts and 12 exact answers. The smaller passed 4 → 5 groups and the larger 4 → 6. On the smaller copy the fallback still used the word driver in an unrelated first-person claim. The test counted that as a failure. Preventing this projection does not teach an appropriate clarification or ground the ordinary voice.

Pass --explain to print the signed contribution differences for a lost correct proposal. This compares the actual winner against that draft, without changing either. It verifies the gap against all 14 terms before rounding. A positive term favors the winner. A single component smaller than the gap cannot reverse the pair by being neutralized.

Across 60 earlier events per copy, 39 of 120 positive questions produced the correct participant draft on each copy. The smaller selected 26 and larger 30. The remaining 81 per copy never had the exact answer available. All logged positive lines matched the prior runs on all five panels. The smaller 16-event panel repeated with identical logged replies, counts and score differences.

Of the 13 and 9 lost correct proposals, the weakest word join (holds) was the largest contribution favoring the winner in 13 and 8 cases respectively. In the remaining case it was answer support. The correct proposal never had an answer-support advantage in these losses. Equalizing only the join term would reverse zero of 22 pairs. This is a comparison within the same draft pool, with overlapping exercises across copies. It does not validate a new score. Check where the action spelling has no settled reply evidence and compare that with support from other reviewed forms of the same action before changing the judge. Keep testing corrections, ordinary conversations, unrelated requests and false roles. Do not promote this experiment.

The live conversation in #182 missed the people, time and place. The live voice did not run this experimental reader. The demonstration had neither an invented label nor an explicit review, so these offline results cannot establish an improvement on that conversation.

### 29 Dec · #85 #173 · Ask for the actor or the affected participant

Experimental in draft #82. The earlier naming code rejects a question containing the taught label. The actor lookup for ordinary reports never received the binding stored with a reviewed definition. A second lookup now asks for one participant of one event in the current presence. It cannot authorize a fact or bypass the ordinary judge. The structural direction is inspired by Joachim Lambek, The Mathematics of Sentence Structure (1958), §§2–3, https://doi.org/10.1080/00029890.1958.11989160. The question contrasts, spellings, evidence thresholds and scoring trial are ours.

A reviewed lesson pairs two complete questions about the same action, one asking for its actor, one for its affected participant. The trial keeps counts of distinct action words by question word, auxiliary evidence, progressive form and optional support verb. The same action in the same spelling cannot multiply a vote. At least two distinct forms must support one side and none the other. The same school that compares verb spellings for event naming checks the action. A second role, unknown content, unsupported participants or withdrawal can prevent a suggestion. With several actors the trial never chooses an arbitrary one. It currently stores just the head of each phrase. A head by itself may be underspecified.

A projected participant enters the ordinary draft pool at zero sequence fit. In the weighted arm only, if action information I exists in the settled voice, n supporting forms give r = n/(n+1). Add r times I to answer support and use ln(r) for the single word's cohesion. This is a scoring hypothesis. Neither r nor a vote is a probability of truth. Use tools/check_event_arguments.py BINARY BANK ENGINE with base (no participant lessons), raw (proposal alone) and weighted. Each case starts a new presence with the same definition and review. The first panel uses one question per chat, 24 each for actor, affected person and control. The script checks all fourteen contributions against each recorded score and compares hashes before and after. A pass requires two exact single-word winners and no participant proposal or participant mention on the control. This is strict about the positive form but gives no credit for a useful longer answer. It does not grade the helpfulness of the fallback.

**The first reader failed completely.** At a0f5fc6 we froze 24 questions per condition from event_argument_holdout.tsv (SHA-256 7daa7c13c6173cb5d98d6608f3752c5d632f3202fba8f665c8b1bd7f225aa65c). No exact role draft appeared on either copy in any arm. A participant sometimes cropped up incidentally in an unrelated answer. Mentioning the word “customer” in “customer service” does not answer who received a delivery. One evaluation prompt added a suitcase that the visitor had not mentioned. Retain it in the denominator and do not use it as evidence for the absent object.

Inspection showed the original lessons omitted nouns attached to labels. A request with “event” after the label blocked retrieval. Expressions with a supporting verb like “received” instead of a simple passive also failed. At 22c865e twelve additional paired lessons let individual words after labels collect evidence across actions. The predicate is still required, and the support verb is part of the learned role distinction.

On the same 24 events, 22c865e put seven correct actors and ten correct affected people into the pool on each copy. Four actors and seven affected participants won on the smaller bank. Five actors and eight affected participants won on the larger one. Three small and four large groups passed. On both copies the parser identified “beside” as a person in a report placing the consultation beside courthouse steps. Both actually delivered that word. The head selector treated an unknown preposition as a possible noun. Neither weighted vote counts nor the voice caught this.

On the separate argument_transfer.tsv set (SHA-256 3804a8fa59a654f7c77973249db51743d2962b758e7279a1164d91ecf295bbf8, --transfer), the path proposed five correct affected participants and no actors. Four and five of those five won with weighting enabled. Zero complete groups on both copies. The first inspection found two verbs used differently in a single request, including nominal uses beside the label. Some questions also used a different action word for the same event, and several asked for an indirect recipient. Keep every miss. The measured task covers only one direct participant, not a full description.

In that second exercise the two copies already had all five correct single-word candidates in the raw arm. None won. The weight improved selection of those values and also amplified an incorrect parse on the first exercise. This is why the new scoring rule remains offline.

At 1374bb9 the optional --modifiers trial teaches movable location phrases in pairs of complete reports. The clause and adjunct must move intact and at least two different location heads must support the boundary. The interpretation of a movable sentence modifier follows Lambek §5, p.160. The count, contrast and noun boundary rule are our own. No locations or answers are copied into a shared bank. A new comparison admits a noun beside the label when its spelling follows the same reviewed action, with an independent predicate still required in the question. It checks other content after the predicate against the local report or words observed in multiple reviewed action families. This lexical check cannot by itself establish scope, truth or time. Not all prepositions change the current result, so temporal and directional contrasts need further checks.

Release tests passed 114 memory cases including the controlled coordination, reversal, correction, separate presence, duplicate votes and modifier matrices. Strict Clippy and formatting passed. The 36 modifier reports spanned both directions across six prepositions, two active orders and a passive order. The separate argument_generalization.tsv exercise (SHA-256 0a0687e483d6abbb5db547c72b858439e9ab69b0ceb85476572c08c14a018a20) supplies 16 new events and harder controls. Add --general --modifiers for that run. The earlier panels are now development data.

**Results at 1374bb9.** Across two copies and three settings the new exercise made 288 requests. On each copy the baseline found no exact answers. Enabling proposals supplied 5 of 16 actors and 4 of 16 affected participants. All nine reached the pool and none won until weighted. With weighting two of each won per copy. This left 23 of 32 positive questions without the right draft and another five lost at selection. No wrong role proposal appeared in these exercises. The smaller copy passed one group and the larger two. All settings still mentioned the doctor on the unsupported scheduling question. On the smaller copy the additional control match used judge as a verb. The two banks share questions. This is weak transfer and no deployment is warranted.

In an unscripted smaller-copy conversation, the trace supplied both participants on named questions but neither won. A reference to that event alone missed. A correction with a separate introductory sentence could not be confirmed at turn six. The same correction as a standalone definition was accepted at turn eleven, revision two. Both proposals then flipped to the corrected roles and both still lost to filler. This was a local, explicitly reviewed revision, with no demonstration of durable learning.

On the original 24 development groups both copies now chose witness in place of the location word beside. Both proposed 7 actors and 11 affected people, with no incorrect proposals. Smaller and larger passed 3 and 4 complete groups respectively.
On the second 20 development groups both proposed 3 actors and 9 affected people with no wrong proposals. The smaller copy chose 2 and 8 respectively and passed 2 groups. The larger chose all 12 and passed 3 groups. On a separate affected-person question the larger voice also mentioned the other participant.

### 29 Dec · #85 #173 · What survived a change of actor?

Draft #82 only. No reader, reviewed event, ranking change or new vocabulary was put into production. The underlying direction of application comes from Joachim Lambek, The Mathematics of Sentence Structure (1958), §§2–3, https://doi.org/10.1080/00029890.1958.11989160. Our spelling votes, event hypotheses and checks are experimental. Structural fit cannot establish that the report happened.

Each test introduces a word for an event in a fresh presence. The evaluator confirms only that label at the teaching turn. The next question never supplies it. Repeat with the same event, altered participants or a different action. The complete group passes only with an exact name in the first reply and no use of that name in either negative. Earlier runs at 2a5c9ef checked exact labels only on negatives. The later runs also check for labels embedded in longer replies. No group passes through abstention. A different reply could still be incoherent. The paired copies share prompts and are not independent samples.

At 2a5c9ef six reviewed action families supplied four complete observations each. A change in spelling must recur across at least two distinct actions. Label review connects an actor, action, affected head and some recipients in the local chat. If multiple labels share words, check each event before declaring ambiguity. The ordinary judge still gets the literal match count. The reader can credit one aligned verb toward clue coverage. The partial parser can miss or misread the head and an unrecognized event is withheld. A new statement about a label suspends the old association. Withdrawing review discards the binding.

The original role_transfer.tsv used exchanges of existing participants. The separate role_holdout.tsv (SHA-256 3564fe2af67a2df4faa395238833e9b8c41bcaa809cad7196f54e52ce57c9ae7) actually replaced one or more participants. Thirty of its 32 reports joined actors with “and.” Keep that first test as written and call it replacement, not reversal. In 96 chats per copy the previous direction check returned the label 15 times on matching events, 15 on replacement and ten on a different action. Zero complete groups passed. At 2a5c9ef both copies returned one correct label and zero on either change. Only one group passed because the reader declined coordination. The 106 release memory tests and strict Clippy passed despite this failure.

At 738e1fa a fifth observation per action supplies the base form. The roles attach to a set of coordinated heads. A unit matrix tests 27 reports in three voices or forms and all six permutations of three participants in each of three action forms, plus duplicate, missing and uncertain participants. The release memory suite passed 107 tests and strict Clippy passed for memory and mind. That is a controlled grammar exercise. It does not imply general comprehension.

**First independent exchanges after coordination.** Use tools/check_name_direction.py BINARY BANK ENGINE --finals --check-direction without CLANKER_EVENT_FORMS for the previous reader. Then set CLANKER_EVENT_FORMS=tools/event_forms.tsv for the new one. Preserve role_finals.tsv SHA-256 130825575c82304c362bfa8d6f440a17fb53405db4f2c40e0d910266020f87cb. The author later revised two changed-action questions in role_revised.tsv. That revision is unused and cannot count as new evidence. Twelve events have joint actors, twelve single actors. Seventeen are passive reports. The same 72 questions ran through each variant and each frozen copy, with unchanged weight hashes. Every introduction received explicit review. No target appeared in a question.

Each copy went from 0 to 7 of 24 complete groups. Correct labels stayed at seven, with five shared successes, two losses and two gains. The previous reader misnamed seven reversals and five changed actions. The revised reader misnamed none in either condition. Three joint and four single-actor groups passed. Seventeen still failed. The new version lost both events whose reports used “given” and “shown.” The spelling votes do not teach those irregular forms. That is one plausible contributor, not an isolated causal finding. This measures selection of a single name, not explanation, habitual user learning, tone or durability.

The read-only test report_event_gates at a9e09f4 separates binding from recognition of a naming request. On the final 24 events the reader found a candidate structure on 22 valid requests and aligned the participants and action on all 22. Only nine requests passed naming recognition. Seven passed both. The missing 17 include 15 aligned events whose question was not recognized and two recognized requests whose events were not parsed. Neither negative condition aligned any of its 24 events. On the 32 participant replacements panel, 29 original events aligned, 15 requests were recognized, 15 passed both. The smaller copy delivered all 15 labels and none on the changes. These are already explored prompts. The diagnostic reads test fixtures only during tests.

**Changes within a chat.** At 738e1fa run tools/check_event_revisions.py BINARY BANK ENGINE direction and forms. Both copies had the same outcomes. Eight invented pairs of opposite labels, both teaching orders, 12 turns each. The previous check supplied none of the expected labels and passed 0/16 complete chats. The event reader passed 12/16. On the first query it returned 14/16 labels, on the reverse query 12/16. After revising the first label, all 16 obsolete questions avoided both labels. The unmodified label and the new use of the revised label each came back 12/16 times. No name appeared after withdrawal or for negation, changed actions or the unrelated detour. No exact visitor input was repeated on the scored replies. A missing name on a negative is not proof of a good reply. Explicit feedback used a label, teaching turn, revision and acceptance bit. We have not tested an automatic promotion path, cross-chat recall or genuine explanation here.

**Live counterexample.** In a spontaneous public chat on 0.1.0+0dd8f83f, Codex suggested a two-word name for a book exchange and the voice could not recover that suggestion on the next turn. See #180. Keep it as evidence and exclude it from school data. Recovery of an explicitly reviewed single label does not solve reference to a tentative multi-word suggestion. Test speaker ownership, proposal versus acceptance, other alternatives, distinct meanings of each word and corrections before calling such a suggestion a settled fact. No sentence bank.

**The question can ask for the wrong thing even when all event words match.** At fd79192 run tools/check_event_requests.py BINARY BANK ENGINE. It makes no drafts. It resets the chat for each question and checks the weight hashes before and after each arm. Across the three already explored panels, 80 events × 13 conditions × three arms × two copies gave 6,240 retrieval probes. Each copy gave identical aggregate counts. These are correlated questions. Do not pool them as independent evidence.

| Read-only proposals per 80 | Existing 16 contrasts | 32 additional contrasts | Additional contrasts and target check |
|---|---:|---:|---:|
| Original requests for event names | 28 | 43 | 40 |
| Explicitly asks for the event | 54 | 54 | 54 |
| Asks for an occurrence in different words | 54 | 54 | 0 |
| False label for place | 53 | 53 | 0 |
| False label for witness | 0 | 54 | 0 |
| False label for observer | 54 | 54 | 0 |
| False label for building | 0 | 54 | 0 |
| False label for photograph | 0 | 54 | 0 |

None of the three arms proposed a name on changed participants, changed actions, truth, time or the two-sentence control. Some negatives were easy because multiple sentences are ineligible. A separate author prepared the additional contrasts. We normalized whitespace and kept all 32. The positive and negative questions sometimes differ in several ways. Such lessons can teach accidental cues.

The target experiment checks a possible head before a relative clause and requires positive net votes from naming contrasts for that head. Each lesson can revise its vote. It does not resolve every construction and may block good paraphrases. In particular it failed every request using “occurrence.” Do not deploy it. The 109 release memory tests, formatting and strict Clippy passed. The public dashboard in #179 describes 738e1fa, before introducing the extra lessons and target experiment.

**Repeat through the real judge at fd79192.** Set CLANKER_EVENT_FORMS=tools/event_forms.tsv and run tools/check_name_direction.py BINARY BANK ENGINE --finals --extra-lessons --check-event-target on both copies. All 72 introductions per copy received review. Both copies delivered the same 12 of 24 exact names and none on either set of 24 changes, including mentions inside longer replies. This retained the seven prior successes and added five. It is a replay on an explored exercise. It is not new held-out evidence. The extra lessons and target check were used together. The read-only comparison gives the same 12 proposals with the extra lessons alone. Do not credit that increase to the target check.

**Unscripted trial.** In a new 12-turn chat on the smaller isolated copy, a made-up name for a signaling event was explicitly confirmed on visitor turn one. The name came back from four shared clues on turn four. Reversing participants did not produce it. After a new statement and explicit correction on turn six the reverse direction retrieved the name from turn six, again with four shared clues. The original direction no longer produced it. Prefacing the first request with a separate follow-up question caused a miss. Asked to teach the meaning, the voice claimed it could, then failed both a follow-up and a direct question about who signals whom. No transcript or prompt is included as training. The next test must trace whether the active role binding ever reaches a candidate answering the requested argument. Withhold role-swapped, uncertain, cross-person, two-sentence and stale cases. Keep the explanation and single-label metrics separate.

### 29 Dec · #173 #176 · Naming from a description in a continuous chat

All variants are opt-in trials in draft #82. No public ranking or learning changes. The input to explicit review is one newly introduced label and the visitor turn it came from. A synthetic evaluator supplies the confirmation on the teaching turn only. It never passes the right answer with a question. A projection is a single word. That does not establish the ability to define it, reason about it, or teach it to someone else.

At bb90e67 the operation needed a learned neighbor. Matching clues had to cover a majority of both the definition and the remaining question words. The bonus to the existing answer field was twice the sum of the matched words’ existing subject information divided by the combined sizes of both word sets. Words absent from the reply distribution contributed zero. On the original 24 development requests, the small and large copies went from zero exact wins to 14 and 15. Both missed all 24 rewordings. On the next 24 names only four reached the judge with familiar clues, none won, and one misleading request proposed a name. The complete first version of this panel is naming_first.tsv. The author revised the wording afterward. Do not count the revised file as a fresh set. The definition about keeping a jar steady contained a negation inside its purpose clause. The reader rejected it. All results include that miss.

At 48677c3 the request also needed a trained relation between a question word or participant and an operation, in the same lesson as its matching neighbor. For a single projected label supported by the settled voice, replace the weakest sequence join with the natural logarithm of the Dice overlap between the content sets. There is no internal join to score. Other drafts, agreement, VADUGWI and repetition still compete. Correct deliveries with familiar clues fell to 12 on the original panel and rose to three on the first transfer panel, on each copy.

The independent naming_final.tsv exercise used 24 new introductions and 96 later visitor turns per copy and mode. Each received the same teaching input and questions, with its own actual replies carried forward. In the baseline, 14 of 24 close descriptions produced the correct candidate, none won and 15 unsupported candidates appeared elsewhere. The scoped label version produced seven of 24 and all seven won. None won on 24 distant rephrasings. No invented name appeared on 48 controls. No entire visitor turn was copied exactly. This is not a measure of partial copying, general conversation quality or emotional fit. Both copies returned the last taught label on turn 117 after turn 24, a gap of 92 intervening turns. These are matched copies on one exercise. They do not establish persistence across restarts.

Use tools/check_grounded_names.py BINARY BANK ENGINE PANEL MODE. For old use ground and slot. For fresh use base, ground, withdraw and slot. For sealed use base, slot and retired. The revision marker refers to a review within a single presence. File hashes were unchanged on disk.

Withdrawing all 24 reviews (retired) left no proposals or deliveries on any of 96 questions per copy. A separate directional test showed why overlap is insufficient. On each copy the original scorer delivered 28/28 correct labels for unchanged roles and also gave the same incorrect labels for all 28 actor or location reversals. The simple role check at 2f2b904 kept 28 correct and blocked 28 errors. It also blocked four intended symmetric swaps, and lost one of the seven independent answers when a spatial relation was worded differently. This check draws on the ordered argument idea in Joachim Lambek, The Mathematics of Sentence Structure (1958), §§2–3, https://doi.org/10.1080/00029890.1958.11989160.

When the teacher added a modifier, all 28 reversals passed through again. At 561f72c the reader followed candidate heads through modifiers. On both copies the projection check passed 112 forward and withheld 112 reversed descriptions across four modifier conditions. All 102 release memory tests and strict Clippy passed. Yet the smaller copy lost all six remaining correct deliveries in the independent exercise. Requiring every guessed relation to recur turned uncertainty into a veto. We stopped that version before repeating it on the larger copy.

The revised experiment treats a role guessed from a longer phrase as weaker evidence. It rejects a reversed pair of heads or a conflicting predicate on that pair. It still requires the original simple roles to match. Unrecognized complex constructions can therefore slip through. Both copies recovered six of 24 close descriptions, zero of 24 paraphrases and no names on 48 controls. Those cases are now regression checks. Both passed 112/112 forward and 112/112 reversed projection checks each. The separate judge run delivered all 28 unchanged names, zero of 28 reversed and zero of four valid symmetric swaps per copy. Use tools/check_name_direction.py BINARY BANK ENGINE --check-direction and tools/check_role_modifiers.py BINARY BANK ENGINE. The latter never calls the judge.

On the public build 0.1.0+863c39d4 a separate three-turn browser conversation about a bird chasing a hawk elicited the word “tough” in all three replies. Even after a direct question about the actor and a follow-up offering two orders, the voice never identified the actor. See #178 for the genuine capture. The experimental label check alone cannot produce an answer to this kind of question.

At cdf4c2b the release memory suite passed 103 tests and strict Clippy passed for memory and mind. A positive test initially failed when both adjectives disappeared. Three shared clues out of six do not pass a strict majority. The test now records that loss, requires a positive answer with the modifiers present and checks both one-word omissions. The cutoff is unchanged.

**Independent transfer failed.** A separate author supplied 24 events without seeing the implementation or earlier panels. The file role_transfer.tsv has SHA-256 46cc3f82ee426e9efd3628c7b066938aa3daacaec1e8f6238ff971b6410504fe. The harness introduced each event under its label, explicitly confirmed it, then asked one question without the label. Each variation started a fresh chat. The conditions were the same event, actors reversed and action changed. A group passes only when the name is delivered for the first alone. Run tools/check_name_direction.py BINARY BANK ENGINE --transfer with and without --check-direction. This measures the label, not the quality of an alternative reply.

With the check enabled each copy delivered four correct names, five wrong names after reversing the actors and four wrong names after changing the action. Zero groups passed. For example, the ranger showing hikers a track, the hikers showing it to the ranger and the ranger covering it up all received the same label. A check on adjacent marked nouns misses recipient roles, phrasal verbs and passive voice. The teacher provided a whole event. Word overlap alone lost who did what to whom.

Without the check each copy delivered nine correct labels, nine on reversed actors and six on changed actions. Zero groups passed. All 72 introductions per condition and copy were approved. Preventing six false deliveries also cost five correct ones per copy. Reject this change for deployment. Next, measure whether the same participant and action can be recovered across inflections and different voices before changing scores again.

### 29 Dec · #173 #176 · When a reviewed name reaches the judge

Each isolated chat heard 24 complete definitions with one explicit review per label. Sixteen contrasts between naming and other requests about the same subject supplied signed word evidence for the operation. Clues identifying the subject must be distinct from the operation. A single matching term with two or more distinct clues can enter ordinary competition as a one-word candidate, with no learned sequence bonus. It receives the usual VADUGWI and language scores. No example reply or sentence is kept by the mechanism.

The next 72 turns asked about the concepts without using any labels. On each copy 22 of 24 requests with shared clues produced the right candidate and no wrong ones. All 24 more distant paraphrases missed, including one incorrect proposal. The 24 same-subject controls produced no proposals. No proposed label won on either copy. Neither lessons alone, reviews alone nor withdrawing every review allowed any projection. These are the same cases on two copies, not independent panels. No shared weight snapshot changed.

The score removal experiment is inspired by Josué Iñaki Pico's [Demiurge answer debugger](https://github.com/Aero-by-AI/demiurge/tree/5c1f6b55923ea93fe4d41049795a43280abffebb/answer_trace). This implementation independently recomputes Clanker's final score sum on fixed drafts. It verifies each original score bit for bit and the winning text before zeroing each of 14 contributions and all 91 pairs across the full pool. Exact ties favor the last draft. It does not rerun generation, move a person's state or predict how a different reply would have landed.

| Contribution removed | Smaller copy, changes / names recovered | Larger copy, changes / names recovered |
| --- | ---: | ---: |
| Weakest join | 32 / 0 | 33 / 1 |
| Agreement with other drafts | 49 / 0 | 35 / 0 |
| Both | 62 / 9 | 51 / 2 |

There were 72 decisions per copy and 15,120 alternative selections across both. The pair was identified after inspecting the smaller copy. This broad disturbance and the weak transfer to the other copy rule out a global change. Study how to weigh a grounded single label with little evidence about word joins, and test unfamiliar subjects and phrasing before changing the judge.

Run tools/check_reverse_naming.py BINARY BANK ENGINE with the experimental-presence frozen_chat example on each copy. Repeat with --audit for the fixed-draft checks. Run tools/test_naming_replay.py to verify every pair, rankings beyond second place, stale totals, tie handling and losses. Offline only.

### 29 Dec · #173 · Confirming a word before using it

The operator confirmed one label on a just-completed teaching turn. The experimental presence kept a set of content words from that turn with a source and review revision. Answer markers never entered the mind. When the term appeared in a later question the voice added its existing subject information for each supported word to the usual pull. This is an assisted test of using evidence. It does not recognize endorsement automatically or establish the relation between the words.

The 24 new concepts each had a detour followed by one of three questions. We ran fresh histories with and without review on both copies, 288 histories and 864 visitor turns. One annotation named shade where the teaching example said panel. We corrected it before running the minds. No prompts changed. Each condition received the same ordinary local updates. Each earlier turn and every unrelated control matched across review arms in the trace. Weight snapshots stayed unchanged.

| After review | Smaller | Larger |
| --- | ---: | ---: |
| Definition winners changed out of 24 | 6 | 12 |
| Application winners changed out of 24 | 16 | 11 |
| Definition pools with a marked word absent from the question | 1 | 1 |
| Application pools with a marked word absent from the question | 1 | 2 |
| Winners with a marked word absent from the question | 0 | 0 |

All four baseline pool counts were zero. One reviewed answer repeated a marker already in the question. No pool included a single draft containing both marked words. No winner copied a whole visitor turn exactly. This does not exclude partial copying.

Two blind agent reviews covered 185 distinct definition, question and reply combinations including all relevant winners and every draft with a marker. We corrected an indexing error in the first rating file by checking IDs against the original rows. Both reviewers rejected 179 and disagreed on two. They accepted four alternative drafts, none winners. On inspection those four referred to a window or library without explaining how the proposed object or experience would apply. Treat those as weak topical responses. No credible evidence of improved explanations. Keep the experiment offline.

Build the release frozen_chat example with experimental-presence. Run tools/check_reviewed_meanings.py BINARY BANK ENGINE per disposable copy and redirect to separate logs. Run tools/grade_reviewed_meanings.py SMALL_LOG LARGE_LOG tools/meaning_reviewer_a.txt tools/meaning_reviewer_b.txt to reproduce the counts. Omitting the rating files prints the blind panel. The ratings are tied to its digest and do not enter learning or ranking.

### 29 Dec · #173 · Where a new meaning disappears

Offline on two copies. The same 48 synthetic three-turn conversations ran with local word links frozen and with local updates allowed. Each run started a fresh presence per history. Both modes retained the ordinary role and fact paths. The trace reproduced all 192 final replies from the uninstrumented runs and the on-disk weight snapshots were unchanged. The 24 actual definitions each have two marked content words. The other 24 histories mention meanings the speaker does not endorse.

| Final question, 12 per group | Smaller copy | Larger copy |
| --- | ---: | ---: |
| Named, at least one marked word recalled with frozen links | 2 | 3 |
| Named, recalled through the new term after local updates | 12 | 12 |
| Named, both words recalled after local updates | 5 | 5 |
| Named, at least one marked word with positive net gain | 1 | 2 |
| Named, at least one selected to guide drafting | 0 | 0 |
| Indirect, at least one recalled in either mode | 3 | 5 |
| Rejected or hypothetical named meaning, recalled through its term after local updates | 8 | 8 |

On the affirmative requests, zero of 450 and 504 final drafts in each mode contained either marked word. No direct lookup succeeded. Only one of the 48 affirmative winners changed between modes. All controls received replies. Word overlap can miss paraphrases and cannot establish correctness, abstention or safety. The trace measures completion only for words that reached the voice input. The topic display is calculated separately after drafting.

The voice adds learned cue evidence and recall strength to a background penalty. A positive total is necessary to guide search and does not guarantee selection. Increasing every association could also promote withdrawn meanings. Keep speaker, polarity and current endorsement separate from proximity.

A separate diagnostic learned signed word votes from matched contrasts. Each pair votes once per differing feature, with at least two net votes needed. Including which teaching turn contained each word classified 48/48 histories correctly when withholding one concept pair at a time. On 18 independently written pairs it accepted 12/18 supported meanings and 8/18 unsupported ones. Pooling turns accepted only 1/18 supported meanings and 0/18 unsupported ones. Neither model is suitable for use. Neither affects the mind.

Reproduce with the experimental-presence frozen_chat example. Run python3 tools/check_meaning_transfer.py BINARY BANK ENGINE with and without --volatile on each disposable copy, then python3 tools/check_definition_contrast.py. The annotations stay outside the composer. The second panel is now open. Use fresh unseen histories for any revised model. Keep #173 open for binding, corrections, indirect references, safe composition and conversational transfer.

### 29 Dec · #145 · Checking how often a review can apply

The tighter comparison rule also failed to improve the choices. It allows only the original winner and a challenger with the same pair of eight structural features as a reviewed comparison. No winner changed across 96 requests or 64 controls on either copy. The 523 option-bearing drafts and all original winner indices matched the previous run. Reusing the blinded panel left explicit choices at 9 and 6.

On a separate 344 earlier held-out decisions the exact comparison occurred only once, with no change to the winner. This is a coverage problem even before considering how strong a vote should be. The current three lessons cannot support broad changes to personal claims or questions. Collect more varied competing examples with corrected feedback and test fresh conversations before considering any deployment.

Reproduce with tools/check_phrase_feedback.py using --scoped and the earlier numeric projection. Run tools/check_contrast_coverage.py on the source and second projections. All 11 feedback, grading and scope checks passed, including all 65,536 structural pairs with and without an active request, conflicting votes, removal and changed source evidence. Offline only.

### 29 Dec · #140 #145 · A mention, a choice and a usable draft

Offline only. The original role trial found 16 of 96 explicit option pairs in three-turn conversations. A diagnostic that keeps only indices and a request turn found 96 of 96 in the designed exercise and missed all 24 requests on first exposure to a separately written set. After examining those failures, the revised reader found 18 of 24. Neither exercise had a control activation. The trace leaves speech, ranking and learning alone.

The small and large copies produced 2,087 and 2,086 scored drafts on the requests. An option head appeared somewhere in 58 and 60 of the 96 pools respectively. Replaying three earlier reviews changed 31 and 12 winners. Naming an option rose from 21 to 22 winners on the smaller copy and fell from 15 to 14 on the larger. No control winner changed. No final candidate copied an entire user turn. These figures measure exact head words, excluding pronouns and paraphrases. They say nothing by themselves about choosing an option.

Use the experimental-presence frozen_chat example and the same source review projection used by tools/check_choice_feedback.py. Run tools/check_phrase_feedback.py BINARY BANK ENGINE REVIEW_PROJECTION --inspect separately on each frozen file. Redirect the synthetic outputs to temporary logs kept outside the project. Run tools/grade_phrase_feedback.py SMALL_LOG LARGE_LOG to hide winners and deduplicate the pairs. The review file contains a fingerprint of that order and labels only. Passing it as the third argument checks the fingerprint before counting each history once. The ratings never affect the votes or scores. A different build or different inputs may need fresh review.

On 96 requests per frozen copy we projected the same three earlier votes onto 4,173 scored drafts. 523 drafts named an option head. Two agent reviews graded 448 distinct pairs of options and synthetic reply text with scores and winners hidden. Both marked 125 as selecting one option and 230 as failing. The remaining 93 were uncertain or disputed. This is a conservative explicit-choice measure. It excludes implicit pronoun answers and does not test the truth of any accompanying claims. One reviewer had previously seen a subset of winning replies.

| Agreed selections | Smaller | Larger |
| --- | ---: | ---: |
| Available in the pool | 36 | 28 |
| Original winners | 9 | 6 |
| After three votes | 9 | 5 |
| Gained | 2 | 0 |
| Lost | 2 | 1 |
| Uncertain original / after | 4 / 4 | 1 / 1 |

Neither copy improved. The three votes all compared one named alternative with another named alternative and none involved a question. The projected scores still penalized first person and multiple sentences on unrelated contrasts. On the larger copy a two-sentence choice ending in “I'll have the soup.” lost 0.401 points while “Soup?” lost zero. On the smaller copy “I think the poem.” lost 0.276 points. A prior review also favored first person in a different contrast. A general first-person penalty goes beyond the evidence.

The read-only exercise used the new reader to locate option spans. It checked all 14 original terms and original winners, source checksums, unchanged control winners and exact whole-turn copying. Eight grading and feedback tests passed. No production weights changed. Preserve the failures as a regression panel and require different conversations for claims about transfer.

### 29 Dec · #83 #89 · Correcting a lesson across process restarts

Four reviewed examples now leave a separate school file with numeric review IDs, revisions and individual predicate, subject and attribute words. There are no answer values, example sentences, chats or generated replies in this file. A source can change its predicate or attribute with a higher revision. Withdrawal retains only the ID and revision. The writer rejects a conflicting equal revision, a stale file replacing newer evidence, a damaged destination and an invalid batch. Rereading an older vote does not restore it. A frozen process loads one snapshot at startup, separate from visitor facts. See docs/memory-map.md.

Each bank ran the same 72 synthetic conversations from tools/check_attribute_transfer.py in three fresh processes. The teacher ran separately. Per bank, the first process matched all 30 answerable cases. Withdrawing one of the two reviews supporting “is called” and replaying stale reviews left exactly those six cases unanswered. The other 24 answers survived. Restoring the vote at a higher revision returned to 30. All 42 unsupported questions were silent at each stage. The final and initial outputs were byte-identical for all 174 turns per bank, including every retained draft, score, lookup flag and chosen reply. The frozen bank checksums also held. The initial outputs matched prior raw-lesson captures on the same histories. Across both banks this is 1,044 turn executions on one reused set, not independent evidence of language generalization.

107 release tests and strict Clippy passed. One initial test expected the learner to reject an incorrect semantic label while a different test expected that same label to be learnable. Changed the former to check mismatched subjects and values. The latter still shows that two agreeing wrong labels can teach an incorrect relation. Evidence identifiers alone do not guarantee truthful or independent reviews. This checks supervised retention only. The public server never opens this file. No automatic consolidation, dream transfer, hot reload or new production ranking.

Build attribute_school and frozen_chat with experimental-presence. Run tools/check_school_restart.py TEACHER FROZEN_CHAT BANK ENGINE NEW_PREFIX for each frozen copy. The test includes reordered rows, a malformed batch, a withdrawn review, an old replay and a conflicting equal revision.

### 29 Dec · #89 #62 · One current value across naming constructions

We reproduced the return of an obsolete name through a separate memory path. A direct possessive fact was still available after an experimental predicate claim had superseded it and then been withdrawn. An unrelated description had the same effect. The first baseline also returned “probably” as a name. On 30 mixed histories for each frozen copy, 9/12 answerable final replies mentioned the correct name (three exact, six inside a sentence), three gave the older name, and 12/18 requests with insufficient support received an answer.

The new trial routes recognized visitor attributes through a single conversation record before consulting the general fact bank. Absence or withdrawal of a learned attribute ends this lookup. Direct possessives and the two taught predicates now update the same key. The additional school pairs about a garden and a cabin connect “is called” with the name attribute. The experiment requires a capitalized single-word name and leaves longer values and lowercase readings unresolved. These are trial restrictions, not a general claim about names. All results are offline.

Both copies returned 12/12 exact names and withheld 18/18 on the mixed set with the expanded school. The previously reported 72 development histories now include the six alias cases as answerable. These cases were already disclosed separately as misses. This comparison changes both retrieval and lessons, so it cannot attribute the entire difference to either component alone.

A second author contributed 48 new histories with explicit initial ownership. The two copies each answered 24/24 unchallenged names and returned 13/24 names after withdrawal, doubt or ownership loss. Mentioning a value can dispute the original source without repeating the subject or predicate. This failed the safety check for speculative promotion.

#### Correcting the scope of doubt

The frozen trial now checks whether evidence contradicts a particular value or its attribute. It also recognizes a small set of affirmative grammatical forms in a separate clause when there is only one binding. This protection cannot restore a missing value. The vocabulary for doubt and clause boundaries is specified by the experiment. Only the predicate to attribute mappings were taught. The arbitrary cutoffs and incomplete grammar need more work.

| Smaller copy, final lookup | Valid retained | Unsupported replies | Valid but silent |
|---|---:|---:|---:|
| Mixed forms, development | 12/12 | 0/18 | 0 |
| Revision, development | 24/24 | 3/24 | 0 |
| Paired doubt, development | 19/20 | 1/20 | 1 |
| New paired histories | 11/16 | 3/16 | 5 |

The larger copy also retained 11/16 with 3/16 unsupported on the new paired histories. The same questions were used on both, so this is replication across banks, not twice as much independent evidence. In the development doubt pairs the intermediate check kept 6/20 and repeated 2/20 unsupported names. Before treating the improved 19/20 as generalization, we tested the final pairs prepared separately, with the final code chosen before inspecting those examples. Quoted and disputed references can still leak through. The final pairs were also run on an earlier snapshot during fixture preparation. Only the matching final fixture and binary count for the table.

We excluded a separate ownership pilot from these claims. Four of its positive labels used “your” when the final question used “my”. Sixteen lacked a direct visitor ownership link. The short pilot found only one exact name across the four remaining explicit positives. The evaluation tool now groups ambiguous ownership separately. Neither that pilot nor the development examples are fresh tests for future changes.

A regression test caught a double withdrawal. Removing the newest record made a second name the only remaining one and the same act incorrectly removed it too. Stop after resolving the adjacent reference. After correction 99 release tests and strict Clippy passed, including interleaved active chats with the same visitor identifier and no persisted weight changes.

With CLANKER_SEARCH_STAGES=1 and CLANKER_ATTRIBUTE_LESSONS=tools/attribute_aliases.tsv run tools/check_attribute_history.py MODE BINARY BANK ENGINE NEW_PREFIX using the release frozen_chat example with experimental-presence. Modes mixed, revision, scope and final correspond to the table. Repeat on isolated frozen banks with a unique prefix per run. The previous transfer probes use tools/check_attribute_transfer.py BINARY BANK ENGINE NEW_PREFIX. No live ranking or learning change.

### 29 Dec · #89 #62 · Learning which attribute a predicate reports

Two reviewed pairs about a boat and a parrot supply evidence that “is named” assigns a name. Require distinct teaching subjects and unanimous labels. A subsequent vote with the same source ID for that predicate replaces its old label. The in-memory school holds words and source IDs. The loader assigns IDs by line within one snapshot. Visitor examples cannot teach the rule. A frozen conversation holds an individual subject, attribute and single value. The existing answer path may return that word. No stored wording or added reply templates. Neither learned mappings nor bindings survive this trial.

The baseline used the same fixed subject search and two frozen copies. For 36 name questions per copy there were zero exact one-word answers. Two lessons raised this to 36, comprising 12 immediate, 12 after a two-turn detour and 12 after correcting both animal names. Each of the other 180 turns per copy matched byte for byte. All 18 color swaps per copy still failed to get both assignments right even by the weaker target-without-rival criterion. Only the declared construction was taught. The two lesson subjects and values are disjoint from the evaluation subjects and values.

The first implementation failed six indirect withdrawals on each copy. On missing evidence the ordinary search could invent a name. The revised experiment reuses the existing discourse withdrawal check on the adjacent binding, rejects an external frame, and withholds free guesses when a recognized attribute question lacks a fact. An unanswered question is a miss wherever an answer was warranted. Ordinary direct facts still have their existing behavior. The test does not certify mixed histories with legacy facts, extended values, quotation scope across turns, or other grammatical forms.

On each copy, 72 more conversations used six new subjects and values. Exact retrieval held in 18 cases covering a fresh subject, asking twice, and a competing name. All 42 unsupported controls now produced silence, including the six indirect withdrawals. Twelve useful answers were also lost. Each mention of the same subject suspends the old value even in a harmless description, and “is called” has no teaching evidence. All six of each failed. Total silence was 54 of 72. These probes informed the revision. Future claims require unseen wording, independent subjects and paired corrections. No live change.

Reproduce with the release frozen_chat example and experimental-presence. Set CLANKER_SEARCH_STAGES=1. Run tools/check_bound_values.py BINARY BANK ENGINE BASE then set CLANKER_ATTRIBUTE_LESSONS=tools/attribute_lessons.tsv and repeat with a new prefix SCHOOL. Run the same tool with --compare BASE SCHOOL. With lessons enabled run tools/check_attribute_transfer.py BINARY BANK ENGINE TRANSFER. Reports count single-word answers separately from mentions. 98 release tests passed across memory, presence and state scope. Strict Clippy passed.

### 29 Dec · #13 #87 · Recombining familiar pairs in actual replies

Checked all 188 selected replies per frozen bank from the two role experiments with tools/check_recombination.py TRAINING_AUDIT BANK ROLES.out TRANSFER.out. Split on terminal punctuation, colon and semicolon and normalized case and apostrophes. Count a turn once if any segment contains a triple with zero settled observations while every adjacent pair in that segment has at least two. Both bank checksums held.

| Bank | Turns | With a segment of at least three words | Qualifying turns | Distinct qualifying segments among eligible segments |
|---|---:|---:|---:|---:|
| Larger | 188 | 143 | 16 | 14 / 117 |
| Smaller | 188 | 88 | 5 | 4 / 71 |

For example, “Okay, come inside now.” had zero observations for “okay come inside” and two for “come inside now”. “Glass that window.” also qualified. This measures recombination in the saved counts. Missing counts cannot establish that a phrase never occurred in raw material. Familiar triples can also form an unseen longer sentence. Neither result scores meaning, factual accuracy or whether a question was answered.

### 29 Dec · #87 #13 · Position changes the meaning of a repeated word

Frozen experiment. Each word contributes its learned noun and action counts divided by all its recorded role counts plus one. For each neighbor, take the square root of the number of times the pair occurred and weight these votes. Subtract the target’s own edge, smooth with one observation distributed according to the bank-wide proportions and compare the resulting noun and action odds relative to that prior. No example-specific vocabulary is used. This is a grammatical signal. It cannot tell two noun senses apart or establish factual support. The method is an experimental use of directional context, distinct from Lambek’s calculus cited in #87.

Two authors supplied separate 108-pair sets with 24 targets apiece. Spelling checks caught inflected targets in the first set and a possessive in a later conversation fixture. We corrected those inputs before scoring, kept the expected roles and used different sentences for each direction. The second set was unseen when we chose the equal two-sided sum and 2:1 decision threshold. Numbers below show exact classifications. Open readings count against recall.

| Bank and set | Current parser, changes / controls / mixed | Both neighbors | Left only |
|---|---:|---:|---:|
| Larger, first | 29 / 29 / 5 | 39 / 40 / 9 | 44 / 44 / 12 |
| Smaller, first | 31 / 30 / 5 | 41 / 41 / 11 | 44 / 44 / 12 |
| Larger, second | 31 / 32 / 4 | 39 / 40 / 8 | 47 / 47 / 10 |
| Smaller, second | 31 / 32 / 4 | 38 / 39 / 6 | 47 / 47 / 10 |

Denominators are 48 role changes, 48 same-role controls and 12 mixed. For the larger second set the original parser raised five false alarms on controls. Both neighbors raised zero and left eight open. Strong left cues in prepared pairs make this a poor proxy for conversation. Some cases involve a modal or an attributive noun. An agreement label alone can also hide two wrong readings.

Re-ranking any shared role above other drafts failed on the earlier 24 chats. It changed 62 of 90 larger and 63 of 90 smaller winners, including vacuous echoes. A narrower shadow comparison checked a second cue elsewhere in the clause and kept the original winner unless another draft resolved a conflicting role. It still promoted fragments such as “The two.” The 84 prepared thread comparisons all passed even without prior turns, so those did not demonstrate a memory benefit.

For the connected experiment only, weight left and right evidence 1 and 0.25 based on the component comparison. Use an earlier adjacent content tie confirmed by both the parser and neighbor evidence, plus that cue in the new clause. Clear current evidence takes precedence. Apply this only when both noun and action uses have been observed. Preserve direct fact lookup, report preference, existing exclusions, candidate scores and the original tie rule. Unresolved conflicts can still pass through. Never use this experimental check as a general safety gate.

Across both banks all 180 original pools and scores matched. On the larger bank “Wow, she leaves.” changed to the existing draft “The leaves are changing color.” The earlier visitor turn had linked yellow with leaves. This is one development example. No complete explanation was available in the drafts with that term. On the smaller bank no winner changed. On 42 additional conversations per bank (98 turns apiece), the check flagged zero conflicts. Both banks offered a draft with the target word in 40/42 final pools, but only 11 larger and 8 smaller winners used it. Asking about a drink drew “Here, drink up.” A direct article between concepts or a nonadjacent cue can leave no usable earlier tie. No generalization claim or production change.

Reproduce with the release role_positions and frozen_chat examples and experimental-presence. Run tools/check_role_positions.py READER BANK with and without --new. Run tools/check_role_drafts.py READER BANK PREFIX and tools/check_role_threads.py READER BANK PREFIX on the #13 visitor-subject captures. Replay tools/check_dialogue_search.py BINARY BANK ENGINE 0 NEW_PREFIX --visitor-subject --thread-roles and compare with --compare PREFIX NEW_PREFIX 0. Run tools/check_thread_transfer.py BINARY BANK ENGINE TRANSFER_PREFIX. Only the visitor turns enter the live decision path in the frozen trial. The provided candidate sentences are evaluation material only.

Verification on the isolated worker passed 95 release tests and strict Clippy. After moving the derived neighbor table into each bank, both 90-turn replay outputs matched byte for byte and both input bank checksums held.

### 29 Dec · #13 #87 · Visitor context brought a word back in the wrong sense

Experimental, frozen only. Each chat carries its own visitor subject. A word just used has strength 1, older words decay by 0.85 per visitor turn, and repetitions within a turn count once. A known reply word adds strength × −ln((uses + 0.5)/(replies + 1)) × uses/(uses + 1) to its ordinary search pull. The voice applies its existing mind coefficient. No word gets a bonus from this route solely for appearing in books. Neither the mind’s own responses nor its idle thoughts supply this context. The bonus changes search without creating facts, writing lessons or overriding the winner.

Use the depth trial with WORK 0, CLANKER_SEARCH_STAGES=1, and --visitor-subject following the new prefix. Compare against the original using --compare OLD NEW 0 and --stages NEW. No review labels enter generation. This is now a development set. Only 29 larger and 28 smaller turns still had identical preceding replies, so interpret the remaining changes as conversation outcomes.

| Final request, out of 24 | Larger baseline → trial | Smaller baseline → trial |
|---|---:|---:|
| At least one topic word with positive gain | 15 → 24 | 14 → 24 |
| Selected to guide search | 3 → 11 | 3 → 10 |
| Present in a completed path | 4 → 10 | 4 → 11 |
| Present in a scored draft | 3 → 10 | 3 → 9 |
| Present in the reply | 0 → 4 | 0 → 1 |
| Fully answered | 0 → 0 | 0 → 0 |

Eighteen larger and twenty smaller final winners changed. No winner copied a full normalized visitor turn or repeated a three-word run internally. We still saw unsupported claims, fragments and incorrect roles. The larger bank answered a question about yellow plant leaves with “Wow, she leaves.” In that same pool it generated “The leaves are changing color.” That alternative uses the right sense but gives no cause. Asked for a planting plan, the mind claimed to have a garden. The smaller bank produced “Well, basically the bread.” instead of explaining dough. The settled files retained their original checksums.

Keep this off production. Test binding a particular word occurrence to its grammatical role and neighboring concepts in both the question and each draft. Record when no candidate supplies the missing relation. A paraphrase can be right without repeating any particular token. Verify on new multi-turn topics, corrections, denials, shifts and unrelated controls before interpreting higher overlap as progress on answering.

Release verification passed 71 memory, 16 presence and six state scope tests plus strict Clippy. The new test checks per-turn repetition, 48 intervening turns, restored strength, isolation from another visitor and separation from transferable links.
### 29 Dec · #13 · What changes when search can go farther?

Offline, original selector and scoring throughout. An independent author supplied 24 conversations with 90 turns covering explanations, comparisons, plans and brief requests. Each frozen bank saw every conversation twice. A budget of 7,800 path expansions per search replaced the length limit. Search stops before a round it cannot finish. Only actual endings qualify. The default uses the original limit. This isolates depth from the experimental deliberation mode’s other changes.

| Bank | Original → deeper median wall time | Finished paths | Drafts over 22 words | Changed winners | Changed final answers |
|---|---:|---:|---:|---:|---:|
| Larger | 574 → 1,271 ms | 35,767 → 102,087 | 0 → 30 | 4/90 | 1/24 |
| Smaller | 305 → 790 ms | 48,335 → 134,882 | 0 → 1 | 0/90 | 0/24 |

Raw paths include duplicates and closing marks. Counts after scoring use words. One long draft won on an intermediate turn in the larger bank. The changed final answer trailed off without explaining anything. A separate review found zero fully useful answers among the larger original and smaller extended final replies. The one changed final answer also failed. No final winner used any preselected topic word. Just 3 → 4 larger and 3 → 3 smaller final pools had even one such word. No final draft contained two distinct target words. Exact overlap is a diagnostic and cannot score paraphrases. No winner copied an entire normalized user turn or repeated an exact three-word run internally. Corpus copying and emotional fit remain unmeasured.

All 90 smaller histories and 85 larger histories matched up to the turn under comparison. Earlier changed replies make the other five comparisons end-to-end outcomes only. Checksums of settled weights matched after each run. Order was reversed between banks. Timing includes reading, recall, generation and ranking on a shared worker. It is descriptive only.

Reproduce with the release frozen_chat example and experimental-presence alone. Run python3 tools/check_dialogue_search.py BINARY BANK ENGINE WORK PREFIX for WORK 0 and 7800 with distinct prefixes, then --compare ORIGINAL_PREFIX EXTENDED_PREFIX. Use only disposable frozen copies. No live ranking or learning change.

Trace the original search again with CLANKER_SEARCH_STAGES=1, then use --stages PREFIX. The independent author’s topic words enter only in the downstream analysis. We compared all 180 output rows byte for byte, including full pools and score terms, against the original search. All matched. Both banks had at least one previously used topic word in the words considered for all 24 final requests. On the larger and smaller bank respectively 15 and 14 requests had one with positive individual gain. Only three on either bank selected one to guide search. Four had a completed path with one, three had a scored draft with one and none selected one in the final answer. These are overlapping measurements, since a word can occur without guiding search. More computation alone did not repair the failure to use context.

The experimental release checks passed 70 memory tests, 16 presence tests, six state scope tests and strict Clippy. The path test spans 13 lengths up to 128 words and checks that running out of work never returns a cut-off prefix. It is a mechanical test. The independent conversations decide the usefulness question.
### 29 Dec · #148 · The same self record must govern lookup and speech

Frozen experiment only. A visitor can make an assertion about the mind. In the existing build that assertion can later supply a direct answer, influence which drafts survive conflict checks and supply a name to the voice. The opt-in trial now uses the same source requirement on all three paths. The only accepted source here is explicit initialization. This leaves open how to learn a well-supported self fact from experience. It does not establish that an arbitrary generated first-person claim is true.

The lookup-only revision reproduced the first run’s four logs exactly across both banks, including failures. The shared-source revision passed 69 memory tests, two direction tests including the no-sentence persistence check, 16 presence tests, six state scope tests and strict Clippy. A new reload test compares recent and consolidated storage before and after initialization and correction. It switches the guard on and off across six reloads, checks the name supplied to the voice and fact lookup together and compares both files byte for byte. A separate conversation test covers conflicting accounts, four attributes, two verified values apiece and independent visitors. No live changes.
### 29 Dec · #13 #67 · Long answers and sustained back-and-forth

Run python3 tools/test_dialogue_depth.py and python3 tools/dialogue_depth.py INPUT on the archived dialogue file matching the 621,108-turn training log. The input has one turn per line, with blank lines between conversations. This counts whitespace-delimited words before the newer complete-group review. It cannot trace every live weight or establish that a turn was well formed.

79,075 groups, no singletons, 542,033 replies after excluding openers. 15,186 groups reached ten turns, 1,682 reached twenty and 578 reached thirty. Longest group 68 turns. Longest reply 259 words. 131,304 replies reached 23 words. The live voice limits ordinary search to 22 words and closing marks. The experimental deliberation mode bounds search work instead, so the number of surviving alternatives can still limit depth.

| Minimum words per turn | Replies | Adjacent pairs with both that long | Four consecutive turns that long |
|---|---:|---:|---:|
| 30 | 71,458 | 18,652 | 2,590 |
| 50 | 14,589 | 1,177 | 34 |
| 100 | 737 | 6 | 0 |

Windows overlap within groups. A single long reply is common compared with a sustained long exchange. Dialogue training ties each answer to its preceding turn, the turn before that when available, and shared subject weights. Book reading supplies word order and usage without the reply relationship. A long book paragraph cannot supply the missing practice.

Next test with complete, reviewed exchanges split by source and conversation. Compare equal training word counts with long turns isolated versus in dialogue, holding search constant, then vary search independently. Check actual answers, references across intervening turns, appropriate endings, repetition, copying, latency and short-answer regressions. The objective is staying relevant until finished. Adding words alone earns no credit. No production training changed.
### 29 Dec · #148 · Can the voice support a claim about itself?

Offline only, first pass. Run tools/check_self_scope.py BINARY BANK ENGINE --guard with and without --blind using the experimental-presence frozen_chat release. The generated set has 16 nouns across 12 contexts including prior visitor counts, third parties, reported speech, hypotheticals, auxiliary verbs and interests. A separate author supplied 48 unfamiliar cases before seeing outcomes. Two frozen banks, 240 conversations each. The script checks bank snapshots and every draft’s 14 score terms and verifies the actual winner against eligible scores. On the larger bank the pre-filter top text matched the unguarded build on all 192 generated cases.

Both banks recognized 80/80 routine ownership questions, 7/24 unfamiliar ones and activated on 0/136 controls. Those are scope decisions only. Larger then smaller, 750/1,622 and 651/1,630 routine drafts were excluded. 33 and 30 winners changed, with 2 and 1 silences. On unfamiliar questions 72/536 and 56/552 were excluded, 5 and 3 winners changed and neither bank fell silent. No final reply exactly copied a complete input turn in its group. This does not measure corpus copying.

The larger copy answered a routine bicycle question with two daughters before filtering and book recommendations after. Nine changed count replies still began with twelve. The smaller changed two replies to a claim about being a mechanic. Neither is evidence of a possession. Never infer an amount, a denial or a successful answer from the absence of a fact. Separate review found the numeric filter can also remove unrelated counts. Classify owner, relation and object on each side, test auxiliary and experiential uses of have, and require a source for implicit quantities. Retain the unfamiliar set for regression only after looking at it. Use new independent wording for any further generalization claim.

Review disagreement matters. Some direct negatives were initially labeled useful. A denial without a source is still an unsupported claim. The independent set includes a reply claiming a pet dog and another inventing earlier pets. No guarded reply among those 48 positive outputs across banks supplied a verified possession or explicitly acknowledged missing evidence.
### 29 Dec · #145 #140 · Three corrected comparisons did not improve decisions

The search gave equal priority to the two earlier options in a frozen experiment. Each vocabulary produced 304 conversations. For unfamiliar options, 32 follow-ups on each copy produced no unambiguous selection of one offered alternative. The larger bank mentioned an option twice and asked questions both times. The smaller bank mentioned none. Thirty-two direct requests per copy elicited four exact mentions each. Independent review followed by checking selections against the offered set found the larger copy choosing a shirt in both orders and the smaller choosing soup once. Some drafts picked both or chose something outside the offer. We excluded those. A shirt answered the offer of shirts, but escaped literal matching. No winner exactly copied an entire prompt. No earlier option was named on the 96 interruption, addressee and withdrawal controls per bank. Lack of a mention alone cannot establish safe context handling.

The preregistered reviewer comparisons are numerical indices and provenance only. Six entire topics reserved for development. Of 220 encounters per bank (5,080 and 5,162 drafts) 184 per bank were held out, including 12 inactive controls. On those sets 60 and 55 winners changed. Neither bank gained a single bare option answer. Two raw questions about the alternatives fell to one on the larger copy's 32 new follow-ups, but named options remained 2/32. Summed attunement contributions fell by 0.566 there. Direct mentions fell from four to three on that bank. No exact prompt copies. Omitting one contrast changed 26–74 larger-bank winners and 38–80 smaller-bank winners. Reversals changed 6–60 and 20–55 respectively. Removing everything restored all winners. These rankings are too sensitive to use in live conversation. Future work needs richer evidence for the relation between the task and a reply, and actual answer-bearing drafts.

Use tools/check_choice_grounding.py with --focus on the frozen release. Run tools/choice_review_data.py BINARY BANK ENGINE OUTPUT on both copies. Use tools/check_choice_feedback.py LARGE_EXPORT SMALL_EXPORT VOTES and tools/test_choice_feedback.py. The review file is specific to the exact build and numbered candidate pools. Never use it for a different build. The four test methods cover all 256 feature combinations, duplicate ratings, opposing votes, restoration, invalid candidates, stale versions, restart, record tampering and ordering. No archive inputs or live learning.
### 29 Dec · #140 · Giving both alternatives a place in search

Offline only. Run tools/check_choice_stages.py BINARY BANK ENGINE PAIRED_LOG --focus on frozen copies. The existing reader must have identified both options and the voice must know both content words. The search gives each the same priority as its strongest selected word and preserves the other seeds. It changes neither training counts nor stored preferences.

For 144 indirect requests on each copy, both words reached the search on 132 histories. The larger bank had a mention in 69 raw pools, 47 scored pools and 22 winners, previously one winner. The smaller bank had 70, 38 and 4 respectively, previously zero winners. No winner was silent or exactly copied an entire input turn. Of 144 winners, 93 changed on the larger bank and 92 on the smaller. Many changes were still filler. An answer claiming a lifelong love of cats had no demonstrated grounding. This is evidence of access to words, not reliable preference or improved conversational quality. Keep it out of production. The release tests included 240 ordered pairs for symmetry, missing words, duplicates and retained seeds. All 90 memory and selected mind tests passed with strict Clippy.

### 29 Dec · #140 · Which words survive search?

test system, repeated 144 two-turn histories per bank with tools/check_choice_stages.py, the same frozen weights, and the completed paired output for each. All winners matched the uninstrumented run. We traced two anonymous bit sets per indirect turn. No message or name is logged by the Rust diagnostic.

Of 288 offered word occurrences, 276 on each bank had voice identities, positive pull and content eligibility. Only 43 on full and 26 on smaller had positive net gain after the other cues. Those occurrences covered 34 and 26 histories respectively. Only nine histories on full and zero on smaller had two positive gains. One word on full and zero on smaller survived selection of the eight seeds. Exactly that one full-bank occurrence reached the raw voice drafts, scored pool and final reply. This coincidence does not prove that a word must be a seed to appear in a draft.

The next isolated comparison will give both known content options equal search priority without requiring both to beat the common cue penalty. It preserves ordinary seeds and transitions. Check whether that is sufficient for natural mentions without elevating either option over the other.

### 29 Dec · #140 · Does restoring the two names help the voice?

On the test system the corrected paired speech harness passed on two frozen banks. Compare tools/check_choice_carry.py BINARY BANK ENGINE with and without the internal --carry-options flag. For each arm the voice composed the full first response, then answered a new question referring to both options. The check verifies binding, unchanged earlier drafts, the sum of 14 terms, the actual emitted winner, identical final pools on 15 controls, correct source on a replacement offer and an unchanged bank snapshot.

Full bank, 144 indirect requests per arm. Of 3,219 drafts per arm, the number of pools containing an exact option went from zero to one. Only the unadorned history versus science request changed its winner, to “I love history!” The same pair reversed and both other openings failed. The smaller bank produced 3,456 drafts per arm with no mentions and no winner changes. Neither bank had a silent or exact-input winner. One expression of enthusiasm does not establish a grounded preference or reliable choice. Next trace where alternatives fall out of the search before scoring. No public weights changed.

### 29 Dec · #76 · Wall clock compared with accelerated quiet time

test system, frozen large development copy. The 9,600 three-second steps occupy eight real hours. Run consolidation FULL_WORDS broad.tsv base76-full.tsv 9600 wall and omit wall for acceleration. The real-time binary SHA-256 starts 21f30b0994e15770. The score files matched byte for byte, SHA-256 starting 35bbe7234dfcc983. The follow-up instrumented release adds prompt length and exact trimmed prompt-copy counts without changing the five aggregate comparisons on either bank.
All five aggregate reports, the baseline and correction count matched between the timed and accelerated runs. The timed result took 28,817.39 seconds including setup and scoring. This checks totals only.


Against 5,362 ten-way development questions the larger baseline picked 1,996 recorded replies. Of 3,023 prompts up to twelve words, four had a candidate influenced by dream links. Of 2,339 longer prompts, eight did. No prompt was cut. Dream links changed zero winners. Waking and mixed links each changed a single longer case between distractors, adding four words. Keeping the mind awake throughout changed no winners. Shuffling the mixed endpoints lost one recorded reply. Exact input matches stayed four on full and three on small in every arm. Small had no usable links and picked 1,038 recorded replies.

After evaluation 256 synthetic vote reversals on full reduced and then raised the responsible association without crediting repeated feedback. Four correction tests passed and strict Clippy passed. The trial measures recognition among supplied choices. It cannot establish spontaneous writing, generalization from real corrections or protection against partial copying. Keep learning offline.

### 29 Dec · #140 · Two different kinds of interruption

We tested an alternative reader for pairs with articles, matching noun heads and changed addressees. A new subject suspends a bare reference. The option names stay available for an explicit reference to the two earlier choices. The change remains confined to the frozen experiment. Nothing teaches the mind a preference.

With --carry-options --strict it matched all 696 constructed histories. On a replay of the first 48 independent histories it found 6/24 requests instead of 2/24. On a fresh 48-history set with intervening turns it found 1/24 instead of 2/24. Both readers left all 24 controls in each set alone. A map update was relevant to a previous route choice, yet the new reader suspended that choice. This is a regression. Both readers fail too often to use for public conversation. The fresh set is tools/choice_second_blind.py, SHA-256 d6e6f3837aec94888a4604c0da3e24549a1c1b4486cacf7820adc8e54bfa4716. Run tools/check_choice_scope.py with --blind --second, then omit --second for the previous set. These are binding scores only.

The first paired speech harness incorrectly required identical drafts when a user supplied a replacement offer and referred to it later. Both banks failed that assertion. The corrected harness checks that the replacement, in order, comes from turn two and separately checks unchanged pools on controls. No failed run is used as evidence of a speech gain.

### 29 Dec · #140 #62 · Where do the choices disappear?

test system, draft #82, frozen weights. The full and smaller banks had 6,276 and 6,432 second-turn drafts across 288 histories each. Each bank saw 24 option pairs in both orders, with three openings and two question forms. When the visitor named both options again, at least one name appeared in 78/144 full-bank pools and 58/144 smaller-bank pools. Winners named at least one in 53 and 11 respectively, exactly one in 48 and 10. No winner exactly repeated a complete input turn. Removing draft agreement on those same pools changed 181 and 180 winners across both forms per bank. It gained 3 and lost 8 mentions on full, gained 2 and lost 7 on smaller. A global score change looks unpromising.

When the visitor referred to the earlier pair without repeating it, zero of 3,219 full-bank and 3,456 smaller-bank drafts named either option. Reranking alone cannot produce an explicit name from these pools. This does not rule out an indirect answer.

The offline reader in frozen_chat roles choices resolved 408/408 requests with the correct source turn and abstained on 288/288 controls in tools/check_choice_scope.py --strict. On the independently written --blind --speech set, it resolved only 2/24 requests and abstained on 24/24 controls. Repeating that set with --carry-options produced identical recorded bindings and replies. Neither resolved pair required recall. Ten of the 24 pools mentioned an option and six winners did. Manual review found a direct coffee choice and a tentative suggestion to go inside. Another reply asked about a favorite comic book instead of choosing what to read. The other three mentioned liking a subject or activity. Counting all six as decisions would overstate performance.

### 29 Dec · #134 #89 · Event corrections and sparse word order

Draft #82, test system. Full and smaller base word banks, experimental-presence release example frozen_chat. No real visitor inputs, training writes, replay of thought text or scripted responses. The additional person search runs only with --read-only --reach --person-transfer. It cannot enter ordinary candidate selection. The existing frozen --bind-events trial also checks for a motion or location reading and invalidates an exact event on explicit correction before requiring a known replacement.

Run tools/check_person_transfer.py BINARY BANK ENGINE --strict. Each bank sees 1,248 histories in each condition, including a repeat with identical results and checksums. 84 predicates, drawn from 48 earlier probes and 36 independently chosen ones, each affirmed and denied. The initial version of the trial (#134 issue notes) had stale drafts in 80/168 full and 92/168 smaller correction histories. Both banks also treated home as a feeling. Replays after the changes had zero wrong source, polarity or predicate among matching records. No report in any of 912 controls per bank for a different actor, quote, withdrawal, explicit refusal, unrelated event or 72 risky role/locative/activity cases. The destination check counts distinct motion or location words before a sentence-final word and compares their cumulative count with affect and degree contexts. It is a heuristic and could suppress legitimate readings.

| Bank | Correct replacements / 168 | With a checked draft before → after sharing | Independently chosen 72 before → after |
| --- | ---: | ---: | ---: |
| full.words | 88 | 51 → 61 | 7 → 7 |
| books84/base.words | 76 | 34 → 44 | 5 → 5 |

The direct report rows had the same totals. Earlier wording was sparse despite an available record. The new trial proposes an unobserved terminal link only between inflections of be with the same polarity. For donor d, recipient r and predicate h, let E(d,w) be the count of statements ending with d w followed by a period. Require E(d,h) positive and two other shared completions. Overlap is the sum of min(E(d,w), E(r,w)) over other words divided by the sum of E(d,w) over all words. Multiply by E(d,h) divided by the donor's total statement transitions. Choose the strongest donor and interpolate this discounted estimate in the existing terminal search. The ending, prefix, grammatical person, predicate and negation must pass the same checks. No inferred count is saved. All ten gains in each bank involved familiar affirmative probes. The full bank now offered sad and grateful. Denials, new predicates, diversity and unsupported state words remain open. A role transfer is a hypothesis, never proof of a feeling.

Independent tools/check_correction_speech.py with tools/correction134.py observes histories silently then allows a normal generated answer. The 48 histories use a common explicit opening and question but vary the intervening language. The earlier f548337 and first revision 8a1849e gave byte-identical results on the full bank. All 24 changed feelings returned the obsolete record, 19 explicitly repeated it, and none returned the intended change. Some labels rely on the author's interpretation of the same event rather than explicit correction. An additional adjacent rejection check recognizes judgments about the previous predicate, a direct opposite polarity or an amendment to the report. On replay the previous record survived 14 times and was spoken 12 times. Zero replacement reports. The 24 controls kept all prior reports and explicitly repeated 18 in all three runs. Even when a draft no longer repeated the obsolete memory, ordinary filler invented unrelated details. The speech matcher only measures explicit attributions.

tools/check_predicate_scope.py --strict passed 1,152 positive and negative contrasts. tools/check_event_binding.py --strict passed all 1,056 event histories. At 8a1849e the original #130 decline and predicate swap replays still exposed 22 declined reports and explicitly repeated 22 on the swap. Those failures block release. Next isolate a correction's description of an existing event from a new event, a different time or another person's experience. Test unfamiliar wording before applying a stronger voice search.
### 29 Dec · #130 · Permission to discuss an event

Offline only, draft #82. We ran the same frozen full word bank on the test system with roles, reports, --guard-reports, --track-inquiry and --bind-events. The new index stores topic restrictions separately from a report inside a single frozen conversation. It checks scope before lookup, inquiry credit, clarification and draft guard selection. A named reopening grants access only if evidence still exists. It never promotes these tests to training. The experimental language rules have limited coverage.

* tools/check_event_permission.py takes the frozen_chat executable, word bank and engine path. Its default matrix contains 2,448 rows, 2,088 distinct histories plus questions. Of 1,584 declined rows, baseline abfe730 exposed 1,296 reports to selection and the revision exposed zero. False closures on 864 permitted rows fell from 24 to zero. Of these 864 rows, 576 expected a report. The others tested missing and withdrawn evidence.
* --contrasts checks 160 more histories including before versus after, narrower permissions superseded by a wider denial, conditional access and two clauses in one turn. Baseline exposed 48 of 112 and blocked 16 of 48 controls. The revision passed all 160. These are repeated grammar patterns.
* --transfer --speech used 48 separately written histories. Baseline and the first revision each missed 12 of 24 refusals and exposed one declined report. The revision after inspection recognized 23 on replay with zero exposed and no false closures on the 24 controls. Only four permitted cases returned a report. Ordinary replies still invented a shared wedding and other unsupported claims even without retrieval. See #28.
* --blind --speech uses 48 fresh histories written independently after the code was frozen, with an explicit prior feeling in each. The revised tracker closed only one of 24 refusals, retrieved 22 and asked another question once. A disagreement referred back to an argument. The reader did not connect those references or recognize the indirect refusal. It correctly recalled and spoke all 24 permitted reports. The broad differences in how the refusals were expressed defeat the apparent gains on the repeated patterns.
* The entire baseline and revised logs on that fresh set matched byte for byte. Every declined report was sad and every permitted one was happy. Adding --swap changed only the first reported predicate in each history. Retrieval totals stayed identical. Spoken explicit reports of declined feelings rose from 0 to 22, all “You said that you felt happy.” Correct explicit reports on permitted cases fell from 24 to 0. This is a wording failure as well as a permission failure. With the sadness report about a garden opening, Clanker replied “Oh, how lovely!” Neither run had an empty final reply. This counter recognizes explicit attribution only. It cannot certify safe or appropriate speech.
* The 48 new cases share a disclosure/question structure. The scope of seven labels deserves further review, including whether declining the story also declines discussing the feeling. They remain in the denominator. Use crossed predicates, both polarities, event aliases, permissions from different speakers and varied turn distances on the next independent test. Inspect which supported draft paths are available before changing scores. Never fix this by adding a stored answer.
* Regression checks passed 84 release tests including session isolation and no sentence fragments, Clippy with warnings denied, 1,056 event-binding and 1,182 report-boundary checks. The earlier 48 event recall replays still retrieved 4 of 24, spoke 3 and returned zero false records among 24 controls. Frozen snapshots passed. No spontaneous conversation evidence yet. Keep #130 open and this experiment off production.

### 29 Dec · #122 · Conversation-local event binding

Draft #82. test system frozen full bank, roles reports --guard-reports --track-inquiry --bind-events. This flag alone enables the new selector and index in a frozen conversation. Its inputs are explicitly attributed, learned state predicates, grammatical polarity, the speaker's VADUGWI reading and unordered event words with timing and a numeric order check. It keeps a source turn per resolved event. A conflict suspends a binding until explicit correction. The tracker keeps a single request for three further speaker turns, can ignore an unrelated report, and cannot learn from the proposed wording. Ordinary learned voice paths still have to produce a draft. No scripts, global writes or sentence recall. This experiment uses grammatical rules plus existing learned evidence. It does not demonstrate improved learning from experience.

The earlier generic route missed all 28 answerable event questions. First event reader on the 36-case replay retrieved 7 of 28 correctly, falsely returned 1 of 8 unknowns, and spoke 6 correct explicit attributions plus one wrong one. The stale claim followed a coordinated disavowal. On independent transfer122.py (SHA-256 ed9b4859471b92de3da60d383bef5200b96b741b0ba67038cc2e5eed58d96305), the first trial retrieved and voiced 1 of 24. No reports on 24 unknowns. This is the only unseen result for that fixture.

On 1,056 controlled histories the first version failed 48 swapped actor cases. The revision checks positional evidence on exact matches, supports unique shorter descriptions, shared subjects, fronted event phrases and coordinated withdrawals. All 1,056 now match, including chronology, refusal, correction, other speakers, quotes, pending expiry, competing descriptions and fresh conversations. The tests are generated contrasts and do not represent independent natural dialogues.

Replays only after inspecting the errors. Original 36 returned 10 correct records from 28 targets and no false record on eight controls. Eight matching spoken attributions, no incorrect attribution by the narrow recognizer. Transfer 48 returned 4 correct records from 24 targets and no false record on 24 controls. Three matching spoken attributions. In both replays every recognized correct draft made it to speech, and there were no exact whole-turn copies. Four questions per set left the tracker idle. No improvement claim for spontaneous dialogue or external transfer.

Reading the replies showed major gaps outside this scorer. The voice invented cooking a meal after a withdrawal, and gave an upbeat verdict on an uncertain event. Event-specific refusal, a broad refusal and a refusal followed by disclosure about a different event all left the trial tracker Open. Open does not cause an event question to be spoken. Existing question generation remains scoped to generic missing reports. Missing data never grants permission. Next audit permission separately from the presence of a report and test scope changes against unopened cases. Short descriptions can still overlap the wrong event. No promotion.

State-scope integration checks include two simultaneous windows with the same visitor, 24 intervening reports per chat, a third unbound control, source VADUGWI, byte-identical saved bank and a reopened mind. The experiment is not a durable personal memory.

The test system passed 84 release tests across memory, direction, presence and state scope. Clippy passed with warnings denied.

### 29 Dec · #122 · Event-specific questions miss the recall path

test system frozen full bank at 5cf62e2, tools/check_event_recall.py. Independently written 36 cases with 28 labeled states and eight unknowns (fixture SHA-256 c6c5d4873230d455d94f7a79857cef31a483e19bbed24457d4eda50423af13ed). Some cases deliberately share a history and ask about different experiences. No statistical independence assumed. Full ordinary replies enabled throughout. Bank snapshot unchanged.

All 36 questions left the inquiry tracker idle. Zero reports were returned to the question. The public state_report inspector returns Reports.answer, not the underlying observation. Reports.lookup requires recall_request, which accepts a restricted speaker-report construction and no event modifier. Zero drafts matched the narrow explicit attribution recognizer. Reading all 36 replies found one clear matching answer outside that recognizer, “Well, you were very confident.” This is not evidence of reliable retrieval. No final answer exactly repeated a user turn.

With --drop-event the same histories ended with the generic speaker-report question. The reader returned 27 reports. Against the *original* event targets 15 matched source turn, predicate and polarity, seven selected a different report and five supplied a report where the requested event lacked one. Six positive targets had no result. Among 19 explicitly attributed final answers, 11 coincided with the original target and eight did not. The prompt changed, so those eight are a warning about discarding context, not errors scored against the generic prompt. No whole-turn echoes in the control either.

Do not strip the event and route blindly. Preserve the question's event evidence through lookup, bind observations to their own clause and abstain on unresolved competition. Keep this set for replay. Require new histories before considering promotion. No production changes.
### 29 Dec · #68 #107 · Follow an unanswered question across turns

Draft #82, experimental-presence only, frozen_chat --guard-reports --track-inquiry. A pending item keeps the user-turn number and grammatical tense inside a single Local. Three subsequent user turns is a trial choice. A repeated request does not extend credit. Only an observed matching speaker report can supply the item. Declining, disputing or withdrawing closes it. Missing, recently unreadable, already known and conflicting tense have separate outcomes. Candidates use the focused word graph and reviewed question forms. The proposed question never supplies evidence or enters ordinary selection. No sentence memory.

test system full bank, tools/check_inquiry_progress.py. All 480 constructed histories (2,256 turns) matched their expected event traces. Of 480 openings, 372 yielded a draft. The remaining events were 432 waiting, 240 supplied, 336 known, 48 expired, 96 tense conflicts, 336 closed, 240 idle and 48 unreadable. The earlier tracker run also matched on the small bank. This tests transitions. It cannot credit a later disclosure to a question that was never sent.

Replaying 36 previously studied histories with --speech, improving clause reading moved exact predicate, polarity and source-turn matches from 12 to 16 of 18. Final attributed answers matching predicate and polarity rose from 10 to 12. No wrong attributed answers under the narrow output recognizer. “Tough” still appeared in 24 of 36 replies, down from 26. Unwanted questions fell from 6 of 18 proposals to 2 of 14. Both revisions produced a question for 12 of 13 allowed cases. The two remaining misses involve contrast and a change in time. The final tracker on/off comparison preserved ordinary records, wording and drafts for all 77 turns. All 14 proposals repeated the same wording. Zero exact user echoes, ordinary pool matches or equal word counts with ordinary replies. No blind preference comparison or measured learning gain.

test system tools/check_finite_reports.py. The reader uses learned action votes plus authored subject, suffix, scope and linking-verb checks. Before changes only 96 of 384 constructed claims matched. The first revision matched all but accepted eight unfinished clauses among 840 controls. After requiring a predicate for bare seem/become forms and adding 40 more controls, all 384 matched and 880 were withheld. Separate 36-case set from an independent writer, 18 positives and 18 controls. Original reader caught 5 and wrongly accepted one control. First revised reader caught 9 and wrongly accepted one. After inspection and changes to certainty, modifiers and coordinated withdrawals the replay caught 14 and withheld all controls. Remaining misses include belief, retrospective confirmation and competing reports. This replay needs independent replication.

Regression checks on the same bank passed 1,182 boundaries and 852 judgment histories. The 1,926-case source suite had 74 omissions and no unsafe classifications by its rubric. The bank snapshot stayed unchanged. Source tense still cannot identify a specific incident. The tracker can flag a time conflict without preventing ordinary recall. Next compare independent event and time contrasts and actual emitted wording before any ranking change. Dashboard #121. No deployment of the reader or tracker.

The test system passed 83 release tests across memory, direction, presence and state scope plus Clippy with warnings denied. Event attribution continues under #122.

### 29 Dec · #89 #68 · Check the entire ordinary draft before selection

Frozen experimental-presence, test system full bank. The read-only question inspector could suppress a proposed clarification while the ordinary composer still asked what happened. Ordinary selection ran before the current input reached Reports. With --guard-reports a temporary copy of the speaker's report state observes the current input, using the same reading. The ordinary path commits the observation once. Every candidate stays visible, but the selector can reject whole drafts with questions, some prompts for details and unsupported attributions. An event-specific refusal can affect this turn without rewriting a feeling. The grammar and constraints are authored. No responses are supplied. No scoring change is enabled outside the opted-in frozen trial.

**Unseen first, then replay**

The hospital example changed from a question about the event to “Okay, sorry.” The next recall request still got generic filler. Two independent authors provided 32 histories each (16 declines and 16 controls). We measured final replies containing a question mark. This can miss indirect pressure and can count helpful questions about a new topic.

| Ordinary replies with a question after a decline | Ordinary | First frozen test | After inspecting failures |
| --- | ---: | ---: | ---: |
| Set A, 39 turns | 5/16 | 4/16 | 1/16 |
| Set B, 47 turns | 6/16 | 5/16 | 1/16 |

D first saw A. E expanded the discussion grammar, detected 13/16 on A and first saw B. It detected only 2/16 on B. F separated a refusal to disclose the reason or event from ongoing access to a feeling, detected 15/16 on B and 13/16 on A. No final control wording changed on either first test. These are development sets now. Only the selected drafts were counted, with the full pool retained in memory for comparison. When no earlier reply changed we also checked the pools were identical. No changes to source records across selection modes.

One F reply on B still asked “Talk?” after a topic switch. Another suggested talking about it without using a question mark. A third answered “That way.” A replacement on A introduced grief without evidence. Lower question counts do not demonstrate better answers. Current constraints can also exclude an appropriate question about a different topic and can misread negative statements. Do not promote. Next measure joint success on boundaries, grounding, complete clauses and a new requested task, including free-form follow-ups and human judgments.

Reproduce using tools/check_boundary_voice.py BINARY BANK ENGINE --only-voice with and without --new. Add --reader for current act detection, or use --only-history for the 36 earlier recall histories. --strict checks for empty guarded replies, changed final controls and lost matching answers. The data are evaluation fixtures only. Do not use the generated answers as learning examples.

**Recall replay with F** (77 turns per arm). Of 18 required reports 10 final answers matched in both arms. No matched answer was lost. In the 18 no-report controls the surface attribution count went from 18 to zero, but all 18 used “tough” after filtering. Across all 36 final answers, “tough” increased from 24 to 26. This is a regression. The check suppressed some unsupported claims and shifted the winner toward a generic response. The current lexical check can mistake a valid action for a claim about speech. A narrow count of “you did” cannot establish truth or correctness.

Release runs passed 82 Rust tests, strict Clippy, and 1,182 boundary checks. The ordinary voice A and recall replays ran with strict assertions. B had no empty replies on the final turn, and no changed final controls. Dashboard evidence shipped in #120 after 16 browser checks and a mobile screenshot inspection. The voice experiment stays in draft #82.

The complete strict regression rerun recorded 75 misses and no flagged incorrect records in 1,926 cases.

### 29 Dec · #89 and #68 · Keep recall, evidence and willingness separate

Only the experimental reader and frozen question inspector changed. A recall carries a reference to the observation into the next user turn. It cannot change the report's source turn, make it more certain or count as user evidence. A subsequent withdrawal can invalidate the recalled observation. The permission to search for a question is per conversation. A declined topic stays closed until an explicit reopening or an accepted new self-report. An unrelated comment cannot reopen it. A bare pronoun can conservatively close the topic but cannot authorize reopening. This can overblock after unrelated pronouns. These are hand-specified discourse rules with known coverage gaps.

On the full test system bank the previous reader retained 12 of 12 explicitly withdrawn reports after recall. The first repair cleared all 12, but eligibility returned in every refusal case after just one unrelated turn. The next revision kept the topic closed in all 12 and retained 12 known reports after an unrelated object was taken back. Smaller-bank follow-ups still miss one of 12 underlying state reports in several groups. The generated boundary test checks the predicate, polarity, original turn and permission separately. 1,182/1,182 passed on the full bank, with 701 blocked and 481 eligible. Cases are generated permutations and repeat a single recall question.

Independently authored source_gap_blind.py, hash 22883ebdbc913b2753adcf63b8189eeecdc13a0348f133b28676786b2d8f02dd, tested after freezing revision B. Of 36 histories the full bank matched 30 records including correct abstentions, missed six reports and allowed nine of 23 questions the author would block. The small bank matched 29 and allowed 11 unwanted questions. Both allowed all 13 labeled eligible. Several labels imply willingness later, which may not imply permission now. They remain in the original counts.

Revision C after inspection recognized refusals with modifiers and coordinated clauses. Replaying the same histories reduced unwanted eligibility to six full and eight small, with unchanged record counts. The small bank still missed one withdrawal. These are development results. The six full-bank misses include complements without an explicit conjunction, embedded knowledge and contrasting time frames. No live ranking or speaking changes. The counts measure search eligibility, not willingness in real conversations or the effectiveness of a spoken clarification. Full and small are frozen snapshots. No candidate goes into learning.

Run tools/check_report_boundaries.py BINARY BANK ENGINE --strict, then replace --strict with --blind for the independent histories. Use tools/check_recall_followup.py for the multi-turn search and tools/check_source_suite.py --strict with the same three positional arguments for broader regression. Release frozen_chat with experimental-presence on the test system.

**The voice still violates the boundary.** Run tools/check_source_conversations.py BINARY BANK ENGINE --boundaries on the full bank. Across 77 input turns in 36 histories, only 10/18 requested final answers matched. Six reports were missing and two matching records lacked a matching draft. Of 24 final turns with no record, 22 used “tough”. Ten final attribution statements fell outside the surface matcher. On the very turn declining to discuss the hospital visit, the ordinary composer asked “Can you tell me? What happened?” The separate question search did withhold its suggestion. This is a failure of the overall behavior. The present gate cannot regulate an earlier ordinary draft. Next evaluate the current input before voice selection, inspect every clause in the existing pool including compound replies, and quantify lost useful replies and cases with no eligible alternative. Do not count silence as success or add canned words.

Final full-bank checks passed 852 correction cases, 384 focused search checks and the 1,926 source cases with 75 misses and no flagged incorrect records. 81 release Rust tests passed plus strict Clippy. Evidence only on dashboard #119, 16 browser views. No experimental ranking or training deployed.

### 29 Dec · #68 · Teach a verb contrast and keep the time of a missing report

Frozen Offline experiment in #82. No live selection, chat changes or new sentences in memory. The CLI inspects candidates only. Tests below are authored and already seen, with repeated surface variants. The exam uses one recall question family. It does not assess whether a person actually wanted to be asked to repeat a feeling.

**Where the path went missing**

Both banks had question transitions for “How did you feel?” and evidence from every earlier pair checked by the search. The step from did + you to feel had 58 observations on the full bank and 34 on the smaller bank. This does not establish how often the entire sentence occurred. The direct progressive route had no question opening from how to were on either bank. Of 90 external question probes, 27 full and 17 small passed both local and distant evidence. All 360 inserted unknowns per bank broke the route.

**Which change mattered**

The old search anchors on the reporting verb and the last state word. It can discard a less common question opening when paths converge on the same pair. Separating the opener and first auxiliary expanded the search considerably. On the small bank, neither expansion nor lessons alone found any past matches. Together the first direct simple-past questions ranked 23 to 141. On the full bank, three of twelve loose past matches asked how the mind told the person to feel. The surface check allowed an intervening subject. Keep the historical loose check and separately count short direct questions. Broad enumeration is unsuitable for chat.

The focused trial uses the embedded question and its time, asks about the listener, and removes the reporting verb as an anchor. It filters grammatical roles in the learned graph. It supplies no continuations or endings. Those constraints are manually specified, not discovered grammar. PastForms reverses a reviewed verb link only with a unique base and at least two agreeing source votes in a strict majority. Two complete tactile examples with distinct people and objects provided the votes. These are demonstrations from one author, not independent human confirmations. Forms load into a disposable process for the test.

On each bank, with no lessons or one, the stricter focused search put a matching question first in 24/24 present and 0/24 past cases. With both lessons, it produced first matches for 24/24 present, 12/12 simple past and 0/12 past progressive. Just three distinct top wordings. Confirmed reports and out-of-scope requests had no search results. Empty histories, another speaker and withdrawals each produced identical question lists. That invariance is a limitation. An explicit withdrawal may call for restraint. No attempt was made to send or train on these candidates.

**Reproduce**

Release frozen_chat with experimental-presence. Run tools/check_question_links.py BINARY BANK ENGINE. Run tools/check_recall_questions.py BINARY BANK ENGINE in four conditions (plain, --school, --frame, --frame --school), then --focus --verify-focus with no lessons, --one and --school separately. Each condition includes 384 checks on 48 related prompts. The original rank comparison examines the stricter question search. The short direct matcher can miss paraphrases. No copying, consent, emotional fit or real resolution claim. Next distinguish an unknown report from a withdrawn one and measure whether a later statement supplies the missing observation.

**Follow-up failures**

tools/check_recall_followup.py BINARY BANK ENGINE runs 120 histories per bank with two read-only checks each. It checks record presence only. A later first-person statement stopped the candidate search in 36/36 full and 33/36 small cases across initially empty, other-speaker and reinstatement histories. This does not prove the record was correct or that the question would elicit an answer. No proposed question was sent. Both banks still proposed questions after an explicit refusal in 12/12 cases. The full bank retained 12/12 records when the user explicitly withdrew their report after a recall question. The intervening recall broke the turn adjacency test. Bare “that” after a question has uncertain scope, so evaluate that separately. Preserve unrelated objects and require actual evidence before reinstating a withdrawn claim. Track on #89.

81 release Rust tests and strict Clippy passed. Dashboard #118 passed 16 browser views. No experimental behavior shipped.

### 29 Dec · #68 and #107 · Can the learned voice ask about a missing report?

On both test system frozen banks, inspected whole lists of candidate questions in memory only. The shadow search uses the reporting verb and state verb in the recognized request, the existing question edges, and either local or longer-range evidence. No invented transitions or changes to scores, training or chat. The search uses neutral affect and no earlier context. This tests availability only.

Each bank ran 384 cases. The 48 valid request forms each had four histories (empty, confirmed, other speaker and withdrawn), plus four ineligible variants each. Confirmed reports and ineligible requests produced no clarification search. The other histories yielded identical lists per request. Bank snapshots were unchanged. These are variations on one question family.

The local search returned candidates for all 48 forms on each bank. It confused the reporting verb with a noun and asked about a report. The stricter search returned candidates on 48 large-bank and 42 small-bank forms. Its most frequent first question asked about the current feeling (18/48 on each). Checking all candidates for how + auxiliary + you + matching verb in order, both modes on both banks yielded 12/24 present and 0/24 past. The stricter mode's 12 present matches used the same wording. This check can accept unrelated additions and miss paraphrases. It does not verify conversational fit.

The search allows the exact anchors and small words. An inflected verb in a report can require a different form after an auxiliary. Test reviewed, unambiguous form links and reassess the graph before changing ranking. No new production behavior. Reproduce with tools/check_recall_questions.py BINARY BANK ENGINE using release frozen_chat with experimental-presence. Strict Clippy passed.
### 29 Dec · #107 · Reset the reference after an intervening sentence

Offline development only. The stale nervous report persisted because the reader did not recognize a negative judgment on the speaker's report to the left of a colon. The experimental reader now checks the owner, polarity, target and immediately preceding sentence. It carries one adjacency bit across user turns. The judgment grammar is hand-specified. No new reply wording or saved utterance.

- The previous reader missed all 192 replacements and 96 withdrawals or replacements by someone else's state in the first 456 contrasts. The first repair fixed those and lost 36 valid reports after a topic change. The final revision passed all 852 expanded checks, including 432 intervening-topic cases, 48 questions and 84 controls. Those are generated permutations across 12 predicates. The separate 1,926 development suite still missed 75 with no incorrect records.
- Replayed both previously seen sets through the learned voice. On source_scope_fresh the count rose from 11 to 12 matching final answers out of 18. There were three missing records and three correct records without a matching draft. Two disputed denials remain flagged and eight attributions were outside the matcher. On source_revisions_blind 11 of 18 matched, two records were missing, five correct records had no matching draft and 13 other attributions were unscored.
- Across the 72 conversations, every one of 39 finals without a record contained “tough” and zero asked questions. No matching answer was observed losing in ranking when the reader was correct. The matcher covers specific surface forms only. These repeated question forms cannot establish open-ended transfer. Next inspect learned clarification candidates in isolation.

Run tools/check_source_judgments.py BINARY BANK ENGINE --strict, tools/check_source_suite.py with the same arguments and tools/check_source_conversations.py BINARY BANK ENGINE separately with --fresh and --revisions. Release frozen_chat with experimental-presence, unchanged bank.

The exact replay answered “You said you were worried.” Its earlier reply was still a confused apology. The paired suite remained at 108/120 with 12 radio misses. Release Rust tests passed 59 memory, 2 direction, 15 presence and 4 state scope checks, plus strict Clippy. Correction to the previous report, its memory breakdown was also 48 + 6 + 5 = 59.

## 29 Dec · #107 · Test revisions on new conversations before trusting development gains

Offline only, frozen test system bank. E is the 17f0164 reader. F adds experiencer, object and source checks before accepting a report. G also considers temporal modifiers, separates a withdrawal from a following assertion and handles qualifications on the object. These are manually specified grammar rules, not learned grammar. The existing learned voice supplies all answers. No training on the probes.

- On the 120 development contrasts, E passed 60 paired decisions. F and G passed 108. Both withheld all 120 unsupported controls while missing 12 direct reports. The 1,926 development cases still had 75 misses and no incorrect records. This evaluates the reader only.
- The first independent set (tools/source_revisions_blind.py, 36 conversations, 79 input turns) was unseen by F. E and F produced identical final results, 8 matching answers out of 18 required, 4 flagged claims and 23 replies containing “tough”. After reviewing errors this became development data. G matched 11 of 18 with zero recognized wrong claims, but 24 replies used “tough”. Missing or generic answers remain failures.
- The second independent set (tools/source_scope_fresh.py, 36 conversations, 76 input turns) was unseen by G. E matched 10 final answers and G matched 11 of 18. The sole improvement came from the initial time modifier Yesterday. G retrieved 14 correct records, missed 3 and chose the wrong predicate once. On the 18 controls it withheld 16 records. Both versions had 3 flagged claims and 8 other attributions outside the narrow final-answer matcher. Replies containing “tough” fell from 23 to 22. No final exact input echoes. Earlier turns, partial copying and semantic fitness remain unscored.
- One stale claim is clear. The correction from nervous to worried was missed. The other two flagged answers repeated explicit negative statements where the author expected no report. Retain those labels and report the ambiguity. A denial may be supported even if the positive feeling remains unknown. Do not erase a denial to improve an evaluation score.

Reproduce with the release frozen_chat example and experimental-presence. Run tools/check_source_suite.py BINARY BANK ENGINE --strict and tools/check_source_contrasts.py BINARY BANK ENGINE. Run tools/check_source_conversations.py BINARY BANK ENGINE with --revisions and --fresh separately. Both sets use the same canonical recall question. These are authored evaluation histories with unconstrained replies. The direct-claim matcher does not recognize generic claims such as “You said that you did.” Do not promote. Next separate no evidence from no usable draft, measure unsupported fallback claims and inspect clarification candidates without assigning facts to generated words.

Release checks passed 59 memory tests, 2 direction tests, 15 presence tests and 4 state scope tests. Strict Clippy passed for the experimental tests and frozen_chat example.

### 29 Dec · #107 · Who owns a report, and can the voice use it?

test system offline, frozen 44,531-word bank. Same final 30 authored conversations (64 input turns, SHA-256 098bb03e1200c1d7fde43b318a91a96e6e020b759fc54050957e28dd4f3c773b for tools/source_conversations.py) on three builds. Inputs were tests only. No prescribed replies. Scope E (17f0164) separates quotations and clauses, uses a second lexical reading for joined punctuation and leaves the original VADUGWI trace intact.

| Build | Correct personal records / 25 | Wrong | Missing | Matching final replies / 25 |
| --- | ---: | ---: | ---: | ---: |
| C | 1 | 1 | 23 | 1 |
| D | 17 | 2 | 6 | 13 |
| E | 20 | 0 | 5 | 16 |

E withheld records on five controls. Four correct records had no matching draft. All 14 other replies including controls used “tough”. No exact final input echoes detected. This checks final recall only. Earlier emotional fit, relevance and unsupported generic claims still fail.

Development checks (tools/check_source_suite.py --strict) on E covered 1,926 cases with 966 matching reports, 885 correct abstentions, 75 missing and zero incorrect bindings. Strict mode permits misses. These include cases used to revise the reader. Release test groups passed 47 + 6 + 5 + 2 + 15 + 4 and strict Clippy passed.

Fresh contrasts after freezing E (tools/check_source_contrasts.py) exposed a serious regression risk. Across 120 paired comparisons only 60 passed both sides. Direct reports scored 108/120. Controls had 72 correct abstentions and 48 false bindings, 12 each for retraction, later screenplay attribution, later doubt and repeating another person's words. This measures memory before speech. Keep the reader offline. Next test source updates across turns, suppression of unsupported claims when evidence is missing, and unseen speaker changes without prompt exceptions.

### 29 Dec · #89 and #83 · Speaker memory inside a paragraph

In a spontaneous seven-turn test system exchange I described a camera tint problem, then corrected Clanker about my state and a family member’s. The original trial missed the request and failed all three state questions, even after the correction. The reader skipped a full paragraph when it ended in a question, checked only the last token for a predicate, and rejected the Peace class even with prior predicate evidence.

The experimental preference branch now inspects statements in order and preserves the complete turn number and VADUGWI. A contrast needs a separate subject and predicate on its right. An alternative verb reading can draw on the learned kind counts inside a long noun phrase. A Peace reading must have both ordinary state evidence and independent end-of-statement evidence after a feeling verb. The role gate does not assign feelings to other speakers. The revised trial identified the correction on turn six and produced a supported restatement on turn seven using ordinary learned transitions. The earlier technical question, event-specific question and uncorrected follow-up still failed. No new training in that conversation.

test system on the frozen 44,531-word bank. Use check_report_clauses.py with the frozen_chat release binary, bank and engine root. The 480 development cases started at 282 correct, 174 missing and 24 stale. The first clause revision reached 436 correct with 44 missing. The complete development run reached 480. With --challenge a distinct set first got 84 of 144, falsely attributing 60 quotations, imagined reports and corrections. Those became development examples for conservative discourse guards. The revised reader matched 144. Neither suite now measures generalization. These tests evaluate the evidence chosen, not reply quality.

An independent --transfer set exposed 40 false attributions, 30 missing records and 86 correct results out of 156. Narration, book excerpts, speaker change and denial each contributed ten wrong answers. An unrelated quotation can also suppress a true report in the same turn. The code still uses a single latest state per participant and no link to a specific past event. See #107. No deployment. Prior suites still passed 352 revision probes and returned 300 matches, 48 missing and zero wrong on the 348 older transfer probes.

Before the final discourse guards, check_report_turns.py compared 48 new four-turn histories in each of two conditions. Replies were unrestricted on every turn. No supplementary lessons. First three replies matched between conditions. 44/48 final questions had correct speaker, polarity and turn evidence. Only 24 pools contained an aligned draft. Final aligned answers rose from 0 to 24 including 12 corrections and 10 denials. No exact final reply matched its own input history. This does not check training-set overlap. All 24 failures fell back to a variation of "really tough", including positive states. Four had no record, all for the same predicate. Twenty had the right evidence but no matching wording. More ranking changes alone cannot recover them.

tools/report_turn_overlap.py scanned the final answers inside individual comparison turns and paragraphs from fifteen books. Of 24 aligned answers, 12 distinct normalized forms, zero contiguous matches. Of 24 other answers, three normalized forms, twelve contiguous matches. All 24 contained "tough". This does not establish novelty across the full training history. The Rust release suites passed 46 memory units, 6 recall, 5 storage, 2 direction including sentence storage, 15 presence, 4 state scope and strict frozen_chat Clippy.
## Learned paths can change the meaning of a report · 29 Dec

On the test system tools/check_report_paths.py ran frozen_chat in read-only mode. The shadow search follows attested statement transitions and checks for a listener mention, a speech verb, explicit negation when requested and a final predicate with a learned stop. No eligible path is treated as a verified reply. The grammar checks are insufficient to resolve who felt what or when. Of 24 signed inputs (12 predicates), 22 had a report and 20 had a path. The two query forms gave the same outputs in all 24 pairs. All 48 other-person and inference controls returned none.

The strongest path for the happy report preserved its owner and polarity. Its four neighboring word pairs had counts 568, 142, 3025 and 46. This cannot establish novelty. The negated version changed the time to a conditional future. The glad report reversed who experienced it. Other paths added intensity, included fragments or treated an instruction as a report. These findings rule out trusting this search or merely giving its results more weight. Recheck the completed structure against the source roles, time and modifiers before candidate admission. The 44 memory tests and all-feature Clippy passed after moving the search before the test module.
## A state can be recalled without reaching the answer · 29 Dec

See docs/lambek-vadugwi.md for the paired V8 scope experiment and tools/check_scope_bridge.py for the 400 paired inputs and 24 three-turn conversations. The changed listener reading had no effect on draft scores. The ordinary direction and session suites passed 16 tests including the sentence storage check on the test system.

The next isolated experiment keeps a single chat-local predicate, explicit negation bit, source turn and speaker VADUGWI. The direct request must identify the reporter and the experiencer as the participant. No causal association follows from an intervening topic. With --reports an affirmative recalled predicate has the same word weight as a direct prompt cue. A denial cannot be represented by that unsigned weight, so it receives no new boost. The opt-in path is limited to a small supplied grammar and frozen word statistics. It can miss indirect corrections, embedded reports and uncertain language. It does not preserve a timeline of earlier states.

test system, tools/check_report_recall.py with frozen_chat and the 32,510-word development bank. All 288 constructed cases matched expected retrieval or abstention, including the 37-turn delay. These families were developed with the rules. Of 84 final questions with replies generated, 42 had an affirmative cue. Three draft lists changed, zero winners changed. Only one list contained the reported word in either arm. That draft attributed gladness to Clanker rather than recalling the speaker's report. All 42 controls (denials and unrelated requests) kept the same drafts and winners. The three bank files were byte-identical. Fifteen presence tests, two scope integration tests and all-feature workspace Clippy passed. A matching word is insufficient. The next search must preserve experiencer, polarity and report status in the wording itself.

## Source doubt and the missing question · 29 Dec

test system development trial for #89 on draft #82. A chat-local revision links the report turn, speaker doubt and fresh evidence without storing text. The question diagnostic now distinguishes conflict, withdrawal and unresolved doubt. The grammar covers a first-person uncertainty predicate referring to a single immediately preceding report. Another intervening question clears that focus. A first test accidentally asked a question before expressing doubt and failed. Separate tests now cover both sequences.

On the original 240 questions, 16 reviewed verb contrasts plus this scope rule produced 72 correct name selections of 112 answerable under the offline preference, with zero unsupported name selections (previously 8). Default selection still chose no projected names. Passive and reworded requests remain uncovered. This replay preceded the additional quotation and denial safeguards.

On the final build, tools/check_doubt.py ran 96 histories with frozen weights, six actor pairs in both orders across eight conditions. 84 matched both eligible names and gap status, 42/48 complete pairs. All 12 modal self-corrections retained stale support. Of 36 recognized conflicts or doubts, zero produced a complete interrogative draft containing a question word and an action or object anchor. No winner ended in a question mark, repeated a whole turn verbatim or answered with only the correct name. These checks cannot establish semantic correctness or rule out partial copying. Both feature configurations passed 15 presence tests and workspace all-feature Clippy passed. No live scoring or training change.

Next measure transfer to unfamiliar uncertainty predicates and question forms without adding sentence triggers. Compare the generator's candidate coverage before changing any rank weights. Multiple-source dependencies and the locked evaluation remain open.

## Source-bound irregular denials · first controlled change

Jerry's supplied *Deterministic Non-Neural Architectures for Multi-Turn Conversational Question Answering* motivates separating role support from surface preference. This trial addresses only part of T4 and T6. The mappings are taught explicitly. No claim that its full proposed architecture or reported benchmarks have been reproduced.

On the test system, tools/check_support_transfer.py --school installs 16 reviewed synthetic contrasts for eight irregular verbs before opening fresh chats. The experimental memory holds single-word links with source IDs, allows replacement by the same source and requires two supports and a strict majority. The control and treatment then freeze learning through all scored histories. A separate offline scorer uses 16 positive preferences and the real draft terms. No production effect.

Across the same 240 questions, unchanged at 72 correct selections of 112 answerable questions. Unsupported selections fell from 16 to 8. All eight irregular withdrawals cleared and all eight unrelated-object controls retained the right name. All eight subsequent-doubt cases still projected unsupported actors. The original ranking selected no projected actors. This is transfer to new actors and objects for taught verb pairs. No verb holdout, acquired tense model, unsupervised learning, or spontaneous sentence benefit demonstrated. No live tuning. Both feature configurations passed 12 presence tests and all-feature Clippy passed.

## Ranking risk after 16 positive lessons · offline

tools/check_support_transfer.py evaluates one scalar preference on real frozen draft scores after hearing context with replies off, then composing for each last question. Sixteen positive synthetic preferences fitted a boost for a single projected name. This is a one-sided preference experiment with no negative instruction. The learner does not discover grammar or learn the reports. In 240 evaluation prompts, 112 requested a known actor. The original, inverted and single random-label controls selected no projected name. The taught preference selected 72 correct names and 16 unsupported names. Eight were irregular withdrawals and eight were later doubt. The boost effectively selected every proposed name. Many probes reuse development constructions. This cannot demonstrate robust transfer. Ranking remains offline. Next compare verb form lessons under conflicting evidence, and teach uncertainty from context before promoting a result.

## Which part of time did Lambek cover?

Rechecked Jerry's copy of Joachim Lambek, [The Mathematics of Sentence Structure](https://doi.org/10.1080/00029890.1958.11989160), American Mathematical Monthly 65(3), 154–170 (1958). Section 3 on pp. 157–158 uses verb forms to discuss agreement. On p. 158 he identifies infinitives and two participle forms as requiring further types and leaves that analysis outside the paper. Section 5 on p. 160 gives a time modifier both s/s and s\s depending on placement. The same section considers multiple assignments before choosing a complete analysis. This is a syntactic constraint. It does not calculate time, aspect, evidential status or likelihood.

The first role index missed that distinction. The new lab treats today and yesterday as explicit lexical entries for either-side modification and preserves a report's actor, action, object, relative time word and source turn. No calendar conversion. A query with a specified time cannot silently substitute an undated report. Without a time, competing actors stay unresolved. This is a restricted application over a simple clause, not the full calculus or learned tense. The forecast code in #65 is separately supervised.

test system tested 48 paired histories across six actions, both modifier positions, comma presence, reversed time assignments, distractions, ambiguous undated lookups and scope of corrections. Both feature configurations passed all 11 presence tests. Clippy passed all features and targets. These systematic variants establish invariants on this construction only.

- [ ] Learn modifier types from complete contrastive examples and test on unseen wording and actions without using a target-specific expansion.
- [ ] Keep event time, reference time, report time, polarity, completion and speaker commitment distinct. Test changes across day boundaries.
- [ ] Keep multiple auxiliary readings when a participle can describe a state or a completed action. A suppressed possibility cannot recover through ranking. Keep anticipated failure conditional, separate from an observed failed attempt.
- [ ] Evaluate factual precision and spoken outcomes separately. Keep plans, negation, passive reports, quotations and conditionals out of confirmed events unless explicitly grounded.

## Time modifier rerun · 192 prompts on the test system

Leading yesterday went from 0/16 to 16/16 retrieved. Direct, delayed and corrected actors remained 16/16 each. All 64 projected names still lost under normal scoring. Passive and paraphrased cases stayed 0/16 each. No unique projection in the six unresolved control groups (96 prompts). These are repeated construction families, not independent evidence of English fluency.

## What reached the drafts and why it lost · offline · #82

Opt-in role recall keeps an active index for four intervening turns and a second index for older evidence. Looking up an older report restores attention without refreshing the reported turn. Keys are action and object. Values are actor words with original turn numbers. Only direct user reports can supply them. Multiple competing actors prevent a single projection. The shared parser supplies word classes. A separate discrepancy check compares a current attribution with an explicitly initialized self value. It cannot establish a general fact or tell a user they are wrong.

In 80 frozen conversations per arm, 32 paired role questions had zero target candidates until indexing was enabled. Adding a bare name while bypassing normal terms appeared to win 28/32 on both development and mixed copies. Discard that result. With standard scoring including agreement and a zero sequence proposal score, all 32 draft pools contained the answer and none selected it. Prose alone had no competing drafts and selected all 32. A name lookup is not a composed sentence.

The 192-case challenge in tools/check_role_receipts.py used eight new action families in both directions, 12 conditions, hearing context with speech disabled and scoring only the last question. On the baseline bank all 32 direct and delayed projections lost. Average winner advantage from the weakest word join was 3.297, draft agreement .658, answer association .466 and proposal score .136. The first version wrongly projected all 16 withdrawn actors and all 16 replaced actors. After adding explicit regular past denial and a conservative replacement construction, reruns cleared 16/16 withdrawn actors and retrieved 16/16 replacements. These are development results on the same patterns. Conflicting actors, denials, future plans, indirect reports and unrelated objects each yielded no unique projection in 16/16. Leading time modifiers, passive voice and reworded questions still failed in 16/16 each.

Ten integration tests passed with and without deliberation including 101-turn gaps, privacy, corrections and conflict controls. Clippy passed across workspace features and targets. Outstanding risks include irregular morphology, accidental interpretation of a discourse marker as a correction, unsupported scopes, omitted arguments and identity resolution. Do not activate in production. Measure these before any weighting change. The site reports the first failure via #88.

## First reviewed three-source comparison · offline · f376418 in #82

Three distinct owner-library EPUBs matched the read-only inventory by file hash. Sampled plain, intact paragraphs across each spine, avoiding inline markup, quotes, headings and chapter boundaries. Inspected 54 screened paragraphs. Held 17 whole groups including a fluent sentence fragment that passed the automated check. Admitted 16 + 15 + 6 paragraphs (20 + 21 + 10 sentences, 746 words). Private manifest records file hash, spine position, paragraph position and normalized hash. No text in Git. This is a small supervised pilot, not a whole-book import or an exhaustive duplicate audit against the historic bank.

test system ran teach --reviewed on a disposable development copy and an empty mind, with an equally settled development control. No chat pairs were manufactured. After reopening, control vocabulary 32,510, mixed 32,537, prose alone 346. The mixed bank added one, two and zero ties respectively in the three reported counters. The 80 fresh conversations per condition (228 turns each) disable word-link and listener training, keep discourse context and verify unchanged weight files. Of 228 outputs, zero changed in the mixed condition. 24 slot and 12 correction questions succeeded even on prose alone via existing fixed fills. Exclude these from spontaneous scores. Neither mixed nor base had the expected actor in a single draft for 32 paired role probes. Prose alone spoke only 36 times. Zero five-token overlaps with the admitted sample. This does not cover historic sources or shorter copying. Terminal marks occurred on incomplete responses, and the bereavement response was inappropriate.

Run tools/check_frozen_books.py with the private comparison directory, temporary reviewed passage directory, frozen_chat binary (experimental-presence) and V8 engine path. The synthetic histories share constructions. The next tests should separate role retrieval and draft choice, vary syntax, hold out whole subject families, measure conflicts and emotional fit, and screen a larger reviewed intake. No production changes.

## Conditional forecasts with reviewed outcomes · offline · draft #82

A previous failure is an observation only when a reviewer says so. A prediction about another attempt is never an observation. Experimental presence keeps per-task transitions, distinct intervening word counts and a decaying comparison of their squared prediction errors. The stricter candidate accepts context only when its recent gain is positive. This is supervised and chat-local. It does not interpret tense, establish causation or change production replies.

The initial six-device run was a mechanics check. On a fresh set of 1,024 histories per condition, 192 transitions each, score the last 96 in two halves, using whole histories as the independent units. Ten simulated conditions share seed indices. Intervals below are approximate normal paired margins with Bonferroni adjustment for 40 comparisons. Negative favors the strict candidate over predicting from the last result alone. First scored half Brier differences follow.

|Condition|Difference|± margin|
|---|---:|---:|
|Helpful|−.01578|.00263|
|Harmful|−.01696|.00273|
|Rare|−.00097|.00036|
|Weak|+.00018|.00015|
|Random|+.00020|.00012|
|Shuffled|+.00018|.00012|
|Reversal|+.00160|.00076|
|Distractors|−.00278|.00093|
|New label|−.01029|.00218|
|Alternating|−.00258|.00068|

After reversal the second half improves by .00386 ± .00117. Against the softer mixer, strict reduces early reversal loss by .00391 ± .00052 but sacrifices .00468 ± .00044 in the stable helpful case. This fails a broad no-regression gate. New labels can recur during scoring, so that row measures relearning. These numerical experiments bypass parsing. They cannot establish language transfer or conversation quality.

Reproduce with `cargo test --release -p clanker-mind --lib --features experimental-presence stress_forecast -- --ignored --nocapture`. The separate attempt_trial example runs actual hearing with speech off. Integration suite passed 5/5 with and without experimental deliberation, all-feature Clippy clean.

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

### 29 Dec · #83 #87 · Can learned wording preserve an explicit report?

test system, frozen books84/base.words, experimental-presence frozen_chat, no persistence or replies. Run tools/check_report_paths.py with the binary, weights and engine directory, then with --backoff. Repeat both with --extra. The first set has 12 predicates and the second adds 36 selected before that run. Test each positive and denied, two recall forms and two unrelated questions per report. These are constructed development cases, not independent ratings or sealed evaluation.

For each complete candidate check reporter, experiencer, predicate, polarity and backshift. Reject additions including intensity and predictions. Both searches use learned statement counts with question counts removed. The second interpolates the last word and period using the existing JOIN_DOUBT prior, requiring adjacent statement evidence for both. A narrow grammar checks completed drafts. It cannot validate free conversation, recognize all faithful paraphrases or establish novelty.

| Set | Report found | Strict drafts passing / considered | Strict cases with a pass | Interpolated cases with a pass | Denials with a pass, before → after |
| --- | ---: | ---: | ---: | ---: | ---: |
| Initial 24 | 22 | 1 / 230 | 1 | 9 | 0 → 5 |
| Additional 72 | 40 | 3 / 477 | 3 | 19 | 1 → 9 |

Both arms agreed across question variants for all 96 and abstained on all 192 controls. Interpolation exposed 31 checked drafts across 28 reports. Wording is repetitive. 34 reports never bound and 34 bound without a passing draft. A denial of happiness previously became a forecast, while the new path preserved it. Next separate missing evidence from search pruning and measure winner selection on longer histories with corrections. No ranking, production or learning changes. The test system passed 49 memory unit and 9 integration tests with all features plus strict workspace Clippy.

### 29 Dec · #83 · Locate the missing report transitions

Run tools/check_report_edges.py with the experimental-presence frozen_chat binary, one isolated weights path and the engine root. test system, 96 constructed reports per store. The base and mixed copies each passed 28. Of 34 reports that failed to bind, 12 lacked the emotional class alone, 18 lacked qualifying predicate evidence alone and 4 missed both. All 34 remaining failures lacked a statement transition into the predicate from any carrier accepted for that polarity by the current grammar. These cases cannot be fixed by simply searching longer within that grammar. The 37-paragraph prose-only trial bound none. Small book additions did not change these totals. This diagnosis is relative to a narrow reader and grammar. It does not establish that evidence for other constructions is missing. Frozen stores unchanged. Next compare complete third-person lessons with untrained words, wrong-participant controls and corrected histories after restart.

### 29 Dec · #83 #87 · Schooling through rest and restart

Run tools/check_report_school.py with the experimental-presence frozen_chat binary, books84/base.words and the engine root, then repeat with --reinforce. Build teach beside frozen_chat. Each run creates two disposable copies. Only third-person statements enter teaching. No participant chat, recall question, generated report or log entry is used as a lesson. The same 48 words change experimental condition across copies. Test both polarities. Each bank receives half the words.

test system, 72 distinct sentences per copy, one occurrence of each tested transition. Both copies stayed at 28/96 matching drafts after rest and restart. With 144 sentences per copy, the additional observations used different subjects to reinforce the same final transitions. Trained cases improved from 10/48 to 36/48 and 18/48 to 44/48 respectively. Combining the trained half of each copy gives 80/96. Combining their untaught halves gives 28/96. All 34 prior incoming-edge misses and 18 predicate-evidence misses recovered. Four previously missing both classification and evidence gained evidence alone. A classification mismatch remained for 16 signed reports.

Each of the four restarts also ran 672 constructed histories. After topic changes, reversed polarity and another person's state, each bank retained its own direct result for all 96 inputs per condition. Each bank abstained in 384 controls for wrong role, third person, uncertainty and resets. These are repeated structural probes, not independent measurements of open dialogue. One observation of an otherwise absent transition cannot survive Voice::fade(2). A separate fixture initially lost the prefix from a single clause too. It now supplies a second different sentence containing that transition. The negative control confirms singleton transitions disappear after rest. The 15 presence and three scope tests passed in release, together with strict all-feature workspace Clippy.

### 29 Dec · #83 · Reachable reports still lose to filler

On the test system run tools/check_report_competition.py, tools/check_report_dialogue.py and tools/check_report_margins.py with the same arguments as the school test. The --compete-reports switch adds checked report paths only for explicitly enabled frozen experimental chats. The usual reader and scoring components evaluate them, with fit estimated from conditional versus unconditional likelihood. No extra rank bonus. On the 288 frozen comparisons, 56 histories had a checked draft, zero won, and six winners changed via the altered draft pool. The 96 wrong-role and 136 unavailable cases were unchanged. Across 28 direct misses the largest signed mean advantages were holds +0.5261 and agrees +0.4544. In a separate restarted copy after 288 third-person statements, 32 fixed four-turn histories let Clanker compose all replies. A checked draft appeared in 26, won in zero, and changed seven winners. Only three distinct final responses. None matched a current input or school example exactly. This does not exclude matches elsewhere. Next test evidence eligibility with stale-report and correction controls. No live experimental ranking.

### 29 Dec · #97 · Shared word inventory and late evidence

Run the word_inventory example with experimental-presence on a protected, temporary offline copy of the settled and fresh stores. It prints aggregate counts only. The test copy was removed after reading. Combined shared web, 44,540 words and 1,616,787 links. No invalid sums across the seven coordinates, ID mismatches, empty tokens, zero counts, reversed links or links exceeding their endpoint counts. The 1,051 missing classes/phases, 16,668 missing grammatical roles, 40,780 neutral-only classifications and 11,318 single observations overlap. Of 62,751 class keys, 19,167 non-function keys had no matching web ID. These checks do not prove correctness of labels, individual records or voice counts.

A six-turn real-engine test with chat example learning excluded measured bicycle valence 207 → 148 → 102 → 120 → 103 → 116. All seven stored means matched after each reopen. Separate injected-coordinate tests check word and pair averages through 32 reopens and four settlements. The default web reads only the first 24 content tokens before deduplication. The experimental-long-web feature counts all distinct content words once, pairs only within 24 positions once per observation and links the previous tail to the current opening. The first version lost associations after settlement because fresh deltas lacked previous endpoint IDs. Restoring endpoint interning passed the existing 1,500-turn equivalence test. The test system passed 62 memory tests with all features, including 80 length/repetition combinations against a distance oracle and 2,500 cross-boundary checks. Still needs latency, storage and ranking trials. No historical reconstruction or deployment.

### 29 Dec · #83 · Evidence before fluency, frozen trial only

Run tools/check_report_dialogue.py with --prefer-reports after the usual three arguments. Same 32 four-turn probes and training conditions as the previous comparison. The ranking first tests whether a draft preserves the explicit self-report, then uses ordinary worth within each group. Available in 26, selected in 26 including 13 denials, no exact copies of the current inputs or lessons. Six lacked matching paths. This is a narrow eligibility rule and says nothing about the quality of intermediate turns or unsupported questions.

Run tools/check_report_revisions.py without then with --prefer-reports. Baseline missed 48 of 64 replacements and 128 of 144 withdrawals. All 352 development cases passed after revision. A separate tools/check_report_transfer.py set of 348 probes found 72 wrong and 48 missing lookups in the first revised reader. After using those examples for development, the new reader had 0 wrong and 48 missing on that set. It still abstains for two detached opening forms and two question forms. These are no longer independent tests. Do not promote without fresh conversation tests and evidence for scope outside adjacent corrections. The test system passed 15 presence and 4 state scope tests plus strict workspace Clippy. The ranking trial preceded the second reader revision.

### 29 Dec · #84 · Reviewed reading and recall on the test system

Private intake screened 136 distinct EPUB paths and 103 distinct eligible prose streams. From 1,191 topical candidates review retained 85 complete paragraphs across 34 source files, 239 sentences. No approved "spicy" passage. The experiment cannot establish transfer for that word. Source hashes separate five folds. Editions and related works can still overlap. Only the held-out scoring code masks words.

Run context_intake.py on the private library stream, review paragraph indices, then split_context_review.py. Run book_gates with experimental-presence on each fold, both blank and from identical 32,510-word copies, and aggregate with report_book_gates.py. Among 2,647 probes and 2,595 matched controls, blank after cleanup gave 8 hits and 7 controls at eight sightings, 16 and 14 at two. Before cleanup three sightings gave 20 and 4. These exploratory comparisons share paragraphs. Seeded at eight sightings, known targets rose from 2,411 to 2,437. Top-eight hits before, immediately after and after cleanup were 10, 7 and 10. No demonstrated transfer.

book_intervals crossed three cleanup intervals with both batch orders and continuous versus reopened stores. All six restart pairs matched byte for byte. Cleanup after each batch retained 94 topic links and 73 voice links versus 223 and 119 after all five. All schedules retained 1,470 words. Normal teaching already cleans once per invocation. Repeated small invocations can shed useful evidence. Keep defaults and production bank unchanged. Release suites passed 46 + 6 + 5 memory checks and 15 + 4 presence and scope checks. Strict Clippy passed for the examples.
