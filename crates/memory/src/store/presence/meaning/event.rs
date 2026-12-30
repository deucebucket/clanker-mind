//! Offline review experiment, #85. Directional arguments are inspired by
//! Joachim Lambek, The Mathematics of Sentence Structure (1958), §§2–3,
//! https://doi.org/10.1080/00029890.1958.11989160. The inflection votes,
//! passive alignment and abstention tests are Clanker's own experiment.
//! Only the complete visitor statement can supply the reported roles.
use super::*;
pub(super) mod arguments;
use crate::tagger::closed;

#[derive(Default)]
pub(super) struct School {
    // Each distinct action supplies at most one vote per suffix change.
    changes: BTreeMap<Pair, BTreeSet<String>>,
    families: BTreeMap<String, BTreeSet<String>>,
    modifiers: BTreeMap<String, BTreeSet<String>>,
}

pub(super) fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphabetic() && c != '\'')
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

impl School {
    // Lambek §5, p.160: a sentence modifier can attach on either side.
    // Reviewed rotations supply boundary evidence from distinct locations.
    // Reject a changed predicate, missing argument or a partial rotation.
    fn rotation(&mut self, last: &str, first: &str) -> bool {
        if ![last, first].iter().all(|s| {
            single_affirmative(s)
                && s.ends_with('.')
                && s[..s.len() - 1]
                    .chars()
                    .all(|c| c.is_alphabetic() || c == ' ' || c == ',')
        }) || last.contains(',')
            || first.matches(',').count() != 1
        {
            return false;
        }
        let Some((modifier, clause)) = first.split_once(',') else {
            return false;
        };
        let (prefix, body, whole) = (words(modifier), words(clause), words(last));
        let [link, article, rest @ ..] = prefix.as_slice() else {
            return false;
        };
        if closed(article) != Some(Part::Marker)
            || rest.is_empty()
            || !rest.iter().all(|w| nominal(w))
            || body.len() < 5
            || whole.len() != body.len() + prefix.len()
            || !whole.starts_with(&body)
            || !whole.ends_with(&prefix)
        {
            return false;
        }
        self.modifiers
            .entry(link.clone())
            .or_default()
            .insert(rest.last().unwrap().clone());
        true
    }

    pub(super) fn boundary(&self, word: &str) -> bool {
        self.modifiers
            .get(word)
            .is_some_and(|places| places.len() >= 2)
    }

    // Reviewed parallel observations keep both participants constant. No
    // unreduced lesson or answer survives. Suffix changes are hypotheses,
    // never proof of a tense or a standalone word's grammatical category.
    pub(super) fn learn(&mut self, line: &str) -> bool {
        if let Some((last, first)) = line.split_once('\t') {
            if !first.contains('\t') {
                return self.rotation(last, first);
            }
        }
        let mut forms = Vec::new();
        for s in line.split('\t') {
            if !single_affirmative(s)
                || !s.ends_with('.')
                || !s[..s.len() - 1]
                    .chars()
                    .all(|c| c.is_ascii_alphabetic() || c == ' ')
            {
                return false;
            }
            forms.push(words(s));
        }
        let [simple, past, ongoing, passive, emphatic] = forms.as_slice() else {
            return false;
        };
        let [a, action, b] = simple.as_slice() else {
            return false;
        };
        let [c, earlier, d] = past.as_slice() else {
            return false;
        };
        let [e, is, doing, f] = ongoing.as_slice() else {
            return false;
        };
        let [g, was, done, by, h] = passive.as_slice() else {
            return false;
        };
        let [j, did, base, k] = emphatic.as_slice() else {
            return false;
        };
        if a != j
            || b != k
            || did != "did"
            || closed(base).is_some()
            || a == b
            || (a, a, a, b, b, b) != (c, e, h, d, f, g)
            || is != "is"
            || was != "was"
            || by != "by"
            // An opener can occupy the action slot. Require distinct
            // aligned forms in the other clauses and the same subject
            // and object throughout. Never change its global tag.
            || match closed(action) {
                None => false,
                Some(Part::Opener) => {
                    earlier == base || earlier == doing || doing == base || done != earlier
                }
                _ => true,
            }
            || [a, b, earlier, doing, done]
                .iter()
                .any(|w| closed(w).is_some())
        {
            return false;
        }
        let mut changes = Vec::new();
        for form in [action, earlier, done, doing] {
            for other in [doing, base, earlier, action] {
                if form == other {
                    continue;
                }
                let prefix = form
                    .bytes()
                    .zip(other.bytes())
                    .take_while(|(x, y)| x == y)
                    .count();
                if prefix < 3 {
                    return false;
                }
                changes.push((form[prefix..].to_owned(), other[prefix..].to_owned()));
            }
        }
        self.families
            .entry(base.clone())
            .or_default()
            .extend([base, action, earlier, doing, done].into_iter().cloned());
        for change in changes {
            self.changes
                .entry(change)
                .or_default()
                .insert(action.clone());
        }
        true
    }

    // Isolate the scoring trial from the parser. Only spellings actually
    // aligned in reviewed examples count. A suffix match alone never suffices.
    pub(super) fn family_support(
        &self,
        action: &str,
        information: impl Fn(&str) -> Option<f64>,
    ) -> Option<f64> {
        let mut matches = self.families.values().filter(|set| set.contains(action));
        let forms = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        let mut sum = 0.;
        let mut count = 0;
        for form in forms {
            if form == action
                || self
                    .families
                    .values()
                    .filter(|set| set.contains(form))
                    .count()
                    != 1
            {
                continue;
            }
            if let Some(value) = information(form).filter(|n| *n > 0.) {
                sum += value;
                count += 1;
            }
        }
        (count > 0).then_some(sum / f64::from(count + 1))
    }

    pub(super) fn corresponds(&self, from: &str, to: &str) -> bool {
        from == to
            || self.changes.iter().any(|((before, after), votes)| {
                votes.len() >= 2
                    && from
                        .strip_suffix(before)
                        .is_some_and(|stem| stem.len() >= 3 && to.strip_suffix(after) == Some(stem))
            })
    }
    fn finite(&self, w: &str) -> bool {
        self.changes.iter().any(|((suffix, _), votes)| {
            votes.len() >= 2
                && !suffix.is_empty()
                && w.strip_suffix(suffix).is_some_and(|stem| stem.len() >= 3)
        })
    }
}

// In a question containing a relative clause, the modified head can be
// the thing being named. Matching an event inside that clause is not
// enough. Keep one vote per reviewed contrast, replace it on correction.
#[derive(Default)]
pub(super) struct Targets(BTreeMap<u64, (Option<String>, Option<String>)>);

fn relative_head(text: &str) -> Option<String> {
    let tokens = words(text);
    for (i, word) in tokens.iter().enumerate().skip(1) {
        if !matches!(
            word.as_str(),
            "who" | "whose" | "whom" | "where" | "when" | "which" | "that"
        ) {
            continue;
        }
        let mut prefix = &tokens[..i];
        if prefix.last().is_some_and(|w| closed(w) == Some(Part::Link)) {
            prefix = &prefix[..prefix.len() - 1];
        }
        if let Some(head) = prefix.last().filter(|w| closed(w).is_none()) {
            return Some(head.clone());
        }
    }
    None
}

impl Targets {
    pub(super) fn learn(&mut self, id: u64, yes: &str, no: &str) {
        self.0.insert(id, (relative_head(yes), relative_head(no)));
    }
    pub(super) fn allows(&self, question: &str) -> bool {
        let Some(target) = relative_head(question) else {
            return true;
        };
        let mut votes = 0;
        for (yes, no) in self.0.values() {
            votes +=
                i32::from(yes.as_ref() == Some(&target)) - i32::from(no.as_ref() == Some(&target));
        }
        votes > 0
    }
}

#[derive(Clone)]
pub(super) struct Event {
    anchors: BTreeSet<Pair>,
    actors: BTreeSet<String>,
    pub(super) action: String,
    affected: String,
    indirect: Option<String>,
}

// Keep each modifier attached to its reference. An unordered set of
// individual words cannot distinguish before X / after Y from the reverse.
fn anchors(ws: &[String], school: &School, label: Option<&str>) -> Option<BTreeSet<Pair>> {
    let mut result = BTreeSet::new();
    for (i, link) in ws.iter().enumerate() {
        if !matches!(link.as_str(), "before" | "after" | "during") && !school.boundary(link) {
            continue;
        }
        let mut tail = ws[i + 1..]
            .iter()
            .skip_while(|w| closed(w) == Some(Part::Marker) && Some(w.as_str()) != label);
        let first = tail.next()?;
        // A question may refer to the labelled event itself.
        if link == "during" && Some(first.as_str()) == label {
            continue;
        }
        if !nominal(first) || school.boundary(first) {
            return None;
        }
        let reference = tail
            .take_while(|w| nominal(w) && !school.boundary(w))
            .last()
            .unwrap_or(first);
        result.insert((link.clone(), reference.clone()));
    }
    Some(result)
}

fn nominal(w: &str) -> bool {
    closed(w).is_none() && !w.ends_with("ly")
}

fn head<'a>(ws: &'a [String], school: &School) -> Option<&'a String> {
    ws.iter()
        .skip_while(|s| closed(s) == Some(Part::Marker))
        .take_while(|s| nominal(s) && !school.boundary(s))
        .last()
}

fn prior(ws: &[String]) -> Option<&String> {
    ws.iter()
        .rev()
        .find(|s| !s.ends_with("ly"))
        .filter(|s| nominal(s))
}

// Literal coordination builds a set of heads. The same two people can
// be mentioned in either order. An extra predicate is not a noun modifier.
fn actors(ws: &[String], school: &School) -> Option<BTreeSet<String>> {
    let mut set = BTreeSet::new();
    for (n, group) in ws.split(|w| w == "and").enumerate() {
        let actor = prior(group)?;
        if n > 0
            && group.iter().take(group.len() - 1).any(|w| {
                school.finite(w)
                    || matches!(closed(w), Some(Part::Joiner | Part::Helper | Part::Link))
            })
        {
            return None;
        }
        if !set.insert(actor.clone()) {
            return None;
        }
    }
    Some(set)
}

fn object_tail(mut tail: &[String]) -> Option<&[String]> {
    if tail.iter().any(|w| w == "and") {
        return None;
    }
    if tail.first().is_some_and(|w| closed(w) == Some(Part::Link)) {
        tail = &tail[1..];
    }
    Some(tail)
}

fn indirect<'a>(ws: &'a [String], school: &School) -> Option<&'a String> {
    ws.iter().enumerate().find_map(|(i, w)| {
        if !matches!(w.as_str(), "to" | "for") {
            return None;
        }
        let tail = &ws[i + 1..];
        if tail
            .first()
            .is_some_and(|v| closed(v) == Some(Part::Marker))
        {
            head(tail, school)
        } else {
            None
        }
    })
}

impl Event {
    // The complement after a demonstrative can express a complete event.
    // A preposed adjunct may precede the main clause. Do not read across
    // punctuation, alternative actors or a second independent assertion.
    pub(super) fn read(text: &str, school: &School) -> Option<Option<Self>> {
        let tokens = words(text);
        let at = tokens.iter().position(|w| w == "that")?;
        if at < 2 || closed(&tokens[at - 1]).is_some() || closed(&tokens[at - 2]).is_some() {
            return None;
        }
        let parse = || {
            if text.contains([';', ':', '—', '(', ')']) || text.matches(',').count() > 1 {
                return None;
            }
            let clause;
            let ws = if let Some((_, body)) = text.split_once(',') {
                clause = words(body);
                &clause[..]
            } else {
                &tokens[at + 1..]
            };
            if ws
                .iter()
                .any(|w| matches!(w.as_str(), "or" | "if" | "might" | "could" | "would"))
            {
                return None;
            }
            if let Some(i) = ws
                .iter()
                .position(|w| matches!(w.as_str(), "is" | "are" | "was" | "were"))
            {
                let action = ws.get(i + 1)?;
                if action.ends_with("ing") && school.finite(action) {
                    let tail = object_tail(&ws[i + 2..])?;
                    return Some(Self {
                        anchors: BTreeSet::new(),
                        actors: actors(&ws[..i], school)?,
                        action: action.clone(),
                        affected: head(tail, school)?.clone(),
                        indirect: indirect(tail, school).cloned(),
                    });
                }
                if ws[..i].iter().any(|w| w == "and") {
                    return None;
                }
                let by = ws.iter().position(|w| w == "by")?;
                if by <= i + 1 || !school.finite(action) {
                    return None;
                }
                return Some(Self {
                    anchors: BTreeSet::new(),
                    actors: ws[by + 1..]
                        .split(|w| w == "and")
                        .map(|g| head(g, school).cloned())
                        .collect::<Option<_>>()?,
                    action: action.clone(),
                    affected: prior(&ws[..i])?.clone(),
                    indirect: None,
                });
            }
            for (i, action) in ws.iter().enumerate() {
                if !school.finite(action) || closed(action).is_some() {
                    continue;
                }
                let Some(subjects) = actors(&ws[..i], school) else {
                    continue;
                };
                let tail = object_tail(&ws[i + 1..])?;
                let affected = head(tail, school)?;
                return Some(Self {
                    anchors: BTreeSet::new(),
                    actors: subjects,
                    action: action.clone(),
                    affected: affected.clone(),
                    indirect: indirect(tail, school).cloned(),
                });
            }
            None
        };
        Some(parse().and_then(|mut event| {
            event.anchors = anchors(&tokens[at + 1..], school, None)?;
            Some(event)
        }))
    }

    pub(super) fn supports(&self, question: &str, school: &School) -> bool {
        let ws = words(question);
        let mut actions = ws
            .iter()
            .enumerate()
            .filter(|(_, w)| school.corresponds(&self.action, w));
        let Some((i, _)) = actions.next() else {
            return false;
        };
        if actions.next().is_some()
            || self.actors.contains(&self.affected)
            || ws
                .iter()
                .any(|w| matches!(w.as_str(), "or" | "if" | "might" | "could" | "wouldn't"))
        {
            return false;
        }
        let Some(tail) = object_tail(&ws[i + 1..]) else {
            return false;
        };
        let mut prefix = &ws[..i];
        if prefix
            .last()
            .is_some_and(|w| matches!(w.as_str(), "is" | "are" | "were" | "was"))
        {
            prefix = &prefix[..prefix.len() - 1];
        }
        actors(prefix, school).as_ref() == Some(&self.actors)
            && head(tail, school) == Some(&self.affected)
            && self
                .indirect
                .as_ref()
                .is_none_or(|other| indirect(tail, school) == Some(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCHOOL: &str = include_str!("../../../../../../tools/event_forms.tsv");

    #[test]
    fn a_discourse_opener_can_be_an_action_in_parallel_reports() {
        let mut school = School::default();
        let lesson = "Nia thanks Eli.\tNia thanked Eli.\tNia is thanking Eli.\tEli was thanked by Nia.\tNia did thank Eli.";
        for bad in [
            lesson.replace("Eli was", "Mia was"),
            lesson.replace("thanks", "hello"),
            lesson.replace("thanking", "thank"),
            lesson.replace("thanked", "thank"),
            lesson.replace("thanked by", "thanking by"),
            lesson.replace("Nia thanks Eli.", "Thanks, Eli."),
        ] {
            assert!(!school.learn(&bad), "{bad}");
            assert!(school.families.is_empty());
        }
        assert!(school.learn(lesson));
        assert_eq!(closed("thanks"), Some(Part::Opener));
        assert_eq!(
            school.family_support("thanked", |w| (w == "thanks").then_some(2.)),
            Some(1.)
        );
    }

    #[test]
    fn spelling_support_is_bounded_by_reviewed_distinct_forms() {
        let mut school = School::default();
        let data = include_str!("../../../../../../tools/action_support.tsv");
        for line in data.lines() {
            assert!(school.learn(line));
        }
        assert_eq!(school.families.len(), 20);
        for forms in school.families.values() {
            assert_eq!(forms.len(), 4);
            for form in forms {
                assert_eq!(school.family_support(form, |_| None), None);
                assert_eq!(
                    school.family_support(form, |w| (w == form).then_some(10.)),
                    None
                );
                assert_eq!(school.family_support(form, |_| Some(8.)), Some(6.));
                assert_eq!(
                    school.family_support(&format!("un{form}"), |_| Some(10.)),
                    None
                );
            }
        }
        for _ in 0..10 {
            for line in data.lines().rev() {
                assert!(school.learn(line));
            }
        }
        assert_eq!(
            school.family_support("greeted", |w| (w == "greet").then_some(8.)),
            Some(4.)
        );
        assert_eq!(
            school.family_support("greeted", |w| match w {
                "greet" => Some(8.),
                "greets" => Some(4.),
                _ => None,
            }),
            Some(4.)
        );
        school
            .families
            .entry("other".into())
            .or_default()
            .insert("greet".into());
        assert_eq!(
            school.family_support("greeted", |w| (w == "greet").then_some(8.)),
            None
        );
        assert_eq!(school.family_support("greet", |_| Some(8.)), None);
    }

    #[test]
    fn scoring_school_cannot_teach_the_reader_or_authorize_unreviewed_facts() {
        let mut l = Local::default();
        let data = include_str!("../../../../../../tools/action_support.tsv");
        let requests = include_str!("../../../../../../tools/argument_lessons.tsv");
        assert!(!l.support_action_forms(data));
        assert!(l.event_school(SCHOOL));
        assert!(l.argument_school(requests, false));
        assert!(!l.support_action_forms(data));
        assert!(l.argument_school(requests, true));
        let before = l
            .meanings
            .as_ref()
            .unwrap()
            .school
            .as_ref()
            .unwrap()
            .changes
            .clone();
        assert!(l.support_action_forms(data));
        assert!(!l.support_action_forms(&format!("{data}A fragment")));
        let m = l.meanings.as_ref().unwrap();
        assert_eq!(m.spelling_support.as_ref().unwrap().families.len(), 20);
        assert_eq!(m.school.as_ref().unwrap().changes, before);
        assert!(m.events.is_empty() && m.accepted.is_empty());
        assert_eq!(
            l.reviewed_argument("Who greeted someone in the pelva event?"),
            None
        );
    }

    #[test]
    fn relative_targets_are_reviewed_and_correctable() {
        let mut t = Targets::default();
        let yes = "What do you call the ritual where gardeners trade fruit?";
        let no = "What do you call the person who watched gardeners trade fruit?";
        let q = "What is the name of the ritual in which two bakers exchange bread?";
        assert!(!t.allows(q));
        for _ in 0..10 {
            t.learn(1, yes, no);
        }
        assert!(t.allows(q));
        for w in ["name", "person", "photograph", "witness", "bakery", "place"] {
            assert!(!t.allows(&format!(
                "What do you call the {w} that the bakers discussed?"
            )));
        }
        t.learn(2, no, yes);
        assert!(!t.allows(q));
        t.learn(2, yes, no);
        assert!(t.allows(q));
        t.learn(1, no, yes);
        assert!(!t.allows(q));
        assert!(t.allows("What do you call two bakers trading bread?"));
        let mut local = Local::default();
        assert!(!local.check_event_target());
        assert!(local.event_school(SCHOOL));
        assert!(local.check_event_target());
        assert!(local.naming_lesson(1, yes, no));
        assert!(!local.check_event_target());
    }

    #[test]
    fn distinct_actions_required_and_invalid_lessons_are_atomic() {
        let mut school = School::default();
        let first = SCHOOL.lines().next().unwrap();
        for _ in 0..16 {
            assert!(school.learn(first));
        }
        assert!(!school.corresponds("prints", "printing"));
        for invalid in [
            first.replace("Theo was", "Mara was"),
            first.replace("helped", "hid"),
            first.replace("helps", "never helps"),
            first.replace("Mara.", "Mara"),
        ] {
            assert!(!school.learn(&invalid));
        }
        assert!(school.learn(SCHOOL.lines().nth(1).unwrap()));
        assert!(school.corresponds("prints", "printing"));
        assert!(!school.corresponds("prints", "painting"));
    }

    #[test]
    fn transfer_to_unseen_actions_preserves_both_directions() {
        let mut school = School::default();
        assert!(SCHOOL.lines().all(|line| school.learn(line)));
        for (action, past, doing) in [
            ("pulls", "pulled", "pulling"),
            ("lifts", "lifted", "lifting"),
            ("moves", "moved", "moving"),
            ("carries", "carried", "carrying"),
        ] {
            for (a, b) in [
                ("guide", "sailor"),
                ("sailor", "guide"),
                ("child", "parent"),
                ("parent", "child"),
            ] {
                for report in [
                    format!("A quelt means that the {a} {action} the {b}."),
                    format!("A quelt means that the {a} {past} the {b}."),
                    format!("A quelt means that the {b} was {past} by the {a}."),
                ] {
                    let event = Event::read(&report, &school).unwrap().unwrap();
                    assert!(
                        event.supports(
                            &format!("What do you call the {a} {doing} the {b}?"),
                            &school
                        ),
                        "{report}"
                    );
                    assert!(!event.supports(
                        &format!("What do you call the {b} {doing} the {a}?"),
                        &school
                    ));
                    assert!(!event.supports(
                        &format!(
                            "What do you call the {a} {doing} the {b} or the {b} {doing} the {a}?"
                        ),
                        &school
                    ));
                    assert!(!event.supports(
                        &format!("What do you call the {a} hiding the {b}?"),
                        &school
                    ));
                }
            }
        }
    }

    #[test]
    fn both_participants_survive_coordination_in_either_order() {
        let mut school = School::default();
        assert!(SCHOOL.lines().all(|line| school.learn(line)));
        for (a, b, c) in [
            ("Mara", "Theo", "Nina"),
            ("Theo", "Nina", "Mara"),
            ("Nina", "Mara", "Theo"),
        ] {
            for (past, doing, base) in [
                ("lifted", "lifting", "lift"),
                ("guided", "guiding", "guide"),
                ("carried", "carrying", "carry"),
            ] {
                for text in [
                    format!("A tevin means that {a} and {b} {past} {c}."),
                    format!("A tevin means that {a} and {b} are {doing} {c}."),
                    format!("A tevin means that {c} was {past} by {a} and {b}."),
                ] {
                    let event = Event::read(&text, &school).unwrap().unwrap();
                    for (x, y, z, ok) in [
                        (a, b, c, true),
                        (b, a, c, true),
                        (c, b, a, false),
                        (a, c, b, false),
                        (b, c, a, false),
                        (c, a, b, false),
                    ] {
                        for v in [base, doing, past] {
                            let q =
                                format!("What do you call the event where {x} and {y} {v} {z}?");
                            assert_eq!(event.supports(&q, &school), ok, "{text} / {q}");
                        }
                    }
                    for q in [
                        format!("What do you call {b} {doing} {c}?"),
                        format!("What do you call {a} and {a} {doing} {c}?"),
                        format!("What do you call {a} or {b} {doing} {c}?"),
                        format!("What do you call {a} and {b} {doing} {c} and {a}?"),
                    ] {
                        assert!(!event.supports(&q, &school), "{q}");
                    }
                }
            }
        }
    }

    #[test]
    fn labels_compete_after_alignment_and_revisions_rebind() {
        let mut local = Local::default();
        assert!(local.event_school(SCHOOL));
        assert!(!local.event_school("invalid"));
        let m = local.meanings.as_mut().unwrap();
        for (i, noun) in ["book", "shoe"].iter().enumerate() {
            assert!(m.lesson(
                i as u64,
                &format!("Which glorp fits the {noun}?"),
                &format!("Which dye fits the {noun}?")
            ));
        }
        let q = "Which glorp fits a captain handing a map to the scout?";
        let rev = "Which glorp fits a scout handing a map to the captain?";
        m.observe("A palvek means that a captain hands a map to the scout.");
        assert!(m.review("palvek", 1, 1, true));
        m.observe("A corlen means that a scout hands a map to the captain.");
        assert!(m.review("corlen", 2, 1, true));
        assert_eq!(m.identify(q).unwrap().0, "palvek");
        assert_eq!(m.identify(rev).unwrap().0, "corlen");
        for bad in [
            "Which glorp fits a captain handing a map to the farmer?",
            "Which glorp fits a captain handing a rope to the scout?",
            "Which glorp fits a captain not handing a map to the scout?",
            "Which glorp fits a captain handing a map?",
        ] {
            assert!(m.identify(bad).is_none(), "{bad}");
        }
        m.observe("A palvek means that a scout hands a map to the captain.");
        assert!(m.identify(q).is_none());
        assert!(m.review("palvek", 3, 2, true));
        assert!(m.identify(rev).is_none());
        assert!(m.review("palvek", 3, 3, false));
        assert!(m.review("palvek", 3, 4, true));
        assert!(m.identify(q).is_none());
        assert!(m.identify(rev).is_none());
        assert!(m.review("corlen", 2, 2, false));
        assert_eq!(m.identify(rev).unwrap().0, "palvek");
    }
}

// Separate request recognition from role alignment. This reads synthetic
// examples only in test builds. It never passes an answer to the reader.
#[cfg(test)]
mod audit {
    use super::*;
    #[test]
    fn report_event_gates() {
        let lessons = include_str!("../../../../../../tools/event_forms.tsv");
        let contrasts = include_str!("../../../../../../tools/naming_contrasts.tsv");
        for (panel, data) in [
            (
                "first",
                include_str!("../../../../../../tools/role_transfer.tsv"),
            ),
            (
                "replacement",
                include_str!("../../../../../../tools/role_holdout.tsv"),
            ),
            (
                "exchange",
                include_str!("../../../../../../tools/role_finals.tsv"),
            ),
        ] {
            let mut tally = BTreeMap::new();
            let mut total = 0;
            for row in data.lines() {
                let mut local = Local::default();
                assert!(local.event_school(lessons));
                let m = local.meanings.as_mut().unwrap();
                for (id, line) in contrasts.lines().enumerate() {
                    let (yes, no) = line.split_once('\t').unwrap();
                    assert!(m.lesson(id as u64, yes, no));
                }
                let mut cols = row.split('\t');
                let label = cols.next().unwrap();
                let fact = cols.next().unwrap();
                let report = format!("A {label} means that {fact}");
                m.observe(&report);
                assert!(m.review(label, 1, 1, true));
                let school = m.school.as_ref().unwrap();
                for (i, q) in cols.enumerate() {
                    total += 1;
                    let event = m.events[label].as_ref();
                    let parsed = event.is_some();
                    let aligned = event.is_some_and(|e| e.supports(q, school));
                    let request = m.request_clues(q).is_some();
                    let selected = m.identify(q).is_some();
                    assert!(!selected || (aligned && request));
                    let counts = tally.entry(i).or_insert([0usize; 6]);
                    for (n, pass) in counts.iter_mut().zip([
                        parsed,
                        aligned,
                        request,
                        aligned && !request,
                        selected,
                        request && !aligned,
                    ]) {
                        *n += usize::from(pass);
                    }
                }
            }
            assert_eq!(total, if panel == "replacement" { 96 } else { 72 });
            println!("{panel} parsed aligned request aligned_only proposed request_only {tally:?}");
        }
    }
}
