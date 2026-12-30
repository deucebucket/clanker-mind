//! Bind one requested argument to one reviewed event. The teaching pairs
//! contrast agent and patient questions about the same report. Retain counts
//! over grammatical features, never a question, an answer, or lesson actors.
use super::*;

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct Shape {
    asker: String,
    helpers: BTreeSet<String>,
    support_verb: Option<String>,
    progressive: bool,
}

#[derive(Default)]
pub(in super::super) struct Arguments {
    complements: BTreeMap<String, BTreeSet<String>>,
    classifiers: BTreeMap<String, BTreeSet<String>>,
    votes: BTreeMap<Shape, [BTreeSet<String>; 2]>,
    pub(in super::super) weighted: bool,
}

fn shape(
    school: &School,
    event: &Event,
    label: &str,
    question: &str,
) -> Option<(Shape, Option<String>, BTreeSet<String>)> {
    if !single_affirmative(question)
        || !question.trim_end().ends_with('?')
        || question.contains([';', ':', '(', ')', '—'])
        || question.matches(',').count() > 1
    {
        return None;
    }
    let ws = words(question);
    let mut asks = ws
        .iter()
        .enumerate()
        .filter(|(_, w)| closed(w) == Some(Part::Asker));
    let (ask, asker) = asks.next()?;
    let mut predicates = ws
        .iter()
        .enumerate()
        // A modifier of the label can share the action's stem. It must
        // still be licensed below, but cannot be the requested predicate.
        .filter(|(i, w)| {
            *i > ask && !(*i > 0 && ws[*i - 1] == label) && school.corresponds(&event.action, w)
        });
    let (verb, action) = predicates.next()?;
    if predicates.next().is_some()
        || asks.next().is_some()
        || ask >= verb
        || ws.iter().filter(|w| w.as_str() == label).count() != 1
    {
        return None;
    }
    let mut helpers = BTreeSet::new();
    let mut support_verb = None;
    let mut classifier = None;
    let mut complements = BTreeSet::new();
    for (i, w) in ws.iter().enumerate() {
        if i == ask || i == verb || w == label {
            continue;
        }
        match closed(w) {
            Some(Part::Helper) if i > ask && i < verb => {
                if !helpers.insert(w.clone()) {
                    return None;
                }
            }
            Some(Part::Link | Part::Marker) if i < ask || i > verb => {}
            Some(Part::Marker) if i > ask && i < verb => {}
            None if i == ask + 1 && i < verb => {
                support_verb = Some(w.clone());
            }
            None if i > 0 && ws[i - 1] == label && (i < ask || i > verb) => {
                classifier = Some(w.clone());
            }
            None | Some(Part::Other | Part::When) if i > verb => {
                complements.insert(w.clone());
            }
            _ => return None,
        }
    }
    Some((
        Shape {
            support_verb,
            asker: asker.clone(),
            helpers,
            progressive: action.ends_with("ing"),
        },
        classifier,
        complements,
    ))
}

impl Arguments {
    pub(in super::super) fn learn(school: &School, data: &str, weighted: bool) -> Option<Self> {
        let mut result = Self {
            weighted,
            ..Self::default()
        };
        for line in data.lines() {
            let row: Vec<_> = line.split('\t').collect();
            let [label, report, actor, patient] = row.as_slice() else {
                return None;
            };
            if !single_affirmative(report)
                || !report.ends_with('.')
                || !label.chars().all(char::is_alphabetic)
                || label.is_empty()
            {
                return None;
            }
            let event = Event::read(&format!("A {label} means that {report}"), school)??;
            if event.actors.len() != 1 || event.actors.contains(&event.affected) {
                return None;
            }
            let left = shape(school, &event, label, actor)?;
            let right = shape(school, &event, label, patient)?;
            if left.0 == right.0 {
                return None;
            }
            for (i, (s, head, extra)) in [left, right].into_iter().enumerate() {
                for word in extra {
                    result
                        .complements
                        .entry(word)
                        .or_default()
                        .insert(event.action.clone());
                }
                if let Some(h) = head {
                    result
                        .classifiers
                        .entry(h)
                        .or_default()
                        .insert(event.action.clone());
                }
                result.votes.entry(s).or_default()[i].insert(event.action.clone());
            }
        }
        (!result.votes.is_empty()).then_some(result)
    }

    // Only a demonstrative modifying a learned event classifier can stand
    // in the label position. A topic word or bare pronoun cannot select it.
    pub(in super::super) fn reference(&self, question: &str) -> Option<String> {
        let ws = words(question);
        let mut candidates = ws.windows(2).filter(|pair| {
            matches!(pair[0].as_str(), "this" | "that")
                && self
                    .classifiers
                    .get(&pair[1])
                    .is_some_and(|votes| votes.len() >= 2)
        });
        let pair = candidates.next()?;
        if candidates.next().is_some() {
            return None;
        }
        Some(pair[0].clone())
    }

    // Do not keep a conversational pointer across a competing event.
    pub(in super::super) fn competes(
        &self,
        school: &School,
        text: &str,
        action: &str,
        source: Option<&commitment::School>,
    ) -> bool {
        let ws = words(text);
        // Before an auxiliary, a plural subject may look just like a
        // finite verb. Require a marked noun phrase, without crossing
        // a predicate or a conjunction. Never suppress a learned event
        // head, an explicit role change, or a passive with an agent.
        let marked = |w: &str| {
            closed(w) == Some(Part::Marker)
                || matches!(
                    w,
                    "my" | "your" | "our" | "his" | "her" | "their" | "another"
                )
        };
        let mut in_phrase = false;
        let mut description = false;
        for (i, w) in ws.iter().enumerate() {
            if self.classifiers.contains_key(w) || source.is_some_and(|s| s.event_head(w)) {
                return true;
            }
            let prev = i.checked_sub(1).map(|j| ws[j].as_str());
            let next = ws.get(i + 1).map(String::as_str);
            let modifier = matches!(
                w.as_str(),
                "this" | "that" | "another" | "different" | "other"
            );
            let noun = in_phrase
                && next.is_some_and(|n| {
                    closed(n) == Some(Part::Helper) || (closed(n) == Some(Part::Link) && n != "by")
                });
            let qualified = source.is_some()
                && next.is_some_and(nominal)
                && (marked(w) || in_phrase)
                && ws.get(i + 2).map_or(in_phrase, |after| {
                    matches!(closed(after), Some(Part::Helper | Part::Link))
                });
            if modifier && !qualified {
                return true;
            }
            if school.corresponds(action, w)
                && !(source.is_some()
                    && in_phrase
                    && next.is_none()
                    && prev.is_some_and(|v| matches!(v, "another" | "other" | "different")))
            {
                return true;
            }
            if nominal(w) && school.finite(w) {
                let copula = matches!(prev, Some("is" | "are" | "was" | "were" | "been"));
                if !(copula || source.is_some() && (noun || description))
                    || (source.is_some() && next == Some("by"))
                {
                    return true;
                }
            }
            in_phrase = marked(w) || (in_phrase && nominal(w));
            description = matches!(w.as_str(), "is" | "are" | "was" | "were" | "been")
                || (description
                    && (w.ends_with("ly")
                        || matches!(
                            w.as_str(),
                            "too" | "very" | "quite" | "still" | "rather" | "so"
                        )));
        }
        false
    }

    pub(in super::super) fn project<'a>(
        &self,
        school: &School,
        event: &'a Event,
        label: &str,
        question: &str,
        evidence: &BTreeSet<String>,
    ) -> Option<(&'a str, usize)> {
        if !anchors(&words(question), school, Some(label))?.is_subset(&event.anchors) {
            return None;
        }
        let (key, head, extra) = shape(school, event, label, question)?;
        for word in extra {
            if !evidence.contains(&word) && self.complements.get(&word)?.len() < 2 {
                return None;
            }
        }
        if let Some(h) = head {
            if !school.corresponds(&event.action, &h) && self.classifiers.get(&h)?.len() < 2 {
                return None;
            }
        }
        let counts = self.votes.get(&key)?;
        if event.actors.contains(&event.affected) || event.indirect.is_some() {
            return None;
        }
        match (counts[0].len(), counts[1].len()) {
            (n, 0) if n >= 2 && event.actors.len() == 1 => Some((event.actors.first()?, n)),
            (0, n) if n >= 2 => Some((&event.affected, n)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FORMS: &str = include_str!("../../../../../../../tools/event_forms.tsv");
    const LESSONS: &str = include_str!("../../../../../../../tools/argument_lessons.tsv");

    fn local() -> Local {
        let mut local = Local::default();
        assert!(!local.argument_school(LESSONS, true));
        assert!(local.event_school(FORMS));
        assert!(local.argument_school(LESSONS, true));
        local
    }

    fn introduce(l: &mut Local, s: &str, turn: u64) {
        l.meanings.as_mut().unwrap().observe(s);
        assert!(l.review_meaning("pelva", turn, turn, true));
    }

    #[test]
    fn repudiation_suspends_named_and_indirect_answers_without_touching_another_chat() {
        let old = "A pelva means that the guard greeted the singer.";
        let direct = "Who was greeted in the pelva event?";
        let indirect = "Who was greeted in that event?";
        let mut other = local();
        other.follow_reviewed_events();
        introduce(&mut other, old, 1);
        for action in [
            "made that whole account up",
            "invented this claim",
            "take my last report back",
            "withdraw that statement",
            "fabricated the story",
        ] {
            for subject in ["I", "She", "They"] {
                let mut l = local();
                l.follow_reviewed_events();
                introduce(&mut l, old, 1);
                l.meanings
                    .as_mut()
                    .unwrap()
                    .observe(&format!("{subject} {action}."));
                assert_eq!(
                    l.reviewed_argument(direct).is_none(),
                    subject == "I",
                    "{subject} {action}"
                );
                if subject == "I" {
                    assert_eq!(l.reviewed_argument(indirect), None);
                    assert!(!l.review_meaning("pelva", 1, 2, true));
                    introduce(
                        &mut l,
                        "A pelva means that the singer greeted the guard.",
                        3,
                    );
                    assert_eq!(l.reviewed_argument(indirect).unwrap().0, "guard");
                }
            }
        }
        for rejection in [
            "I was joking.",
            "That was a dream.",
            "It was only a joke.",
            "That never happened.",
            "I take that back.",
            "I made it up.",
            "That was false.",
        ] {
            let mut l = local();
            l.follow_reviewed_events();
            introduce(&mut l, old, 1);
            l.meanings.as_mut().unwrap().observe(rejection);
            assert_eq!(l.reviewed_argument(direct), None, "{rejection}");
            assert_eq!(l.reviewed_argument(indirect), None, "{rejection}");
        }
        for unrelated in [
            "It was not a dream.",
            "I did not make that up.",
            "I take the book back.",
            "I made that bed up.",
            "She said I made it up.",
            "Did I make it up?",
            "“I made it up.”",
            "If I made it up, would you mind?",
        ] {
            let mut l = local();
            l.follow_reviewed_events();
            introduce(&mut l, old, 1);
            l.meanings.as_mut().unwrap().observe(unrelated);
            assert_eq!(
                l.reviewed_argument(direct).unwrap().0,
                "singer",
                "{unrelated}"
            );
        }
        assert_eq!(other.reviewed_argument(indirect).unwrap().0, "singer");
    }

    #[test]
    fn indirect_role_uses_current_report_and_stops_at_a_competing_event() {
        for verb in ["guided", "escorted", "filmed", "greeted"] {
            for (a, b) in [("artist", "writer"), ("writer", "artist")] {
                let mut l = local();
                let report = format!("A pelva means that the {a} {verb} the {b} before dinner.");
                let reverse = format!("A pelva means that the {b} {verb} the {a} before dinner.");
                let indirect = format!("Who was {verb} in that event?");
                introduce(&mut l, &report, 1);
                assert!(l.reviewed_argument(&indirect).is_none());
                let mut l = local();
                l.follow_reviewed_events();
                introduce(&mut l, &report, 1);
                for marker in ["this", "that"] {
                    for link in ["at", "in", "during"] {
                        let q = format!("Who {verb} someone {link} {marker} event?");
                        assert_eq!(
                            l.reviewed_argument(&q).map(|v| (v.0, v.1)),
                            Some((a, 1)),
                            "{q}"
                        );
                        let q = format!("Who was {verb} {link} {marker} event?");
                        assert_eq!(l.reviewed_argument(&q).map(|v| v.0), Some(b), "{q}");
                    }
                }
                for q in [
                    format!("Who was {verb} in that city?"),
                    format!("Who was {verb} during that event after dinner?"),
                    format!("Who was {verb} in some event?"),
                    format!("Who was {verb} in this event and that event?"),
                    format!("Who was {verb} there?"),
                ] {
                    assert!(l.reviewed_argument(&q).is_none(), "{q}");
                }
                l.meanings.as_mut().unwrap().observe(&indirect);
                assert_eq!(l.reviewed_argument(&indirect).unwrap().0, b);
                l.meanings.as_mut().unwrap().observe("The room was warm.");
                assert_eq!(l.reviewed_argument(&indirect).unwrap().0, b);
                introduce(&mut l, &reverse, 4);
                assert!(!l.review_meaning("pelva", 1, 1, true));
                assert_eq!(
                    l.reviewed_argument(&indirect).map(|v| (v.0, v.1)),
                    Some((a, 4))
                );
                assert!(l.review_meaning("pelva", 4, 5, false));
                assert!(l.reviewed_argument(&indirect).is_none());
                for interruption in [
                    "What if it was different?",
                    "A new event began.",
                    "The nurse helped the child.",
                    "Maybe tomorrow",
                    "Nobody arrived.",
                ] {
                    let mut l = local();
                    l.follow_reviewed_events();
                    introduce(&mut l, &report, 1);
                    l.meanings.as_mut().unwrap().observe(interruption);
                    assert_eq!(l.reviewed_argument(&indirect), None, "{interruption}");
                }
                let mut l = local();
                l.follow_reviewed_events();
                introduce(&mut l, &report, 1);
                l.meanings
                    .as_mut()
                    .unwrap()
                    .observe(&reverse.replace("pelva", "jorne"));
                assert!(l.review_meaning("jorne", 2, 1, true));
                assert_eq!(l.reviewed_argument(&indirect), None);
                assert_eq!(
                    l.reviewed_argument(&indirect.replace("that", "the pelva"))
                        .unwrap()
                        .0,
                    b
                );
            }
        }
    }

    #[test]
    fn temporal_references_follow_their_own_links() {
        for (a, b) in [("visitor", "teacher"), ("teacher", "visitor")] {
            for verb in ["guided", "escorted", "filmed", "greeted"] {
                for (x, y) in [("dawn", "sunset"), ("sunset", "dawn"), ("lunch", "dinner")] {
                    let mut l = local();
                    introduce(
                        &mut l,
                        &format!("A pelva means that the {a} {verb} the {b} after {x} before {y}."),
                        1,
                    );
                    for (request, expected) in
                        [(format!("{verb} someone"), a), (format!("was {verb}"), b)]
                    {
                        for (link, target, valid) in [
                            ("after", x, true),
                            ("before", y, true),
                            ("after", y, false),
                            ("before", x, false),
                            ("during", x, false),
                        ] {
                            let q = format!("Who {request} {link} {target} in the pelva event?");
                            assert_eq!(
                                l.reviewed_argument(&q).map(|v| v.0),
                                valid.then_some(expected),
                                "{q}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn separate_the_requested_argument_from_the_reported_voice() {
        for (a, b) in [
            ("guide", "student"),
            ("student", "guide"),
            ("cook", "guest"),
            ("guest", "cook"),
        ] {
            for (present, past, ongoing) in [
                ("guides", "guided", "guiding"),
                ("escorts", "escorted", "escorting"),
                ("carries", "carried", "carrying"),
                ("films", "filmed", "filming"),
            ] {
                for report in [
                    format!("A pelva means that the {a} {present} the {b}."),
                    format!("A pelva means that the {a} {past} the {b}."),
                    format!("A pelva means that the {b} was {past} by the {a}."),
                    format!("A pelva means that the {a} is {ongoing} the {b}."),
                ] {
                    let mut l = local();
                    introduce(&mut l, &report, 1);
                    for (question, expected) in [
                        (format!("Who {past} someone in a pelva?"), a),
                        (format!("During a pelva, who was {past}?"), b),
                        (format!("Who is {ongoing} someone during a pelva?"), a),
                        (format!("Who is being {past} in a pelva?"), b),
                    ] {
                        let value = l.reviewed_argument(&question);
                        assert_eq!(value.map(|r| r.0), Some(expected), "{report} / {question}");
                        let (_, source, n) = value.unwrap();
                        assert!(source == 1 && n >= 2);
                    }
                }
            }
        }
    }

    #[test]
    fn multiple_actors_unknown_targets_and_unreviewed_revisions_abstain() {
        let mut l = local();
        let mut separate = local();
        let active = "Who guided someone during a pelva?";
        let passive = "Who was guided in a pelva?";
        introduce(
            &mut l,
            "A pelva means that a doctor and a nurse guided a visitor.",
            1,
        );
        assert_eq!(l.reviewed_argument(active), None);
        assert_eq!(l.reviewed_argument(passive).unwrap().0, "visitor");
        assert_eq!(separate.reviewed_argument(passive), None);
        introduce(
            &mut separate,
            "A pelva means that a farmer guided a baker.",
            1,
        );
        assert_eq!(separate.reviewed_argument(active).unwrap().0, "farmer");
        assert_eq!(l.reviewed_argument(active), None);
        l.meanings
            .as_mut()
            .unwrap()
            .observe("A pelva means that a visitor guided a nurse.");
        assert_eq!(l.reviewed_argument(passive), None);
        assert!(l.review_meaning("pelva", 2, 2, true));
        assert_eq!(l.reviewed_argument(active).unwrap().0, "visitor");
        assert_eq!(l.reviewed_argument(passive).unwrap().0, "nurse");
        for q in [
            "Who guided someone during a different event?",
            "Who guided someone during a pelva or another event?",
            "Who might have guided someone during a pelva?",
            "Who never guided someone in a pelva?",
            "Did anyone guide anyone during a pelva?",
            "Who guided whom during a pelva?",
            "Who claimed the visitor guided someone during a pelva?",
            "When was someone guided during a pelva?",
            "Who greeted someone during a pelva?",
            "Who guided someone during a pelva",
            "Who guided someone? Was it during a pelva?",
            "Who guided someone in a pelva and a pelva?",
            "What is a pelva?",
        ] {
            assert_eq!(l.reviewed_argument(q), None, "{q}");
        }
        assert!(!l.review_meaning("pelva", 1, 3, false));
        assert!(l.review_meaning("pelva", 2, 3, false));
        assert!(!l.review_meaning("pelva", 2, 2, true));
        assert_eq!(l.reviewed_argument(active), None);
        assert_eq!(l.reviewed_argument(passive), None);
        assert_eq!(separate.reviewed_argument(active).unwrap().0, "farmer");
    }

    #[test]
    fn duplicated_lessons_are_one_vote_and_conflicting_requests_do_not_decide() {
        let mut l = local();
        introduce(&mut l, "A pelva means that a driver guided a cyclist.", 1);
        let q = "Who guided someone in a pelva?";
        let sample = LESSONS.lines().next().unwrap();
        assert!(l.argument_school(&format!("{sample}\n").repeat(9), true));
        assert_eq!(l.reviewed_argument(q), None);
        assert!(!l.argument_school("A fragment", true));
        assert_eq!(l.reviewed_argument(q), None);
        assert!(l.argument_school(LESSONS, true));
        assert_eq!(l.reviewed_argument(q).unwrap().0, "driver");
        let mut pair = sample.split('\t').collect::<Vec<_>>();
        pair.swap(2, 3);
        assert!(l.argument_school(&format!("{LESSONS}{}", pair.join("\t")), true));
        assert_eq!(l.reviewed_argument(q), None);
    }
}

#[cfg(test)]
mod transfer {
    use super::*;
    #[test]
    fn learned_label_classifiers_dont_turn_every_mention_into_an_answer() {
        let mut l = Local::default();
        assert!(l.event_school(include_str!("../../../../../../../tools/event_forms.tsv")));
        assert!(l.argument_school(
            include_str!("../../../../../../../tools/argument_lessons.tsv"),
            true
        ));
        for (i, (a, b)) in [("sailor", "swimmer"), ("swimmer", "sailor")]
            .into_iter()
            .enumerate()
        {
            let turn = i as u64 + 1;
            let report = format!("A lerpin means that the {a} guided the {b}.");
            l.meanings.as_mut().unwrap().observe(&report);
            let question = "Who was guided in the lerpin event?";
            assert!(l.reviewed_argument(question).is_none());
            assert!(l.review_meaning("lerpin", turn, turn, true));
            for context in ["event", "occasion"] {
                for (prompt, expected) in [
                    ("Who was guided", b),
                    ("Who did the guiding", a),
                    ("Who performed the guiding", a),
                    ("Who guided someone", a),
                ] {
                    let q = format!("{prompt} in the lerpin {context}?");
                    let (word, source, _) = l.reviewed_argument(&q).unwrap();
                    assert_eq!((word, source), (expected, turn));
                }
            }
            for q in [
                "Who was guided in the lerpin rumor?",
                "Who said the swimmer was guided during the lerpin event?",
                "Who was guided in the lerpin event and why?",
                "Who did the painting in the lerpin event?",
                "When was someone guided during the lerpin event?",
            ] {
                assert!(l.reviewed_argument(q).is_none(), "{q}");
            }
        }
    }
}

#[cfg(test)]
mod modifier_tests {
    use super::*;
    const LOCATIONS: &str = include_str!("../../../../../../../tools/event_modifiers.tsv");
    const FORMS: &str = include_str!("../../../../../../../tools/event_forms.tsv");
    const ARGUMENTS: &str = include_str!("../../../../../../../tools/argument_lessons.tsv");
    #[test]
    fn locative_rotations_never_supply_a_participant() {
        let mut school = School::default();
        let sample = LOCATIONS.lines().next().unwrap();
        for _ in 0..8 {
            assert!(school.learn(sample));
        }
        assert!(!school.boundary("beside"));
        for bad in [
            sample.replacen("singer", "doctor", 1),
            sample.replacen("greeted", "ignored", 1),
            sample.replacen("van", "bus", 1),
            sample.trim_end_matches('.').to_owned(),
        ] {
            assert!(!school.learn(&bad));
        }
        let mut local = Local::default();
        assert!(local.event_school(&format!("{FORMS}{LOCATIONS}")));
        assert!(local.argument_school(ARGUMENTS, true));
        let mut turn = 0;
        for link in ["beside", "beneath", "behind", "near", "inside", "outside"] {
            for (actor, patient) in [("driver", "pilot"), ("pilot", "driver")] {
                for fact in [
                    format!("the {actor} greeted the {patient} {link} the tower"),
                    format!("{link} the tower, the {actor} greeted the {patient}"),
                    format!("the {patient} was greeted by the {actor} {link} the tower"),
                ] {
                    turn += 1;
                    local
                        .meanings
                        .as_mut()
                        .unwrap()
                        .observe(&format!("A herlun means that {fact}."));
                    assert!(local.review_meaning("herlun", turn, turn, true));
                    for (question, expected) in [
                        ("Who was greeted in the herlun event?".to_owned(), patient),
                        (
                            format!("Who greeted the other person {link} the tower in a herlun?"),
                            actor,
                        ),
                        (
                            "In a herlun greeting, who greeted the other person?".to_owned(),
                            actor,
                        ),
                    ] {
                        assert_eq!(
                            local.reviewed_argument(&question).map(|r| r.0),
                            Some(expected),
                            "{fact} / {question}"
                        );
                    }
                    assert!(local
                        .reviewed_argument("Who greeted someone beside the lake during a herlun?")
                        .is_none());
                }
            }
        }
    }
}
