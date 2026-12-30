//! Synthetic evaluation only. One fresh chat per group. No persistence.
#[cfg(not(feature = "experimental-presence"))]
fn main() {
    eprintln!("enable experimental-presence");
}
#[cfg(feature = "experimental-presence")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use clanker_mind::{Disposition, DreamBank, EngineProcess, Mind};
    use std::io::{self, BufRead};
    let args: Vec<_> = std::env::args().collect();
    let read_only = args.iter().skip(5).any(|s| s == "--read-only");
    let person = args.iter().skip(5).any(|s| s == "--person-transfer");
    if person && !(read_only && args.iter().skip(5).any(|s| s == "--reach")) {
        return Err("person transfer requires read-only path inspection".into());
    }
    let scoped = args.iter().skip(3).any(|s| s == "--scoped");
    let reader = if scoped {
        let memory = clanker_memory::MemoryStore::open(&args[1]).map_err(|e| format!("{e:?}"))?;
        eprintln!("licensed={}", memory.state_predicates().len());
        EngineProcess::start_scoped(args[2].as_ref(), &memory)?
    } else {
        EngineProcess::start(args[2].as_ref())?
    };
    let mut m = Mind::open(&args[1], reader, Disposition::HALF_FULL, false)
        .map_err(|e| format!("{e:?}"))?;
    let bank = DreamBank::default();
    let mut attributes = clanker_memory::Attributes::default();
    let lessons = std::env::var_os("CLANKER_ATTRIBUTE_LESSONS");
    let school = std::env::var_os("CLANKER_ATTRIBUTE_SCHOOL");
    if lessons.is_some() && school.is_some() {
        return Err("choose a school or raw lessons".into());
    }
    if let Some(path) = &school {
        attributes = clanker_memory::AttributeSchool::load(std::path::Path::new(path))?
            .snapshot()
            .clone();
    }
    if let Some(path) = &lessons {
        for (i, line) in std::fs::read_to_string(path)?.lines().enumerate() {
            let (a, b) = line.split_once('\t').ok_or("missing contrast")?;
            if !attributes.contrast(i as u64, a, b) {
                return Err("invalid attribute lesson".into());
            }
        }
    }
    let mut forms = clanker_memory::PastForms::default();
    if let Some(path) = std::env::var_os("CLANKER_REVIEWED_FORMS") {
        for (i, line) in std::fs::read_to_string(path)?.lines().enumerate() {
            let (emphatic, simple) = line.split_once('\t').ok_or("invalid school contrast")?;
            if !forms.contrast(i as u64, emphatic, simple) {
                return Err(format!("invalid contrast {}", i + 1).into());
            }
        }
    }
    let work = if args.get(4).is_some_and(|s| s == "depth") {
        if cfg!(feature = "experimental-deliberation") {
            return Err("compare depths with the same ordinary search".into());
        }
        Some(args.get(5).ok_or("missing work budget")?.parse::<usize>()?)
    } else {
        None
    };
    let meaning_trace = args.iter().any(|s| s == "--meaning-trace");
    let review = args.iter().any(|s| s == "--review-terms");
    if args.iter().any(|s| s == "--ordinary-reports")
        && (!review || args.get(4).is_some_and(|s| s == "volatile-baseline"))
    {
        return Err("ordinary reports require a frozen role trial".into());
    }
    let naming = std::env::var_os("CLANKER_NAMING_CONTRASTS")
        .map(std::fs::read_to_string)
        .transpose()?
        .unwrap_or_default();
    let events = std::env::var_os("CLANKER_EVENT_FORMS")
        .map(std::fs::read_to_string)
        .transpose()?;
    let arguments = std::env::var_os("CLANKER_ARGUMENT_FORMS")
        .map(std::fs::read_to_string)
        .transpose()?;
    let spellings = std::env::var_os("CLANKER_ACTION_SUPPORT")
        .map(std::fs::read_to_string)
        .transpose()?;
    let commitment = std::env::var_os("CLANKER_COMMITMENT_FORMS")
        .map(std::fs::read_to_string)
        .transpose()?;
    let fresh = |m: &Mind<EngineProcess>| {
        let mut chat = m.presence("fresh");
        chat.use_forms(&forms);
        if review {
            chat.track_meanings();
            if args.iter().any(|s| s == "--ground-names") {
                chat.ground_names();
            }
            if args.iter().any(|s| s == "--name-slot") {
                chat.name_slot();
            }
            if args.iter().any(|s| s == "--check-direction") {
                chat.check_name_direction();
            }
            if let Some(lessons) = &events {
                assert!(chat.event_school(lessons), "invalid event forms");
            }
            if args.iter().any(|s| s == "--check-event-target") {
                assert!(chat.check_event_target(), "event school required");
            }
            if let Some(data) = &arguments {
                assert!(
                    chat.argument_school(data, args.iter().any(|s| s == "--weight-argument")),
                    "invalid argument contrasts"
                );
            }
            if args.iter().any(|s| s == "--follow-events") {
                chat.follow_reviewed_events();
            }
            if let Some(data) = &commitment {
                assert!(chat.commitment_school(data), "invalid source contrasts");
            }
            if let Some(data) = &spellings {
                assert!(
                    chat.support_action_forms(data),
                    "invalid action support school"
                );
            }
            for (i, line) in naming.lines().enumerate() {
                let (a, b) = line.split_once('\t').expect("missing contrast");
                assert!(chat.naming_lesson(i as u64, a, b), "lesson {}", i + 1);
            }
        }
        if meaning_trace {
            chat.trace_search_work(0);
        }
        // Isolated comparison of conversation-local updates. No shared
        // writes, no school, no optional ranking or role interventions.
        if args.get(4).is_some_and(|s| s == "volatile-baseline") {
            chat.enable_roles();
            return chat;
        }
        chat.freeze_weights();
        if args.iter().any(|s| s == "--topic-binding") {
            chat.track_topics();
            if args.iter().any(|s| s == "--topic-focus") {
                chat.focus_topic();
            }
            if args.iter().any(|s| s == "--reserve-topic") {
                chat.reserve_topic();
            }
        }
        if args.iter().any(|s| s == "--answer-parts") {
            chat.compete_answers();
        }
        if args.iter().any(|arg| arg == "--answered") {
            chat.track_answers();
        }
        if lessons.is_some() || school.is_some() {
            chat.use_attributes(&attributes);
        }
        if let Some(work) = work {
            chat.trace_search_work(work);
            if args.iter().skip(6).any(|s| s == "--thread-roles") {
                chat.track_thread_roles();
            }
            if args.iter().skip(6).any(|s| s == "--visitor-subject") {
                chat.track_subject();
            }
        }
        if args.get(4).is_some_and(|s| s == "ownership") {
            chat.guard_possessions();
        }
        if args.get(4).is_some_and(|s| s == "choices") {
            chat.track_choices();
            if args.iter().any(|a| a == "--requirements") {
                chat.track_requirements();
            }
            if args.iter().skip(5).any(|f| f == "--carry-options") {
                chat.carry_choices();
            }
        }
        if args.iter().skip(5).any(|s| s == "--reports") {
            chat.enable_reports();
        }
        if args.iter().skip(5).any(|s| s == "--compete-reports") {
            chat.compete_reports();
        }
        if args.iter().skip(5).any(|s| s == "--prefer-reports") {
            chat.prefer_reports();
        }
        if args.iter().skip(5).any(|s| s == "--guard-reports") {
            chat.guard_reports();
        }
        if args.iter().any(|s| s == "--track-inquiry") {
            chat.track_inquiry();
        }
        if args.iter().any(|s| s == "--bind-events") {
            chat.bind_events();
        }
        if args.get(3).is_some_and(|s| s == "roles") {
            chat.enable_roles();
        }
        if args.iter().any(|s| s == "--ordinary-reports") {
            let forms = format!(
                "{}\n{}",
                events.as_deref().unwrap().trim(),
                spellings.as_deref().unwrap().trim()
            );
            assert!(chat.ordinary_reports(
                &forms,
                include_str!("../../../tools/ordinary_questions.tsv")
            ));
        }
        if args.iter().any(|s| s == "--report-details") {
            assert!(chat.report_details(&format!(
                "{}\n{}",
                include_str!("../../../tools/event_modifiers.tsv").trim(),
                include_str!("../../../tools/ordinary_modifiers.tsv").trim()
            )));
        }
        if args.iter().any(|s| s == "--scope-questions") {
            assert!(chat.scope_questions(include_str!("../../../tools/scope_questions.tsv")));
        }
        if args.iter().any(|s| s == "--paragraph-reports") {
            assert!(chat.paragraph_reports());
        }
        if args.iter().any(|s| s == "--observations") {
            assert!(chat.observations(
                include_str!("../../../tools/observed_actions.tsv"),
                include_str!("../../../tools/linked_locations.tsv")
            ));
        }
        if args.iter().any(|s| s == "--appraisals") {
            assert!(chat.appraisals(include_str!("../../../tools/appraisal_questions.tsv")));
        }
        chat
    };
    let mut both = clanker_memory::Subject::default();
    let mut visitor = clanker_memory::Subject::default();
    let mut chat = fresh(&m);
    let mut exchange = clanker_mind::acts::Exchange::default();
    eprintln!("settled={} ties={:?}", m.memory().len(), m.memory().ties());
    if read_only && args.get(4).is_some_and(|s| s == "topic-support") {
        println!("links {}", m.memory().talk_ties());
        for line in io::stdin().lock().lines() {
            let mut subject = clanker_memory::Subject::default();
            subject.hear(&line?);
            println!(
                "{} {}",
                subject.held().len(),
                m.memory().talk_about(&subject).len()
            );
        }
        return Ok(());
    }
    for line in io::stdin().lock().lines() {
        let text = line?;
        if read_only && args.get(4).is_some_and(|s| s == "affect-frames") {
            let mut fields = Vec::new();
            for f in m.memory().shadow_affect(&text).unwrap_or_default() {
                fields.push(format!(
                    "{} {} {} {} {} {} {} {} {}",
                    f.source,
                    f.recipient.as_deref().unwrap_or("-"),
                    f.experiencer,
                    f.predicate,
                    u8::from(f.negated),
                    u8::from(f.past),
                    f.stimulus.as_deref().unwrap_or("-"),
                    f.target.as_deref().unwrap_or("-"),
                    u8::from(f.quoted)
                ));
            }
            println!("{}", fields.join("\t"));
            continue;
        }
        if text.is_empty() {
            both = Default::default();
            visitor = Default::default();
            chat = fresh(&m);
            exchange = Default::default();
            continue;
        }
        if read_only && args.get(4).is_some_and(|s| s == "act-probe") {
            if let Some(line) = text.strip_prefix("part\t") {
                println!(
                    "{:?}",
                    exchange
                        .complete_answer(m.memory(), line)
                        .unwrap_or_default()
                );
                continue;
            }
            let (side, line) = text.split_once('\t').ok_or("missing side")?;
            let mut repeat = 0.;
            let roles = match side {
                "user" => exchange.hear(m.memory(), line),
                "mind" => {
                    exchange.said(m.memory(), line);
                    Vec::new()
                }
                "draft" => {
                    repeat = exchange.repeat(m.memory(), line);
                    Vec::new()
                }
                _ => return Err("unknown side".into()),
            };
            if args.iter().any(|a| a == "--links") {
                let links = clanker_mind::acts::links(line, &roles);
                let spans = roles
                    .iter()
                    .zip(links)
                    .map(|(r, (n, link))| {
                        (
                            r.span.start,
                            r.span.end,
                            format!("{:?}", r.function),
                            n,
                            format!("{link:?}"),
                        )
                    })
                    .collect::<Vec<_>>();
                println!("{spans:?}\t{:?}\t{repeat}", exchange.sources());
                continue;
            }
            let spans = roles
                .iter()
                .map(|r| (r.span.start, r.span.end, format!("{:?}", r.function)))
                .collect::<Vec<_>>();
            println!("{spans:?}\t{:?}\t{repeat}", exchange.sources());
            continue;
        }
        if read_only && args.get(4).is_some_and(|s| s == "action-information") {
            for word in text.split_whitespace() {
                println!(
                    "{word}\t{}",
                    m.memory().action_information(word).unwrap_or_default()
                );
            }
            continue;
        }
        if read_only && args.get(4).is_some_and(|s| s == "question-links") {
            let words = text.split_whitespace().collect::<Vec<_>>();
            println!("{:?}", m.memory().question_links(&words));
            continue;
        }
        if let Some(label) = text
            .strip_prefix("@challenge\t")
            .filter(|_| review && commitment.is_some())
        {
            eprintln!("challenge {:?}", chat.challenged_source(label));
            continue;
        }
        if let Some(command) = text.strip_prefix("@review\t").filter(|_| review) {
            let fields: Vec<_> = command.split('\t').collect();
            let [term, turn, revision, accept] = fields.as_slice() else {
                return Err("invalid offline review".into());
            };
            let recorded =
                chat.review_meaning(term, turn.parse()?, revision.parse()?, accept.parse()?);
            eprintln!("reviewed {recorded}");
            continue;
        }
        let paths = args.get(4).is_some_and(|s| s == "paths");
        let gaps = paths || args.get(4).is_some_and(|s| s == "gaps");
        let trace = args.get(4).is_some_and(|s| s == "reports")
            || gaps
            || args.get(4).is_some_and(|s| s == "trace");
        let listen = trace && text.starts_with("~ ");
        m.compose_replies(!listen && !read_only);
        let text = if listen { &text[2..] } else { &text };
        if args.iter().any(|s| s == "--argument-trace") {
            let (term, source, count) = chat
                .reviewed_argument(text)
                .or_else(|| chat.ordinary_argument(text))
                .unwrap_or_default();
            print!("{term:?}\t{source}\t{count}\t");
        }
        if args.iter().any(|s| s == "--naming-trace") {
            let (term, source, count) = chat.reviewed_name(text).unwrap_or_default();
            print!("{term:?}\t{source}\t{count}\t");
        }
        if args.iter().any(|s| s == "--topic-binding") {
            let (word, turn) = chat.prior_topic(text).unwrap_or_default();
            eprintln!("binding {word:?} {turn}");
        }
        let started = std::time::Instant::now();
        let reply = m.hear_present(&mut chat, &bank, text)?;
        if work.is_some() {
            eprintln!("turn-us {}", started.elapsed().as_micros());
            let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
            let pool: Vec<_> = reply
                .drafts
                .iter()
                .map(|d| (&d.text, d.worth(), d.contributions()))
                .collect();
            let filled = u8::from(reply.filled.is_some());
            println!("{filled}\t{said:?}\t{pool:?}");
            continue;
        }
        if args.get(4).is_some_and(|s| s == "ownership") {
            let guard = chat.ownership_guard(text);
            let allowed: Vec<_> = reply
                .drafts
                .iter()
                .map(|d| u8::from(reply.filled.is_some() || guard.permits(&d.text)))
                .collect();
            let flags = (u8::from(guard.active()), allowed);
            let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
            let pool: Vec<_> = reply
                .drafts
                .iter()
                .map(|d| (&d.text, d.worth(), d.contributions()))
                .collect();
            println!("{flags:?}\t{said:?}\t{pool:?}");
            continue;
        }
        if listen {
            if args.iter().skip(5).any(|s| s == "--edges") {
                let head = reply.heard.words.last().ok_or("missing predicate")?;
                println!(
                    "{}\t{:?}\t{:?}\t{:?}\t{:?}",
                    head.word,
                    head.class,
                    clanker_memory::boundary(text),
                    m.memory().state_evidence(&head.word),
                    m.memory().report_edges(&head.word)
                );
            }
            continue;
        }
        if args.get(4).is_some_and(|s| s == "reports") {
            if args.iter().any(|s| s == "--track-inquiry") {
                let event = chat.inquiry();
                let candidate = if event == clanker_memory::Inquiry::Open {
                    m.memory()
                        .recall_question_trial(text, true, &forms, false, true)
                        .into_iter()
                        .next()
                        .map(|(_, s)| s)
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                print!("{event:?}\t{candidate:?}\t");
            }
            if read_only && args.iter().any(|s| s == "--audit-voice") {
                println!("{}", u8::from(chat.declined_now()));
                continue;
            }
            if read_only && args.iter().any(|s| s == "--audit-gap") {
                let report = chat
                    .state_report()
                    .map(|r| (r.predicate.as_str(), u8::from(r.negated), r.turn))
                    .unwrap_or(("", 0, 0));
                println!("{report:?}\t{}", u8::from(chat.report_gap_open()));
                continue;
            }
            if args.iter().skip(5).any(|s| s == "--inspect-gaps") {
                if !read_only || !args.iter().skip(5).any(|s| s == "--prefer-reports") {
                    return Err("gap inspection requires frozen read-only report trials".into());
                }
                let known = chat.state_report().is_some();
                let inspect = |coherent| {
                    if known || !chat.report_gap_open() {
                        Vec::new()
                    } else {
                        m.memory().recall_question_trial(
                            text,
                            coherent,
                            &forms,
                            args.iter().any(|s| s == "--preserve-frame"),
                            args.iter().any(|s| s == "--focus"),
                        )
                    }
                };
                println!(
                    "{}\t{:?}\t{:?}",
                    u8::from(known),
                    inspect(false),
                    inspect(true)
                );
                continue;
            }
            if args.iter().skip(5).any(|s| s == "--reach") {
                if read_only && args.iter().skip(5).any(|s| s == "--origin") {
                    let origin = chat
                        .state_report()
                        .map(|r| (r.predicate.as_str(), u8::from(r.negated), r.turn))
                        .unwrap_or(("", 0, 0));
                    print!("{origin:?}\t");
                }
                let paths = chat
                    .state_report()
                    .map(|r| {
                        if person {
                            return m.memory().person_trial(r);
                        }
                        m.memory()
                            .report_trial(r, args.iter().skip(5).any(|a| a == "--backoff"))
                    })
                    .unwrap_or_default();
                if args.iter().skip(5).any(|s| s == "--audit") {
                    let decisions: Vec<_> = paths
                        .iter()
                        .map(|(_, text)| {
                            u8::from(chat.state_report().is_some_and(|r| r.supports_draft(text)))
                        })
                        .collect();
                    print!("{decisions:?}\t");
                }
                let support = paths
                    .first()
                    .map(|(_, t)| {
                        m.memory().sequence_counts(
                            &t.trim_end_matches('.')
                                .replace(',', "")
                                .split_whitespace()
                                .map(String::from)
                                .collect::<Vec<_>>(),
                        )
                    })
                    .unwrap_or_default();
                println!(
                    "{}\t{support:?}\t{paths:?}",
                    u8::from(chat.state_report().is_some())
                );
                continue;
            }
            let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
            let report = chat
                .state_report()
                .map(|r| (r.predicate.as_str(), u8::from(r.negated), r.turn))
                .unwrap_or(("", 0, 0));
            let pool: Vec<_> = reply.drafts.iter().map(|d| d.text.as_str()).collect();
            println!("{report:?}\t{said:?}\t{pool:?}");
            continue;
        }
        if args.get(4).is_some_and(|s| s == "topic-trial") {
            // All comparisons see exactly the same generated history. An
            // empty line advances decay without adding the mind's own words.
            let mut current = clanker_memory::Subject::default();
            current.hear(text);
            visitor.hear(text);
            both.hear(text);
            let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
            let mut pool = Vec::new();
            for draft in &reply.drafts {
                let mut copy = draft.clone();
                let scores = [&both, &visitor, &current].map(|subject| {
                    let cue = clanker_memory::Cue {
                        text,
                        earlier: None,
                        subject,
                        felt: reply.heard.felt,
                        state: reply.speaker,
                        target: reply.speaker,
                    };
                    copy.keeps = m.memory().keeps(&cue, &copy.text);
                    copy.worth()
                });
                assert_eq!(scores[0], draft.worth());
                pool.push((&draft.text, scores, draft.contributions()));
            }
            println!(
                "{said:?}\t{pool:?}\t{:?}\t{:?}\t{:?}",
                both.held(),
                visitor.held(),
                current.held()
            );
            if reply.said.is_some() {
                both.hear(said);
                visitor.hear("");
            }
            continue;
        }
        if args.get(4).is_some_and(|s| s == "answer-trial") {
            let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
            let pool = reply
                .drafts
                .iter()
                .map(|d| (&d.text, d.worth(), d.contributions()))
                .collect::<Vec<_>>();
            println!("{said:?}\t{pool:?}\t{:?}", chat.answer_sources());
            continue;
        }
        if args.get(4).is_some_and(|s| s == "choices") {
            if args.iter().any(|s| s == "--span-trace") {
                println!("{:?}", chat.choice_spans().unwrap_or_default());
                continue;
            }
            let pair = chat.choice_evidence().unwrap_or(("", "", 0));
            let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
            let pool: Vec<_> = reply
                .drafts
                .iter()
                .map(|d| (&d.text, d.worth(), d.contributions()))
                .collect();
            if args.iter().any(|a| a == "--requirements") {
                let proof = chat.choice_proof().unwrap_or_default();
                if args.iter().any(|a| a == "--nominal-search") {
                    let gaps = chat.choice_gaps();
                    let searches = chat
                        .question_targets()
                        .into_iter()
                        .map(|(target, role)| {
                            let paths = m.memory().nominal_questions(target, role, text);
                            (
                                target,
                                u8::from(role == clanker_memory::QuestionRole::Inventory),
                                paths,
                            )
                        })
                        .collect::<Vec<_>>();
                    println!("{pair:?}\t{said:?}\t{pool:?}\t{proof:?}\t{gaps:?}\t{searches:?}");
                    continue;
                }
                if args.iter().any(|a| a == "--gap-search") {
                    let gaps = chat.choice_gaps();
                    let searches = gaps
                        .iter()
                        .map(|&(head, feature, _)| {
                            let anchor = feature.split(':').next_back().unwrap_or_default();
                            let routes = m.memory().gap_question_paths([head, anchor], text, true);
                            (routes.len(), routes.into_iter().next())
                        })
                        .map(|(n, first)| (n, first.unwrap_or_default()))
                        .collect::<Vec<_>>();
                    println!("{pair:?}\t{said:?}\t{pool:?}\t{proof:?}\t{gaps:?}\t{searches:?}");
                    continue;
                }
                if args.iter().any(|a| a == "--choice-gaps") {
                    println!(
                        "{pair:?}\t{said:?}\t{pool:?}\t{proof:?}\t{:?}",
                        chat.choice_gaps()
                    );
                } else {
                    println!("{pair:?}\t{said:?}\t{pool:?}\t{proof:?}");
                }
            } else {
                println!("{pair:?}\t{said:?}\t{pool:?}");
            }
            continue;
        }
        if args.get(4).is_some_and(|s| s == "perspective") {
            let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
            let pool: Vec<_> = reply.drafts.iter().map(|d| (&d.text, d.worth())).collect();
            println!(
                "{:?}\t{:?}\t{:?}\t{said:?}\t{pool:?}",
                reply.heard.felt.to_bytes(),
                reply.landed.felt.to_bytes(),
                reply.own.to_bytes()
            );
            continue;
        }
        if gaps {
            let gap = chat.role_inquiry();
            let overlap = |text: &str| gap.as_ref().map_or(0, |i| m.question_overlap(i, text));
            let reason = gap.as_ref().map_or("-", |i| i.gap);
            let any = reply
                .drafts
                .iter()
                .map(|d| overlap(&d.text))
                .max()
                .unwrap_or(0);
            let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
            let names = chat
                .role_receipt()
                .map(|r| r.witnesses.clone())
                .unwrap_or_default();
            if paths {
                let start = std::time::Instant::now();
                let questions = chat
                    .role_receipt()
                    .map(|r| {
                        m.memory()
                            .question_paths(r, text, args.get(5).is_none_or(|s| s != "local"))
                    })
                    .unwrap_or_default();
                println!("{reason}\t{}\t{questions:?}", start.elapsed().as_micros());
                continue;
            }
            println!("{names:?}\t{reason}\t{any}\t{}\t{said:?}", overlap(said));
            continue;
        }
        if args.get(4).is_some_and(|s| s == "trace") {
            let receipt = chat.role_receipt();
            let support = receipt.map(|r| r.witnesses.clone()).unwrap_or_default();
            let terms: Vec<_> = reply
                .drafts
                .iter()
                .map(|d| (d.text.clone(), d.worth(), d.contributions().to_vec()))
                .collect();
            println!("{support:?}\t{terms:?}");
            continue;
        }
        let drafts: Vec<_> = reply.drafts.iter().map(|d| d.text.as_str()).collect();
        let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
        let filled = u8::from(reply.filled.is_some());
        if args.iter().any(|s| s == "--score-trace") {
            let parts: Vec<_> = reply
                .drafts
                .iter()
                .map(|d| (d.worth(), d.contributions()))
                .collect();
            print!("{parts:?}\t");
        }
        if meaning_trace {
            eprintln!("end-meaning-turn");
            let links: Vec<_> = reply
                .recalled
                .iter()
                .map(|r| (&r.word, &r.via, u8::from(r.theirs)))
                .collect();
            let topic: Vec<_> = reply.minded.iter().map(|(word, _)| word).collect();
            print!("{links:?}\t{topic:?}\t");
        }
        println!("{said:?}\t{drafts:?}\t{filled}");
    }
    Ok(())
}
