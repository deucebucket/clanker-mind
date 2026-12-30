//! Preserve the relation expressed by "of" without inferring that
//! damage to one object makes its contents unavailable.
use super::{action, content, Decision, Offer, OptionRole, Owner};

#[derive(Clone)]
pub(super) struct Packed {
    vessel: String,
    contents: String,
    concern: Option<u64>,
    relation: Option<u64>,
}

fn noun(w: &str) -> bool {
    content(w)
        && !matches!(
            w,
            "of" | "any" | "some" | "all" | "each" | "more" | "lots" | "we" | "they"
        )
}

fn phrase(words: &[&str]) -> Option<(OptionRole, Option<String>)> {
    let (head, vessel) = match words {
        [word] => (*word, None),
        ["a" | "an" | "the", word] => (*word, None),
        ["a" | "an" | "the", container, "of", word] if noun(container) => {
            (*word, Some(container.to_string()))
        }
        _ => return None,
    };
    noun(head).then(|| {
        (
            OptionRole {
                verb: None,
                head: head.into(),
                modifier: None,
            },
            vessel,
        )
    })
}

impl Decision {
    pub(super) fn packed_offer(&mut self, words: &[&str], turn: u64) -> Option<()> {
        let ["would" | "could" | "will" | "do", "you", verb, rest @ ..] = words else {
            return None;
        };
        if !action(verb) && !matches!(*verb, "bring" | "pack") {
            return None;
        }
        let at = rest.iter().position(|w| *w == "or")?;
        let (left, a) = phrase(&rest[..at])?;
        let (right, b) = phrase(&rest[at + 1..])?;
        let (vessel, contents) = match (a, b) {
            (Some(v), None) => (v, left.head.clone()),
            (None, Some(v)) => (v, right.head.clone()),
            _ => return None,
        };
        if left.head == right.head || vessel == left.head || vessel == right.head {
            return None;
        }
        let mut next = Self::default();
        for role in [&left, &right] {
            next.needs
                .entry(role.clone())
                .or_default()
                .insert(role.head.clone(), turn);
        }
        next.offer = Some(Offer {
            left,
            right,
            item: None,
            turn,
        });
        next.packed = Some(Packed {
            vessel,
            contents,
            concern: None,
            relation: None,
        });
        *self = next;
        Some(())
    }

    pub(super) fn packed_statement(&mut self, body: &str, turn: u64) -> Option<()> {
        let o = self.offer.as_ref()?;
        let p = self.packed.as_mut()?;
        let (repair, body) = body
            .strip_prefix("actually, ")
            .map_or((false, body), |s| (true, s));
        let words = body
            .strip_suffix(", though")
            .unwrap_or(body)
            .split_whitespace()
            .collect::<Vec<_>>();
        match words.as_slice() {
            // "A picture of fruit" does not require fruit in stock.
            // Bind the complement only to an explicitly reported use.
            ["we", "use", "the", v, "to", "carry" | "hold" | "store" | "transport", c]
            | ["we", "carry" | "store" | "transport", c, "in", "the", v]
                if *v == p.vessel && *c == p.contents =>
            {
                let role = if o.left.head == *c { &o.left } else { &o.right };
                *self.needs.get_mut(role)?.get_mut(*c)? = turn;
                p.relation = Some(turn);
            }
            [h, "sounds" | "sound", "good" | "fine" | "great"]
                if !repair && (*h == o.left.head || *h == o.right.head) => {}
            ["i" | "we", "found" | "noticed" | "saw", "a", problem, "in" | "on", "the", v]
            | ["i" | "we", "just", "found" | "noticed" | "saw", "a", problem, "in" | "on", "the", v]
            | ["the", v, "has", "a", problem]
                if *v == p.vessel && noun(problem) =>
            {
                p.concern = Some(turn);
            }
            ["we", "can", "still", "use", "the", v] | ["we", "can", "use", "the", v]
                if *v == p.vessel && p.concern.is_some() =>
            {
                p.concern = None;
            }
            ["we", "have", "another", v] if *v == p.vessel && p.concern.is_some() => {}
            ["we", "have", rest @ ..] => {
                let (yes, items) = rest
                    .strip_prefix(&["no"])
                    .map_or((true, rest), |s| (false, s));
                let [word] = items else { return None };
                if *word != o.left.head && *word != o.right.head {
                    return None;
                }
                self.inventory(Owner::Group, items, yes, repair, turn)?;
            }
            _ => return None,
        }
        Some(())
    }
    pub(super) fn concern(&self) -> Option<(&str, &str, u64)> {
        let p = self.packed.as_ref()?;
        // The incident and an unresolved relation are different gaps.
        // Resolving either must not resolve the other.
        let source = match (p.concern, p.relation) {
            (Some(turn), _) => turn,
            (None, None) => self.offer.as_ref()?.turn,
            (None, Some(_)) => return None,
        };
        Some((&p.contents, &p.vessel, source))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attachment_is_local_and_cannot_supply_a_verdict() {
        for intro in [
            "",
            "I'm excited we're leaving. ",
            "I'm glad we're going too. ",
        ] {
            for offer in [
                "Would you take a flask of coffee or rolls?",
                "Could you bring rolls or a flask of coffee?",
            ] {
                for (observation, active) in [
                    (
                        "Coffee sounds fine. I just noticed a crack in the flask, though.",
                        true,
                    ),
                    ("The flask has a dent.", true),
                    ("I saw a mark on the flask.", true),
                    ("I found a crack in the plate.", false),
                    ("I found a crack in the flask. Keep that private.", false),
                    ("I never saw a crack in the flask.", false),
                    ("I saw a crack in the flask. We changed the subject.", false),
                    ("I saw a crack in the flask. We have another flask.", true),
                    (
                        "I saw a crack in the flask. We have coffee. We have no rolls.",
                        true,
                    ),
                    (
                        "I saw a crack in the flask. We have no coffee. We have rolls.",
                        true,
                    ),
                ] {
                    let mut d = Decision::default();
                    d.advance(&format!("{intro}{offer}"), 1);
                    assert!(d.pair().is_some());
                    d.advance(observation, 2);
                    d.advance("What should we take instead?", 3);
                    assert_eq!(d.pair().is_some(), active, "{observation}");
                    assert_eq!(
                        d.gaps(),
                        if active {
                            vec![("coffee", "flask", 2)]
                        } else {
                            vec![]
                        }
                    );
                    assert_eq!(d.proof(), None);
                }
            }
        }
    }
    #[test]
    fn explicit_resolution_reopens_comparison_without_inventing_stock() {
        let mut d = Decision::default();
        d.advance("Would you bring biscuits or a bottle of water?", 1);
        d.advance("The bottle has a crack. What should we pack instead?", 2);
        assert_eq!(d.gaps(), vec![("water", "bottle", 2)]);
        d.advance(
            "We carry water in the bottle. We can still use the bottle. What should we pack instead?",
            3,
        );
        assert_eq!(d.proof(), None);
        assert_eq!(
            d.gaps(),
            vec![("biscuits", "biscuits", 1), ("water", "water", 3)]
        );
        d.advance(
            "We have water. We have no biscuits. Which would you choose?",
            4,
        );
        assert_eq!(d.proof(), Some(("water", 1, vec![1, 4, 3, 4])));
        d.advance("The bottle has a hole. What should we take instead?", 5);
        assert_eq!(d.proof(), None);
        assert_eq!(d.gaps(), vec![("water", "bottle", 5)]);
    }
    #[test]
    fn reject_uncertain_or_unbound_offers_and_reset_on_replacement() {
        for offer in [
            "Would you pack a tin of beans or a box of rice?",
            "Would you pack a tin of beans or beans?",
            "Would you pack a tin of beans or tin?",
            "Would you pack a tin of beans or some?",
            "I'm not happy we're leaving. Would you bring a tin of beans or rice?",
            "You asked me. Would you bring a tin of beans or rice?",
            "Would you bring a tin of beans or rice? Never mind.",
        ] {
            let mut d = Decision::default();
            d.advance(offer, 1);
            assert!(d.pair().is_none(), "{offer}");
        }
        let mut d = Decision::default();
        d.advance("Would you pack a tin of beans or rice?", 1);
        d.advance(
            "We use the tin to store beans. We have beans. We have no rice. What could we take instead?",
            2,
        );
        assert_eq!(d.proof(), Some(("beans", 1, vec![2, 2, 1, 2])));
        d.advance("Would you bring rice or a box of beans?", 3);
        assert_eq!(d.proof(), None);
        d.advance("The tin has a hole. What should we bring instead?", 4);
        assert_eq!(d.pair(), None);
    }

    #[test]
    fn possession_does_not_identify_the_relation() {
        for (description, ok) in [
            ("We store coins in the chest.", true),
            ("We use the chest to hold coins.", true),
            ("We transport coins in the chest.", true),
            ("We use the chest to carry stamps.", false),
            ("We store coins in the drawer.", false),
            ("We might store coins in the chest.", false),
            ("We never store coins in the chest.", false),
            ("They store coins in the chest.", false),
            ("We can still use the chest.", false),
        ] {
            let mut d = Decision::default();
            d.advance("Would you take a chest of coins or rings?", 1);
            d.advance(
                "We have coins. We have no rings. What should we pack instead?",
                2,
            );
            assert_eq!(d.proof(), None);
            assert_eq!(d.gaps(), vec![("coins", "chest", 1)]);
            d.advance(description, 3);
            d.advance("Which would you choose?", 4);
            assert_eq!(
                d.proof(),
                ok.then_some(("coins", 1, vec![3, 2, 1, 2])),
                "{description}"
            );
        }
    }
}
