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
    votes: BTreeMap<(Use, String), [BTreeSet<Pair>; 2]>,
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
        let mut school = Self::default();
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
                school.votes.entry((kind, w.clone())).or_default()[side].insert(key.clone());
            }
        }
        (!school.votes.is_empty()).then_some(school)
    }

    fn supports(&self, kind: Use, word: &str) -> bool {
        self.votes
            .get(&(kind, word.to_owned()))
            .is_some_and(|v| v[0].len() >= 2 && v[1].is_empty())
    }

    pub(super) fn assess(&self, text: &str, action: &str, forms: &event::School) -> Option<Change> {
        if text.contains(['“', '”', '"', '‘', ';', '\n'])
            || text.trim_start().starts_with(['\'', '’'])
        {
            return None;
        }
        let mut moved = false;
        for sentence in sentences(text.trim()).map(str::trim) {
            if !sentence.ends_with(['.', '!']) || sentence.contains([':', ',']) {
                continue;
            }
            let words = event::words(&sentence.replace('’', "'"));
            let ws: Vec<_> = words.iter().map(String::as_str).collect();
            if states::disputes_event(&ws) {
                return Some(Change::Disputed);
            }
            if ws.iter().any(|w| {
                matches!(
                    *w,
                    "if" | "unless" | "said" | "told" | "wrote" | "quoted" | "says"
                )
            }) {
                continue;
            }
            let any = |k| ws.iter().any(|w| self.supports(k, w));
            if any(Use::Shift) && any(Use::Event) {
                moved = true;
            }
            let source = matches!(
                ws.first(),
                Some(&("my" | "i" | "i'm" | "that" | "this" | "it" | "the" | "none"))
            );
            if !source
                || ws
                    .iter()
                    .any(|w| matches!(*w, "his" | "her" | "their" | "she" | "he" | "they" | "you"))
            {
                continue;
            }
            let report = any(Use::Report) || matches!(&ws[..], ["the", "whole", "thing", ..]);
            let role = any(Use::Role) || ws.iter().any(|w| forms.corresponds(action, w));
            let deictic = ws.windows(2).any(|pair| {
                matches!(
                    pair,
                    [
                        "that" | "this" | "it",
                        "was" | "is" | "happened" | "actually"
                    ]
                )
            });
            let negative = ws
                .iter()
                .any(|w| matches!(*w, "not" | "never" | "no") || w.ends_with("n't"));
            let uncertain = ws.windows(2).any(|pair| {
                matches!(
                    pair,
                    ["not", "sure" | "certain" | "confident"]
                        | ["don't", "know"]
                        | ["can't", "remember"]
                        | ["no", "idea"]
                )
            });
            let denies = ws
                .windows(2)
                .any(|pair| matches!(pair, ["not", "true" | "real" | "correct" | "accurate"]));
            let none = ws.starts_with(&["none", "of", "it"])
                && matches!(ws.last(), Some(&("real" | "true")));
            if none
                || ((report || role || deictic)
                    && (uncertain
                        || denies
                        || (!negative && (any(Use::Doubt) || ws.contains(&"backwards")))))
            {
                return Some(Change::Disputed);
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
        assert!(l.argument_school(ROLES,true));
        l.follow_reviewed_events();
        assert!(l.commitment_school(LESSONS));
        l
    }

    #[test]
    fn votes_need_independent_contexts_and_consistent_directions() {
        let school=School::learn(LESSONS).unwrap();
        for line in LESSONS.lines() {
            let fields:Vec<_>=line.split('\t').collect();
            let left=event::words(fields[1]);
            let right=event::words(fields[2]);
            let (positive,negative)=left.iter().zip(&right).find(|(a,b)|a!=b).unwrap();
            let kind=match fields[0] {
                "role"=>Use::Role,"report"=>Use::Report,"event"=>Use::Event,"doubt"=>Use::Doubt,
                "shift"=>Use::Shift,_=>unreachable!()
            };
            assert!(school.supports(kind,positive),"{line}");
            assert!(!school.supports(kind,negative),"{line}");
            let repeated=School::learn(&format!("{line}\n").repeat(8)).unwrap();
            assert!(!repeated.supports(kind,positive));
        }
        let conflicting=School::learn(&format!("{LESSONS}report\tI checked the car.\tI checked the story.")).unwrap();
        assert!(!conflicting.supports(Use::Report,"story"));
        for bad in ["","report\tA fragment\tA report.","claim\tMy account is fine.\tMy car is fine.",
            "report\tI saw his report.\tI saw my car.","doubt\tI am serious.\tI am serious."]{
            assert!(School::learn(bad).is_none());
        }
    }

    #[test]
    fn doubt_blocks_every_lookup_until_fresh_review_with_a_new_revision() {
        let named="Who was guided in the morla event?";
        let indirect="Who was guided in that event?";
        let mut other=local();
        let seed="A morla means that the singer guided the teacher.";
        other.meanings.as_mut().unwrap().observe(seed);
        assert!(other.review_meaning("morla",1,4,true));
        for change in ["My testimony was false.", "I am uncertain about my recollection.",
            "My claim was invented. I need to start over.", "I may have reversed the roles.",
            "We had lunch. I might have confused the participants.", "I take it back."] {
            let mut l=local();
            l.meanings.as_mut().unwrap().observe(seed);
            assert!(l.review_meaning("morla",1,4,true));
            assert_eq!(l.reviewed_argument(indirect).unwrap().0,"teacher");
            l.meanings.as_mut().unwrap().observe(change);
            assert_eq!(l.challenged_source("morla"),Some((1,4,2)),"{change}");
            assert!(!l.commitment_school(LESSONS));
            for q in [named,indirect]{
                assert_eq!(l.reviewed_argument(q),None);
                assert!(l.meanings.as_ref().unwrap().evidence(q).is_none());
            }
            assert!(!l.review_meaning("morla",1,5,true));
            l.meanings.as_mut().unwrap().observe("A morla means that the teacher guided the singer.");
            assert!(!l.review_meaning("morla",3,4,true));
            assert!(l.review_meaning("morla",3,5,true));
            assert_eq!(l.reviewed_argument(named).map(|v|(v.0,v.1)),Some(("singer",3)));
            assert_eq!(l.challenged_source("morla"),Some((1,4,2)));
            assert_eq!(other.reviewed_argument(named).unwrap().0,"teacher");
        }
    }

    #[test]
    fn changes_of_subject_and_attribution_preserve_the_original_named_report() {
        for aside in ["A new reception begins.", "She doubted her own report.", "I did not mix up their positions.",
            "I have a question about the bus.", "The price was wrong.", "My earlier purchase was wrong.",
            "My friend said my report was incorrect.", "Was my story fiction?", "I did not doubt my claim.",
            "My account was accurate.", "“I got the roles backwards.”", "If my story was inaccurate, would he know?"] {
            let mut l=local();
            l.meanings.as_mut().unwrap().observe("A morla means that the actor guided the artist.");
            assert!(l.review_meaning("morla",1,1,true));
            l.meanings.as_mut().unwrap().observe(aside);
            assert_eq!(l.challenged_source("morla"),None,"{aside}");
            assert_eq!(l.reviewed_argument("Who guided someone in the morla event?").unwrap().0,"actor");
        }
    }
}
