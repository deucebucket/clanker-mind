//! A local requirement is a speaker claim, never a permanent preference.
//! A recommendation needs both explicit support and a competing exclusion.
mod packed;
use super::{action, disallowed, label, scope};
use std::collections::BTreeMap;

#[derive(Clone, Default)]
pub(super) struct Decision {
    needs: BTreeMap<OptionRole, BTreeMap<String, u64>>,
    owner: Option<Owner>,
    project: bool,
    packed: Option<packed::Packed>,
    excluded: Option<String>,
    attached: BTreeMap<String, String>,
    stock: BTreeMap<String, BTreeMap<bool, u64>>,
    offer: Option<Offer>,
    pub(super) asked: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Speaker,
    Group,
    Setting,
}
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct OptionRole {
    verb: Option<String>,
    head: String,
    modifier: Option<String>,
}
#[derive(Clone)]
struct Offer {
    left: OptionRole,
    right: OptionRole,
    item: Option<String>,
    turn: u64,
}
fn content(w: &str) -> bool {
    label(w)
        && !disallowed(&[w])
        && !matches!(
            w,
            "if" | "but" | "then" | "maybe" | "for" | "either" | "only" | "without" | "probably"
        )
}
fn option(words: &[&str]) -> Option<OptionRole> {
    let (verb, head) = match words {
        [w] => (None, *w),
        [v, "a" | "an" | "the", w] if v.ends_with("ing") && content(v) => (Some(v.to_string()), *w),
        _ => return None,
    };
    content(head).then(|| OptionRole {
        verb,
        head: head.into(),
        modifier: None,
    })
}
fn offer(words: &[&str], item: Option<String>, turn: u64) -> Option<Offer> {
    let at = words.iter().position(|w| *w == "or")?;
    let left = option(&words[..at])?;
    let right = option(&words[at + 1..])?;
    (left.head != right.head).then_some(Offer {
        left,
        right,
        item,
        turn,
    })
}
fn ask(ws: &[&str]) -> bool {
    matches!(ws,["which"|"what","would"|"could"|"do","you",v] if action(v))
}
fn feature(ws: &[&str]) -> Option<String> {
    // Match "a drainage hole" with "no drainage hole". Keep the
    // modifier, so the absence of a different hole has no bearing.
    let ws = match ws {
        ["a" | "an" | "the", rest @ ..] => rest,
        _ => ws,
    };
    match ws {
        [w] if content(w) => Some(w.to_string()),
        [m, w] if content(m) && content(w) => Some(format!("{m}:{w}")),
        _ => None,
    }
}

fn project(ws: &[&str]) -> Option<OptionRole> {
    let [verb, object @ ..] = ws else { return None };
    let (modifier, head) = match object {
        [head] => (None, *head),
        [m, head] if content(m) => (Some(m.to_string()), *head),
        _ => return None,
    };
    (content(verb) && content(head)).then(|| OptionRole {
        verb: Some(verb.to_string()),
        head: head.into(),
        modifier,
    })
}

fn materials(ws: &[&str]) -> Option<Vec<String>> {
    ws.split(|w| *w == "and").map(feature).collect()
}

impl Decision {
    pub(super) fn pair(&self) -> Option<(&str, &str, u64)> {
        let o = self.offer.as_ref()?;
        self.asked.then_some((&o.left.head, &o.right.head, o.turn))
    }
    pub(super) fn advance(&mut self, text: &str, turn: u64) {
        // Commit a complete interpretation or drop the open decision.
        let mut next = self.clone();
        next.asked = false;
        next.excluded = None;
        *self = if next.parse(text, turn).is_some() {
            next
        } else {
            Self::default()
        };
    }
    fn projects(&mut self, rest: &[&str], turn: u64) -> Option<()> {
        let at = rest.iter().position(|w| *w == "or")?;
        let left = project(&rest[..at])?;
        let right = project(&rest[at + 1..])?;
        if left.head == right.head {
            return None;
        }
        *self = Self {
            offer: Some(Offer {
                left,
                right,
                item: None,
                turn,
            }),
            project: true,
            ..Self::default()
        };
        Some(())
    }
    fn require(&mut self, action: &[&str], items: &[&str], repair: bool, turn: u64) -> Option<()> {
        let key = project(action)?;
        let pair = self.offer.as_ref()?;
        if key != pair.left && key != pair.right {
            return None;
        }
        let needs = self.needs.entry(key).or_default();
        if repair {
            needs.clear()
        }
        for f in materials(items)? {
            needs.insert(f, turn);
        }
        Some(())
    }
    fn parse(&mut self, text: &str, turn: u64) -> Option<()> {
        let (visible, quoted) = scope::scan(text)?;
        if !quoted.is_empty() || crate::boundary(text) != crate::Boundary::Closed {
            return None;
        }
        let lower = visible.to_lowercase();
        let mut item = None;
        let mut clauses = lower
            .trim()
            .split_inclusive(['.', '?', '!', ';'])
            .peekable();
        while let Some(s) = clauses.next() {
            let s = s.trim();
            if let Some(body) = s.strip_suffix('?') {
                if self.project
                    && clauses.peek().is_some()
                    && matches!(body.split_whitespace().collect::<Vec<_>>().as_slice(),[verb,"what"] if action(verb))
                {
                    continue;
                }
                if clauses.peek().is_some() {
                    return None;
                }
                let words = body.split_whitespace().collect::<Vec<_>>();
                if self.packed_offer(&words, turn).is_some() {
                    self.asked = true;
                    continue;
                }
                if self.packed.is_some() {
                    if !matches!(
                        words.as_slice(),
                        [
                            "what" | "which",
                            "should" | "could" | "can",
                            "we",
                            "take" | "pack" | "bring" | "choose" | "pick",
                            "instead"
                        ]
                    ) && !ask(&words)
                    {
                        return None;
                    }
                } else if let ["should" | "can" | "could", "we", rest @ ..] = words.as_slice() {
                    self.projects(rest, turn)?;
                } else if let Some((lead, tail)) = body.split_once(',') {
                    if !ask(&lead.split_whitespace().collect::<Vec<_>>()) {
                        return None;
                    }
                    self.project = false;
                    self.offer = Some(offer(
                        &tail.split_whitespace().collect::<Vec<_>>(),
                        None,
                        turn,
                    )?);
                } else {
                    let current = self.offer.as_ref()?;
                    let revisit = match words.as_slice() {
                        ["which", "project" | "activity", "would" | "could", "you", v]
                            if self.project && action(v) =>
                        {
                            true
                        }
                        ["what", "would" | "could", "you", "make" | "do"] if self.project => true,
                        ["which", "project" | "activity", "can" | "could", "we", "finish" | "complete", "without", rest @ ..]
                            if self.project =>
                        {
                            self.excluded = Some(feature(rest)?);
                            true
                        }
                        ["does" | "would", "that" | "this", "change", "your", "choice" | "recommendation" | "pick"] => {
                            true
                        }
                        ["does" | "would", "that" | "this", "change", "what", "you'd", "use", "the", noun, "for"] => {
                            current.item.as_deref() == Some(*noun)
                        }
                        _ => false,
                    };
                    if !ask(&words) && !revisit {
                        return None;
                    }
                }
                self.asked = true;
                continue;
            }
            let body = s.strip_suffix('.')?;
            // Only a complete, affirmative first-person aside followed by
            // an independently parsed new offer may precede a fresh choice.
            let aside = body.split_whitespace().collect::<Vec<_>>();
            let aside = aside.strip_suffix(&["too"]).unwrap_or(&aside);
            if matches!(aside,["i'm","glad"|"happy"|"excited","we're"|"you're"|"i'm",verb] if verb.ends_with("ing") && content(verb))
            {
                let question = clauses.peek()?.trim().strip_suffix('?')?;
                Self::default()
                    .packed_offer(&question.split_whitespace().collect::<Vec<_>>(), turn)?;
                continue;
            }
            if self.packed.is_some() {
                self.packed_statement(body, turn)?;
                continue;
            }
            if let Some((positive, negative)) = body.split_once(", but ") {
                if !self.project {
                    return None;
                }
                let words = positive.split_whitespace().collect::<Vec<_>>();
                let (["we've", "got", items @ ..] | ["we", "have", items @ ..]) = words.as_slice()
                else {
                    return None;
                };
                self.inventory(Owner::Group, items, true, false, turn)?;
                let words = negative.split_whitespace().collect::<Vec<_>>();
                let ["we're", "out", "of", rest @ ..] = words.as_slice() else {
                    return None;
                };
                let at = rest.iter().position(|w| *w == "for")?;
                let missing = feature(&rest[..at])?;
                let ["the", noun] = &rest[at + 1..] else {
                    return None;
                };
                let pair = self.offer.as_ref()?;
                let role = [&pair.left, &pair.right]
                    .into_iter()
                    .find(|r| r.head == *noun)?;
                if self
                    .needs
                    .get(role)
                    .is_some_and(|needs| !needs.contains_key(&missing))
                {
                    return None;
                }
                self.attached.insert(missing, role.head.clone());
                self.inventory(Owner::Group, &rest[..at], false, false, turn)?;
                continue;
            }
            let (repair, body) = body
                .strip_prefix("actually, ")
                .map_or((false, body), |rest| (true, rest));
            let ws = body.split_whitespace().collect::<Vec<_>>();
            match ws.as_slice() {
                ["we", "could" | "can", rest @ ..] if !repair => {
                    self.projects(rest, turn)?;
                }
                ["to", rest @ ..] if self.project => {
                    let at = rest.windows(2).position(|v| v == ["we", "need"])?;
                    self.require(&rest[..at], &rest[at + 2..], repair, turn)?;
                }
                ["we", "need", rest @ ..] if self.project => {
                    let at = rest.iter().position(|w| *w == "to")?;
                    self.require(&rest[at + 1..], &rest[..at], repair, turn)?;
                }
                ["we've", "got", rest @ ..]
                | ["we", "are", "out", "of", rest @ ..]
                | ["we're", "out", "of", rest @ ..]
                    if self.project =>
                {
                    self.inventory(Owner::Group, rest, ws[0] == "we've", repair, turn)?;
                }
                ["i'm", "planning", "a" | "an", desc @ ..]
                    if !repair
                        && clauses.peek().is_some_and(|s| {
                            matches!(
                                s.split_whitespace().take(2).collect::<Vec<_>>().as_slice(),
                                ["we", "could" | "can"]
                            )
                        })
                        && !desc.is_empty()
                        && desc.iter().all(|w| content(w)) => {}
                ["i", "just", "checked", "the", desc @ ..]
                    if self.project
                        && !repair
                        && clauses.peek().is_some_and(|s| {
                            matches!(
                                s.split_whitespace().take(2).collect::<Vec<_>>().as_slice(),
                                ["we've", "got"] | ["we", "have"]
                            )
                        })
                        && !desc.is_empty()
                        && desc.iter().all(|w| content(w)) => {}

                [_, "requires" | "needs" | "require" | "need", ..]
                | [_, _, _, "requires" | "needs" | "require" | "need", ..] => {
                    let at = ws
                        .iter()
                        .position(|w| matches!(*w, "requires" | "needs" | "require" | "need"))?;
                    let key = option(&ws[..at])?;
                    let feature = feature(&ws[at + 1..])?;
                    let needs = self.needs.entry(key).or_default();
                    if repair {
                        needs.clear()
                    }
                    needs.insert(feature, turn);
                }
                ["we" | "i", "have", rest @ ..]
                | ["there's", rest @ ..]
                | ["there", "is", rest @ ..] => {
                    // Possession and general availability are distinct.
                    // Never fill gaps in one inventory with another's facts.
                    let owner = match ws[0] {
                        "i" => Owner::Speaker,
                        "we" => Owner::Group,
                        _ => Owner::Setting,
                    };
                    let (yes, rest) = rest
                        .strip_prefix(&["no"])
                        .map_or((true, rest), |rest| (false, rest));
                    if !yes && matches!(rest.first(), Some(&"a" | &"an" | &"the")) {
                        return None;
                    }
                    self.inventory(owner, rest, yes, repair, turn)?;
                }
                ["i'm", "considering", rest @ ..]
                | ["i'm", "thinking", "of", "using", "it", "for", rest @ ..]
                    if !repair =>
                {
                    self.project = false;
                    self.offer = Some(offer(rest, item.take(), turn)?);
                }
                ["a" | "an" | "the", desc @ .., head]
                    if !repair
                        && clauses.peek().is_some()
                        && content(head)
                        && desc.iter().all(|w| content(w)) =>
                {
                    item = Some(head.to_string());
                }
                _ => return None,
            }
        }
        if item.is_some() {
            return None;
        }
        Some(())
    }

    fn inventory(
        &mut self,
        owner: Owner,
        rest: &[&str],
        yes: bool,
        repair: bool,
        turn: u64,
    ) -> Option<()> {
        if self.owner.is_some_and(|old| old != owner) {
            return None;
        }
        self.owner = Some(owner);
        // "No X and Y" has ambiguous polarity. Require separate negatives.
        let items = if yes {
            materials(rest)?
        } else {
            vec![feature(rest)?]
        };
        for item in items {
            let stock = self.stock.entry(item.clone()).or_default();
            if repair {
                stock.clear();
                self.attached.remove(&item);
            }
            stock.insert(yes, turn);
        }
        Some(())
    }
    // A shortage for one project does not list everything the other
    // project needs. Preserve unresolved slots instead of guessing.
    pub(super) fn gaps(&self) -> Vec<(&str, &str, u64)> {
        let mut gaps = Vec::new();
        if let Some(o) = self.offer.as_ref().filter(|_| self.asked) {
            if let Some(gap) = self.concern() {
                return vec![gap];
            }
            for role in [&o.left, &o.right] {
                let Some(needs) = self.needs.get(role) else {
                    if !self.attached.values().any(|h| h == &role.head) {
                        gaps.push((role.head.as_str(), "", o.turn));
                    }
                    continue;
                };
                for (item, turn) in needs {
                    if !self.stock.get(item).is_some_and(|v| v.len() == 1) {
                        gaps.push((role.head.as_str(), item.as_str(), *turn));
                    }
                }
            }
        }
        gaps
    }
    pub(super) fn question_targets(&self) -> Vec<(&str, crate::QuestionRole)> {
        // Damage concerns the vessel. An unknown use concerns the relation.
        // Do not silently convert either into a claim of missing stock.
        let relation = self.concern().is_some();
        self.gaps()
            .into_iter()
            .map(|(head, item, _)| {
                if item.is_empty() {
                    (head, crate::QuestionRole::Requirement)
                } else if relation {
                    (item, crate::QuestionRole::Container)
                } else {
                    (item, crate::QuestionRole::Inventory)
                }
            })
            .collect()
    }
    fn status(&self, role: &OptionRole, events: &mut Vec<u64>) -> Option<bool> {
        let needs = self.needs.get(role)?;
        let mut ready = true;
        for (name, source) in needs {
            let stock = self.stock.get(name)?;
            if stock.len() != 1 {
                return None;
            }
            let (yes, turn) = stock.first_key_value()?;
            events.extend([*source, *turn]);
            ready &= *yes;
        }
        Some(ready)
    }
    pub(super) fn proof(&self) -> Option<(&str, u64, Vec<u64>)> {
        if self.concern().is_some() {
            return None;
        }
        let (left, right, source) = self.pair()?;
        let o = self.offer.as_ref()?;
        let mut events = Vec::new();
        let a = self.status(&o.left, &mut events)?;
        let b = self.status(&o.right, &mut events)?;
        let (winner, loser) = if a {
            (&o.left, &o.right)
        } else {
            (&o.right, &o.left)
        };
        if let Some(missing) = &self.excluded {
            if !self.needs.get(loser)?.contains_key(missing)
                || !self.stock.get(missing)?.contains_key(&false)
            {
                return None;
            }
        }
        for (item, head) in &self.attached {
            let role = if *head == left {
                &o.left
            } else if *head == right {
                &o.right
            } else {
                return None;
            };
            if !self.needs.get(role)?.contains_key(item) {
                return None;
            }
        }
        // A project question can be answered by its distinct product.
        (a != b && (self.project || winner.verb.is_none())).then_some((
            if a { left } else { right },
            source,
            events,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn opened() -> Decision {
        let mut d = Decision::default();
        d.advance("Gliding requires wind. Sailing requires water.", 1);
        d.advance("We have wind. We have no water.", 2);
        d.advance("Which would you choose, sailing or gliding?", 3);
        assert_eq!(d.proof(), Some(("gliding", 3, vec![1, 2, 1, 2])));
        d
    }
    #[test]
    fn evidence_has_polarity_turn_and_conversation() {
        let mut a = opened();
        let mut b = opened();
        a.advance("We have water. Does that change your choice?", 4);
        assert_eq!(a.proof(), None);
        b.advance(
            "Actually, we have water. Actually, we have no wind. Does that change your choice?",
            4,
        );
        assert_eq!(b.proof(), Some(("sailing", 3, vec![1, 4, 1, 4])));
        assert_eq!(a.proof(), None);
        a.advance(
            "Actually, we have no water. Does that change your choice?",
            5,
        );
        assert_eq!(a.proof(), Some(("gliding", 3, vec![1, 5, 1, 2])));
        let mut c = Decision::default();
        c.advance("Which would you choose, sailing or gliding?", 1);
        assert_eq!(c.proof(), None);
    }
    #[test]
    fn unsupported_or_incomplete_context_cannot_authorize_a_recommendation() {
        for s in [
            "I picked sailing.",
            "Choose neither.",
            "Do not say.",
            "Which would you choose, sailing or gliding? I object.",
            "I have wind. I was wrong.",
            "We have no water",
            "She asked, “Which would you choose, sailing or gliding?”",
            "Suppose I have wind.",
            "I have no water. Possibly.",
            "Never mind.",
            "We have no water...",
        ] {
            let mut d = opened();
            d.advance(s, 4);
            assert!(d.proof().is_none(), "{s}");
            d.advance("Does that change your choice?", 5);
            assert!(d.proof().is_none(), "{s}");
        }
        let mut d = opened();
        d.advance("Gliding also requires air.", 4);
        d.advance("Which would you choose, sailing or gliding?", 5);
        assert_eq!(d.proof(), None);
    }
    #[test]
    fn action_and_object_are_not_interchangeable() {
        let mut d = Decision::default();
        d.advance("A small jar. I'm thinking of using it for buttons or planting a flower. Which would you pick?",1);
        assert_eq!(d.pair(), Some(("buttons", "flower", 1)));
        d.advance(
            "There's no drainage hole. Does that change what you'd use the jar for?",
            2,
        );
        assert_eq!(d.pair(), Some(("buttons", "flower", 1)));
        assert_eq!(d.stock["drainage:hole"][&false], 2);
        assert_eq!(
            d.offer.as_ref().unwrap().right.verb.as_deref(),
            Some("planting")
        );
        assert_eq!(d.proof(), None);
        d.advance("Buttons require space. Flower requires drainage hole. We have space. Does that change your choice?",3);
        assert_eq!(d.proof(), None);
        d.advance("Does that change what you'd use the basket for?", 4);
        assert_eq!(d.pair(), None);
    }

    #[test]
    fn separate_owners_never_jointly_prove_a_choice() {
        for (have, other) in [
            ("I have clay.", "We have no thread."),
            ("We have clay.", "There is no thread."),
            ("There is clay.", "I have no thread."),
        ] {
            for reverse in [false, true] {
                let mut d = Decision::default();
                d.advance("Pottery needs clay. Weaving needs thread.", 1);
                let pair = if reverse {
                    [other, have]
                } else {
                    [have, other]
                };
                for (i, row) in pair.iter().enumerate() {
                    d.advance(row, 2 + i as u64)
                }
                d.advance("Which would you choose, pottery or weaving?", 4);
                assert_eq!(d.proof(), None);
            }
        }
    }
    #[test]
    fn activity_is_part_of_the_requirement_identity() {
        for (verb, expected) in [("Writing", true), ("Mailing", false), ("Reading", false)] {
            let mut d = Decision::default();
            d.advance(
                &format!("{verb} a letter requires paper. Drawing requires chalk."),
                1,
            );
            d.advance("I have chalk. I have no paper.", 2);
            d.advance(
                "I'm considering writing a letter or drawing. Which would you pick?",
                3,
            );
            assert_eq!(d.proof().is_some(), expected);
            d.advance(
                "Actually, I have paper. Actually, I have no chalk. Does that change your choice?",
                4,
            );
            assert_eq!(d.proof(), None);
        }
    }

    #[test]
    fn determiners_do_not_drop_modifiers_or_override_polarity() {
        for (stock, expected) in [
            ("There's room. There's no glass lid.", true),
            ("There's room. There's no metal lid.", false),
            ("There's room. There's no lid.", false),
            ("There's no room. There's no glass lid.", false),
            ("There's room. There's no a glass lid.", false),
        ] {
            let mut d = Decision::default();
            d.advance("Trays require room. Covering a jar needs a glass lid.", 1);
            d.advance(stock, 2);
            d.advance(
                "I'm considering trays or covering a jar. Which would you pick?",
                3,
            );
            assert_eq!(d.proof().is_some(), expected, "{stock}");
        }
    }

    #[test]
    fn a_project_needs_every_resource_and_the_right_attachment() {
        for reverse in [true, false] {
            let mut d = Decision::default();
            d.advance(
                if reverse {
                    "We could draw maps or fold paper cranes."
                } else {
                    "We could fold paper cranes or draw maps."
                },
                1,
            );
            d.advance("We've got pencils and blank sheets, but we're out of glue for the cranes. What would you make?",2);
            assert_eq!(d.gaps(), vec![("maps", "", 1)]);
            assert_eq!(d.proof(), None);
            d.advance(
                "To draw maps we need pencils and blank sheets. To fold paper cranes we need glue.",
                3,
            );
            d.advance("Which project can we finish without glue?", 4);
            assert_eq!(d.proof().unwrap().0, "maps");
            assert!(d.gaps().is_empty());
            d.advance("Which project can we finish without pencils?", 5);
            assert_eq!(d.proof(), None);
            d.advance("We could draw charts or bake cakes.", 6);
            d.advance("Which project would you choose?", 7);
            assert_eq!(d.gaps().len(), 2);
            assert_eq!(d.proof(), None);
        }
    }
    #[test]
    fn corrections_and_contradictions_change_the_specific_missing_slot() {
        let mut d = Decision::default();
        d.advance("We could bake cookies or paint murals.", 1);
        d.advance(
            "To bake cookies we need flour and sugar. To paint murals we need brushes.",
            2,
        );
        d.advance(
            "We have flour. We have no brushes. Which project would you choose?",
            3,
        );
        assert_eq!(d.gaps(), vec![("cookies", "sugar", 2)]);
        d.advance("We have sugar. Does that change your choice?", 4);
        assert_eq!(d.proof().unwrap().2, vec![2, 3, 2, 4, 2, 3]);
        d.advance("We have no sugar. Does that change your choice?", 5);
        assert_eq!(d.proof(), None);
        assert_eq!(d.gaps(), vec![("cookies", "sugar", 2)]);
        d.advance("Actually, we have sugar. Does that change your choice?", 6);
        assert_eq!(d.proof().unwrap().2, vec![2, 3, 2, 6, 2, 3]);
        d.advance("Keep that private. Which project would you choose?", 7);
        assert!(d.gaps().is_empty());
        assert_eq!(d.proof(), None);
    }

    #[test]
    fn project_roles_survive_changes_in_clause_order_but_not_uncertainty() {
        for offer in [
            "Could we sew flags or paint bowls?",
            "We can sew flags or paint bowls.",
            "Should we sew flags or paint bowls?",
        ] {
            for rules in [
                "We need cloth to sew flags. To paint bowls we need ink and brushes.",
                "To sew flags we need cloth. We need ink and brushes to paint bowls.",
            ] {
                for (stock, ok) in [
                    ("We've got brushes and ink. We are out of cloth.", true),
                    ("We're out of cloth. We have brushes and ink.", true),
                    ("We're out of cloth. I have brushes and ink.", false),
                    ("We're out of cloth. We've got brushes.", false),
                    ("We're out of cloth. We may have brushes and ink.", false),
                    (
                        "We're out of cloth. We've got brushes and ink. We have cloth.",
                        false,
                    ),
                    (
                        "We're out of cloth. We've got brushes and ink. Forget that.",
                        false,
                    ),
                ] {
                    let mut d = Decision::default();
                    for (i, line) in [offer, rules, stock, "Which activity would you choose?"]
                        .into_iter()
                        .enumerate()
                    {
                        d.advance(line, i as u64 + 1);
                    }
                    assert_eq!(
                        d.proof(),
                        ok.then_some(("bowls", 1, vec![2, 3, 2, 3, 2, 3])),
                        "{offer} {rules} {stock}"
                    );
                }
            }
        }
    }
}
