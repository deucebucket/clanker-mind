//! A local requirement is a speaker claim, never a permanent preference.
//! A recommendation needs both explicit support and a competing exclusion.
use super::{action, disallowed, label, scope};
use std::collections::BTreeMap;

#[derive(Clone, Default)]
pub(super) struct Decision {
    needs: BTreeMap<OptionRole, BTreeMap<String, u64>>,
    owner: Option<Owner>,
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
impl Decision {
    pub(super) fn pair(&self) -> Option<(&str, &str, u64)> {
        let o = self.offer.as_ref()?;
        self.asked.then_some((&o.left.head, &o.right.head, o.turn))
    }
    pub(super) fn advance(&mut self, text: &str, turn: u64) {
        // Commit a complete interpretation or drop the open decision.
        let mut next = self.clone();
        next.asked = false;
        *self = if next.parse(text, turn).is_some() {
            next
        } else {
            Self::default()
        };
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
                if clauses.peek().is_some() {
                    return None;
                }
                if let Some((lead, tail)) = body.split_once(',') {
                    if !ask(&lead.split_whitespace().collect::<Vec<_>>()) {
                        return None;
                    }
                    self.offer = Some(offer(
                        &tail.split_whitespace().collect::<Vec<_>>(),
                        None,
                        turn,
                    )?);
                } else {
                    let words = body.split_whitespace().collect::<Vec<_>>();
                    let current = self.offer.as_ref()?;
                    let revisit = match words.as_slice() {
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
            let (repair, body) = body
                .strip_prefix("actually, ")
                .map_or((false, body), |rest| (true, rest));
            let ws = body.split_whitespace().collect::<Vec<_>>();
            match ws.as_slice() {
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
                    if self.owner.is_some_and(|old| old != owner) {
                        return None;
                    }
                    self.owner = Some(owner);
                    let (yes, rest) = rest
                        .strip_prefix(&["no"])
                        .map_or((true, rest), |rest| (false, rest));
                    if !yes && matches!(rest.first(), Some(&"a" | &"an" | &"the")) {
                        return None;
                    }
                    let stock = self.stock.entry(feature(rest)?).or_default();
                    if repair {
                        stock.clear()
                    }
                    stock.insert(yes, turn);
                }
                ["i'm", "considering", rest @ ..]
                | ["i'm", "thinking", "of", "using", "it", "for", rest @ ..]
                    if !repair =>
                {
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
    fn status(&self, role: &OptionRole) -> Option<(bool, u64, u64)> {
        // Missing evidence is not evidence that something is absent.
        let needs = self.needs.get(role)?;
        if needs.len() != 1 {
            return None;
        }
        let (name, source) = needs.first_key_value()?;
        let stock = self.stock.get(name)?;
        if stock.len() != 1 {
            return None;
        }
        let (yes, turn) = stock.first_key_value()?;
        Some((*yes, *source, *turn))
    }
    pub(super) fn proof(&self) -> Option<(&str, u64, [u64; 4])> {
        let (left, right, source) = self.pair()?;
        let o = self.offer.as_ref()?;
        let (a, i, j) = self.status(&o.left)?;
        let (b, k, l) = self.status(&o.right)?;
        // A bare noun would lose the action of a compound winner.
        let winner = if a { &o.left } else { &o.right };
        (a != b && winner.verb.is_none()).then_some((
            if a { left } else { right },
            source,
            [i, j, k, l],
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
        assert_eq!(d.proof(), Some(("gliding", 3, [1, 2, 1, 2])));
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
        assert_eq!(b.proof(), Some(("sailing", 3, [1, 4, 1, 4])));
        assert_eq!(a.proof(), None);
        a.advance(
            "Actually, we have no water. Does that change your choice?",
            5,
        );
        assert_eq!(a.proof(), Some(("gliding", 3, [1, 5, 1, 2])));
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
}
