//! Local source eligibility. Topic changes do not revoke a reviewed fact.
//! A dispute removes that source from all accepted indexes until fresh review.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Use {
    Report,
    Role,
    Doubt,
    Shift,
    Event,
}

#[derive(Default)]
pub(super) struct School {
    votes: BTreeMap<(Use, String), [usize; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Change {
    Disputed,
    Moved,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Receipt {
    pub source: u64,
    pub revision: u64,
    pub challenged: u64,
}

impl School {
    // One differing slot in two complete reviewed examples. Repetition
    // of a word in the same surrounding context cannot multiply its vote.
    pub(super) fn learn(data: &str) -> Option<Self> {
        let mut observations: BTreeMap<(Use, String), [BTreeSet<Pair>; 2]> = BTreeMap::new();
        for line in data.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let [category, left, right] = fields.as_slice() else {
                return None;
            };
            let kind = match *category {
                "report" => Use::Report,
                "role" => Use::Role,
                "doubt" => Use::Doubt,
                "shift" => Use::Shift,
                "event" => Use::Event,
                _ => return None,
            };
            if ![left, right].iter().all(|s| {
                single_affirmative(s)
                    && s.ends_with('.')
                    && s[..s.len() - 1]
                        .chars()
                        .all(|c| c.is_alphabetic() || c == ' ')
            }) {
                return None;
            }
            let (a, b) = (event::words(left), event::words(right));
            if a.len() != b.len() || a.len() < 3 {
                return None;
            }
            let mut diff = (0..a.len()).filter(|i| a[*i] != b[*i]);
            let i = diff.next()?;
            if i == 0 || diff.next().is_some() {
                return None;
            }
            let key = (a[i - 1].clone(), a.get(i + 1).cloned().unwrap_or_default());
            for (side, w) in [&a[i], &b[i]].into_iter().enumerate() {
                observations.entry((kind, w.clone())).or_default()[side].insert(key.clone());
            }
        }
        // Drop even the neighboring words after counting distinct contexts.
        let votes = observations
            .into_iter()
            .map(|(key, sides)| (key, sides.map(|set| set.len())))
            .collect::<BTreeMap<_, _>>();
        (!votes.is_empty()).then_some(Self { votes })
    }

    fn supports(&self, kind: Use, word: &str) -> bool {
        self.votes
            .get(&(kind, word.to_owned()))
            .is_some_and(|v| v[0] >= 2 && v[1] == 0)
    }

    // Even without a shift marker a learned event head is a competing
    // referent. This affects deixis only, never the reviewed source.
    pub(super) fn event_head(&self, w: &str) -> bool {
        self.supports(Use::Event, w)
    }

    // An unfamiliar noun cannot supply a new fact. It can still make
    // deixis ambiguous when a shift modifier attaches to an occasion.
    // Keep evidence available by name. Do not cross a clause boundary.
    fn possible_occasion(&self, clause: &[&str]) -> bool {
        let mut anchor = false;
        let mut shifted = false;
        for &word in clause {
            match word {
                "at" | "before" | "after" | "during" => {
                    anchor = true;
                    shifted = false;
                }
                _ if !anchor => {}
                _ if self.supports(Use::Shift, word) => shifted = true,
                _ if crate::tagger::closed(word) == Some(Part::Marker) => {}
                _ if crate::tagger::closed(word).is_some() => anchor = false,
                _ if shifted => return true,
                _ => {}
            }
        }
        false
    }

    fn disputes_clause(&self, ws: &[&str], action: &str, forms: &event::School) -> bool {
        if states::disputes_event(ws) {
            return true;
        }
        if !matches!(
            ws.first(),
            Some(
                &("my"
                    | "i"
                    | "i'm"
                    | "that"
                    | "this"
                    | "it"
                    | "the"
                    | "none"
                    | "forget"
                    | "disregard"
                    | "ignore")
            )
        ) {
            return false;
        }
        if ws.iter().enumerate().any(|(i, w)| {
            matches!(
                *w,
                "his"
                    | "her"
                    | "she"
                    | "he"
                    | "they"
                    | "you"
                    | "said"
                    | "quoted"
                    | "wrote"
                    | "says"
            ) || w.ends_with("'s")
                || (*w == "their"
                    && !ws
                        .get(i + 1)
                        .is_some_and(|next| self.supports(Use::Role, next)))
        }) {
            return false;
        }
        let a_role = |w: &str| self.supports(Use::Role, w) || forms.corresponds(action, w);
        let role_count = ws.iter().filter(|w| a_role(w)).take(2).count();
        let role = role_count != 0;
        // A report qualified by an object of its own can refer to a different fact.
        let report = ws.iter().enumerate().any(|(i, w)| {
            self.supports(Use::Report, w)
                && (!matches!(ws.get(i + 1), Some(&("about" | "of" | "on")))
                    || ws[i + 2..].iter().any(|w| a_role(w)))
        }) || ws.starts_with(&["the", "whole", "thing"]);
        let deictic = ws.windows(2).any(|p| {
            matches!(
                p,
                [
                    "that" | "this" | "it",
                    "was" | "is" | "happened" | "actually"
                ]
            )
        });
        let role_question = ws
            .windows(2)
            .any(|p| matches!(p, ["who", "did" | "was" | "went" | "came"]));
        if ws.starts_with(&["none", "of", "it"]) && matches!(ws.last(), Some(&("real" | "true"))) {
            return true;
        }
        if !(role || report || deictic || role_question) {
            return false;
        }
        let uncertain = ws.windows(2).any(|p| {
            matches!(
                p,
                ["not", "sure" | "certain" | "confident"]
                    | ["don't", "know"]
                    | ["can't", "remember"]
                    | ["no", "idea"]
                    | ["not", "true" | "real" | "correct" | "accurate"]
            )
        });
        if uncertain {
            return true;
        }
        if ws
            .iter()
            .any(|w| matches!(*w, "not" | "never" | "no") || w.ends_with("n't"))
        {
            return false;
        }
        let assessment = ws.iter().enumerate().any(|(i, w)| {
            // A single occurrence cannot both identify an earlier action
            // and judge it. A separate target must survive without this token.
            let separate_target =
                report || deictic || role_question || role_count > usize::from(a_role(w));
            // An article before a noun such as "question" is not a judgment.
            separate_target
                && self.supports(Use::Doubt, w)
                && i > 0
                && !matches!(ws[i - 1], "a" | "an" | "the" | "my" | "this" | "that")
        });
        let source = report
            && ws
                .windows(2)
                .any(|p| matches!(p, ["from", "a" | "an" | "the"]))
            && ws.last().is_some_and(|w| {
                matches!(*w, "novel" | "play" | "film" | "script" | "story" | "book")
            });
        let retract = report
            && (matches!(ws.first(), Some(&("forget" | "disregard" | "ignore")))
                || (ws.first() == Some(&"i")
                    && ws.iter().any(|w| {
                        matches!(*w, "retract" | "withdraw" | "fabricated" | "invented")
                    })));
        let invented = report
            && matches!(ws.first(), Some(&"i"))
            && ws.contains(&"up")
            && ws.iter().any(|w| matches!(*w, "made" | "making"));
        assessment || source || retract || invented || (role && ws.contains(&"backwards"))
    }

    pub(super) fn assess(&self, text: &str, action: &str, forms: &event::School) -> Option<Change> {
        if text.contains(['“', '”', '"', '‘', ';', '\n'])
            || text.trim_start().starts_with(['\'', '’'])
        {
            return None;
        }
        let mut moved = false;
        for sentence in sentences(text.trim()).map(str::trim) {
            if !sentence.ends_with(['.', '!']) || sentence.contains(':') {
                continue;
            }
            let words = event::words(&sentence.replace('’', "'"));
            let ws: Vec<_> = words.iter().map(String::as_str).collect();
            if ws
                .iter()
                .any(|w| matches!(*w, "if" | "unless" | "suppose" | "imagine"))
            {
                continue;
            }
            for clause in ws.split(|w| matches!(*w, "but" | "yet" | "although")) {
                if self.disputes_clause(clause, action, forms) {
                    return Some(Change::Disputed);
                }
                if self.possible_occasion(clause)
                    || clause
                        .windows(2)
                        .any(|p| self.supports(Use::Shift, p[0]) && self.supports(Use::Event, p[1]))
                {
                    moved = true;
                }
            }
        }
        moved.then_some(Change::Moved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LESSONS: &str = include_str!("../../../../../../tools/source_word_pairs.tsv");
    const FORMS: &str = include_str!("../../../../../../tools/event_forms.tsv");
    const ROLES: &str = include_str!("../../../../../../tools/argument_lessons.tsv");

    fn local() -> Local {
        let mut l = Local::default();
        assert!(l.event_school(FORMS));
        assert!(l.argument_school(ROLES, true));
        l.follow_reviewed_events();
        assert!(l.commitment_school(LESSONS));
        l
    }

    #[test]
    fn votes_need_independent_contexts_and_consistent_directions() {
        let school = School::learn(LESSONS).unwrap();
        for line in LESSONS.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let left = event::words(fields[1]);
            let right = event::words(fields[2]);
            let (positive, negative) = left.iter().zip(&right).find(|(a, b)| a != b).unwrap();
            let kind = match fields[0] {
                "role" => Use::Role,
                "report" => Use::Report,
                "event" => Use::Event,
                "doubt" => Use::Doubt,
                "shift" => Use::Shift,
                _ => unreachable!(),
            };
            assert!(school.supports(kind, positive), "{line}");
            assert!(!school.supports(kind, negative), "{line}");
            let repeated = School::learn(&format!("{line}\n").repeat(8)).unwrap();
            assert!(!repeated.supports(kind, positive));
        }
        let conflicting = School::learn(&format!(
            "{LESSONS}report\tI checked the car.\tI checked the story."
        ))
        .unwrap();
        assert!(!conflicting.supports(Use::Report, "story"));
        for bad in [
            "",
            "report\tA fragment\tA report.",
            "claim\tMy account is fine.\tMy car is fine.",
            "report\tI saw his report.\tI saw my car.",
            "doubt\tI am serious.\tI am serious.",
        ] {
            assert!(School::learn(bad).is_none());
        }
    }

    #[test]
    fn doubt_blocks_every_lookup_until_fresh_review_with_a_new_revision() {
        let named = "Who was guided in the morla event?";
        let indirect = "Who was guided in that event?";
        let mut other = local();
        let seed = "A morla means that the singer guided the teacher.";
        other.meanings.as_mut().unwrap().observe(seed);
        assert!(other.review_meaning("morla", 1, 4, true));
        for change in [
            "My testimony was false.",
            "I am uncertain about my recollection.",
            "My claim was invented. I need to start over.",
            "I may have reversed the roles.",
            "We had lunch. I might have confused the participants.",
            "I take it back.",
        ] {
            let mut l = local();
            l.meanings.as_mut().unwrap().observe(seed);
            assert!(l.review_meaning("morla", 1, 4, true));
            assert_eq!(l.reviewed_argument(indirect).unwrap().0, "teacher");
            l.meanings.as_mut().unwrap().observe(change);
            assert_eq!(l.challenged_source("morla"), Some((1, 4, 2)), "{change}");
            assert!(!l.commitment_school(LESSONS));
            for q in [named, indirect] {
                assert_eq!(l.reviewed_argument(q), None);
                assert!(l.meanings.as_ref().unwrap().evidence(q).is_none());
            }
            assert!(!l.review_meaning("morla", 1, 5, true));
            l.meanings
                .as_mut()
                .unwrap()
                .observe("A morla means that the teacher guided the singer.");
            assert!(!l.review_meaning("morla", 3, 4, true));
            assert!(l.review_meaning("morla", 3, 5, true));
            assert_eq!(
                l.reviewed_argument(named).map(|v| (v.0, v.1)),
                Some(("singer", 3))
            );
            assert_eq!(l.challenged_source("morla"), Some((1, 4, 2)));
            assert_eq!(other.reviewed_argument(named).unwrap().0, "teacher");
        }
    }

    #[test]
    fn changes_of_subject_and_attribution_preserve_the_original_named_report() {
        for aside in [
            "A new reception begins.",
            "She doubted her own report.",
            "I did not mix up their positions.",
            "I have a question about the bus.",
            "The price was wrong.",
            "My earlier purchase was wrong.",
            "My friend said my report was incorrect.",
            "Was my story fiction?",
            "I did not doubt my claim.",
            "My account was accurate.",
            "“I got the roles backwards.”",
            "If my story was inaccurate, would he know?",
        ] {
            let mut l = local();
            l.meanings
                .as_mut()
                .unwrap()
                .observe("A morla means that the actor guided the artist.");
            assert!(l.review_meaning("morla", 1, 1, true));
            l.meanings.as_mut().unwrap().observe(aside);
            assert_eq!(l.challenged_source("morla"), None, "{aside}");
            assert_eq!(
                l.reviewed_argument("Who guided someone in the morla event?")
                    .unwrap()
                    .0,
                "actor"
            );
        }
    }

    #[test]
    fn subjects_and_degree_modifiers_preserve_focus_but_competing_events_do_not() {
        let mut inputs = Vec::new();
        for subject in ["The flowers", "My keys", "The old curtains", "Our boots"] {
            for predicate in [
                "are wet",
                "were too cold",
                "are still very loud",
                "will dry soon",
            ] {
                inputs.push((format!("{subject} {predicate}."), true));
            }
            for predicate in [
                "are moved by the guard",
                "were at a second ceremony",
                "will appear at the next public meeting",
            ] {
                inputs.push((format!("{subject} {predicate}."), false));
            }
        }
        for (text, keep) in inputs {
            let mut l = local();
            l.meanings
                .as_mut()
                .unwrap()
                .observe("A morla means that the singer guided the teacher.");
            assert!(l.review_meaning("morla", 1, 1, true));
            l.meanings.as_mut().unwrap().observe(&text);
            assert_eq!(
                l.reviewed_argument("Who was guided in that event?")
                    .is_some(),
                keep,
                "{text}"
            );
            assert_eq!(
                l.reviewed_argument("Who was guided in the morla event?")
                    .unwrap()
                    .0,
                "teacher",
                "{text}"
            );
            assert_eq!(l.challenged_source("morla"), None, "{text}");
        }
    }

    #[test]
    fn unfamiliar_occasion_can_compete_without_changing_the_source() {
        let school = School::learn(LESSONS).unwrap();
        for marker in ["different", "separate", "next", "second", "new"] {
            for head in ["lecture", "recital", "convention", "debate"] {
                for link in ["before", "during", "after", "at"] {
                    let text = format!("We spoke {link} the {marker} local {head}.");
                    let tokens = event::words(&text);
                    let clause = tokens.iter().map(String::as_str).collect::<Vec<_>>();
                    assert!(school.possible_occasion(&clause), "{text}");
                }
            }
            for sentence in [
                format!("My bag has a {marker} strap."),
                format!("We looked at the wall and chose a {marker} color."),
                format!("They arrived after lunch with a {marker} coat."),
                format!("The note is in a {marker} drawer."),
            ] {
                let tokens = event::words(&sentence);
                let clause = tokens.iter().map(String::as_str).collect::<Vec<_>>();
                assert!(!school.possible_occasion(&clause), "{sentence}");
            }
        }
    }

    #[test]
    fn ambiguous_action_cannot_supply_its_own_judgment() {
        let school = School::learn(LESSONS).unwrap();
        let mut forms = event::School::default();
        for line in FORMS.lines() {
            assert!(forms.learn(line));
        }
        for action in ["questioned", "doubted", "guided", "thanked"] {
            for subject in ["my other", "a separate", "the next", "one more", "another"] {
                for noun in ["question", "doubt"] {
                    let text = format!("I nearly forgot {subject} {noun}.");
                    assert_ne!(
                        school.assess(&text, action, &forms),
                        Some(Change::Disputed),
                        "{action} {text}"
                    );
                }
            }
            for verb in ["question", "doubt"] {
                for target in ["my account", "the roles", "that testimony"] {
                    let text = format!("I now {verb} {target}.");
                    assert_eq!(
                        school.assess(&text, action, &forms),
                        Some(Change::Disputed),
                        "{action} {text}"
                    );
                }
            }
        }
    }

    #[test]
    fn contrasts_require_dispute_and_target_in_same_clause() {
        let school = School::learn(LESSONS).unwrap();
        let mut forms = event::School::default();
        for line in FORMS.lines() {
            assert!(forms.learn(line));
        }
        for noun in [
            "statement",
            "description",
            "recollection",
            "report",
            "testimony",
        ] {
            for status in ["incorrect", "unreliable", "mistaken", "inaccurate"] {
                for (text, disputed) in [
                    (format!("My {noun} was {status}."), true),
                    (format!("My {noun} was not {status}."), false),
                    (format!("Her {noun} was {status}."), false),
                    (
                        format!("My {noun} was accurate but the price was {status}."),
                        false,
                    ),
                    (
                        format!("The price was accurate but my {noun} was {status}."),
                        true,
                    ),
                    (format!("My {noun} of the schedule was {status}."), false),
                    (
                        format!("My {noun} of who guided the chef was {status}."),
                        true,
                    ),
                    (
                        format!("My {noun} of who escorted the chef was {status}."),
                        false,
                    ),
                    (format!("I have a question about my {noun}."), false),
                    (format!("The witness said my {noun} was {status}."), false),
                ] {
                    assert_eq!(
                        school.assess(&text, "guided", &forms) == Some(Change::Disputed),
                        disputed,
                        "{text}"
                    );
                }
            }
        }
    }
}
