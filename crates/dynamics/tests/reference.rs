//! Worked examples in docs/vadugwi.md, sections 8, 9 and 11.
use clanker_dynamics::{express, receive, solve, Params, Reach};
use clanker_vadugwi::Vadugwi;

#[test]
fn same_utterance_distinct_perspectives_and_inverse_target() {
    let p = Params::default();
    let neutral = Vadugwi::NEUTRAL;
    let message = Vadugwi::from_bytes([196, 144, 144, 0, 160, 184, 170]);
    let landed = Vadugwi::from_bytes([203, 145, 145, 0, 161, 185, 163]);
    let home = Vadugwi::from_bytes([152, 128, 140, 0, 142, 144, 128]);
    let speaker = express(neutral, message, &p);
    assert_eq!(speaker.to_bytes(), [155, 134, 134, 0, 141, 150, 145]);
    let listener = receive(neutral, message, &p);
    assert_eq!(listener.to_bytes(), [155, 134, 135, 0, 141, 139, 128]);
    let own = receive(home, landed, &p.clone().with_outlook(0.75));
    assert_eq!(own.to_bytes(), [172, 135, 144, 0, 150, 153, 128]);

    let aim = Vadugwi::from_bytes([155, 128, 140, 0, 142, 150, 128]);
    let weights = [1., 1., 1., 1., 1., 1., 0.];
    let best = solve(speaker, aim, &weights, &Reach::ENGINE, &p);
    assert_eq!(best.message.to_bytes(), [155, 119, 186, 0, 157, 177, 30]);
    assert!((best.cost - 0.007854265787198).abs() < 1e-12);
    let expected = [155., 128.0882, 139.9971, 0., 141.9934, 150.0040, 145.];
    for (actual, shown) in best.outcome.iter().zip(expected) {
        assert!((actual - shown).abs() < 0.00005);
    }
}
