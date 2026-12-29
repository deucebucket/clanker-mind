"""Independent probes for common noun/verb homographs."""


def cases():
    """Yield (target_word, source_utterance, candidate_utterance, expected)."""
    examples = (
        (
            "can",
            "The can rolled beneath the kitchen table.",
            "We can meet after the library closes.",
            "A can sat beside the paint brushes.",
            "They can finish the mural before supper.",
        ),
        (
            "file",
            "The file was missing from the cabinet.",
            "Please file the receipt with the invoices.",
            "A file lay open on the clerk's desk.",
            "I file my notes by subject each month.",
        ),
        (
            "seal",
            "A seal rested on the warm rocks.",
            "Could you seal the envelope before lunch?",
            "The seal surfaced near the fishing boat.",
            "They seal each jar while it is still hot.",
        ),
        (
            "duck",
            "A duck crossed the path near the pond.",
            "You should duck when the branch swings back.",
            "The duck followed its young across the grass.",
            "Please duck under the low doorway.",
        ),
        (
            "ring",
            "Her ring slipped off while she gardened.",
            "I ring the bell whenever the delivery arrives.",
            "The ring had a tiny green stone.",
            "They ring the school bell at noon.",
        ),
        (
            "face",
            "His face appeared in the window reflection.",
            "We face the river from the upstairs room.",
            "The child's face brightened at the news.",
            "They face a difficult choice this afternoon.",
        ),
        (
            "tie",
            "A blue tie hung from the closet door.",
            "Please tie the parcel with a piece of string.",
            "His tie matched the color of the curtains.",
            "They tie each bundle before loading the cart.",
        ),
        (
            "table",
            "The table stood beside the wide window.",
            "We table the proposal until the next meeting.",
            "A table near the entrance held fresh maps.",
            "The committee will table the motion tomorrow.",
        ),
        (
            "hand",
            "Her hand rested on the wooden rail.",
            "Would you hand the notes to the new teacher?",
            "A hand reached through the open curtain.",
            "They hand every visitor a printed schedule.",
        ),
        (
            "head",
            "The child rested her head against the pillow.",
            "We head toward the station after breakfast.",
            "His head appeared above the garden wall.",
            "They head west when the road forks.",
        ),
        (
            "floor",
            "The floor creaked beneath the old rug.",
            "Please floor the attic before winter arrives.",
            "A floor of pale stone covered the hallway.",
            "The builders floor the studio this week.",
        ),
        (
            "sail",
            "A sail fluttered above the quiet harbor.",
            "We sail around the island every summer.",
            "The sail caught a steady breeze at dawn.",
            "They sail before the afternoon wind fades.",
        ),
        (
            "match",
            "The match ended with a close score.",
            "Can you match the lid to the right jar?",
            "A match was scheduled for Saturday morning.",
            "The paint colors match under daylight.",
        ),
        (
            "wave",
            "A wave broke softly along the shore.",
            "Please wave when you reach the corner.",
            "The wave carried a shell toward the sand.",
            "They wave to the neighbors from the porch.",
        ),
        (
            "rock",
            "A rock blocked the narrow garden path.",
            "I rock the cradle until the baby settles.",
            "The rock had a stripe of white quartz.",
            "They rock the boat gently near the dock.",
        ),
        (
            "chair",
            "The chair faced the small fireplace.",
            "Rita will chair the planning group this year.",
            "A chair was left beside the piano.",
            "They chair the discussion after lunch.",
        ),
        (
            "charge",
            "The charge appeared at the bottom of the bill.",
            "Could you charge the tablet before we leave?",
            "A small charge covered the delivery cost.",
            "They charge the batteries overnight.",
        ),
        (
            "check",
            "A check arrived in the mail yesterday.",
            "Please check the oven before you go.",
            "The check covered the repair bill.",
            "I check the greenhouse every evening.",
        ),
        (
            "store",
            "The store closes early on Sundays.",
            "We store the winter coats in the attic.",
            "A store near the station sells fresh bread.",
            "They store extra chairs behind the stage.",
        ),
        (
            "board",
            "The board leaned against the garden shed.",
            "We board the train at the north entrance.",
            "A board covered the broken window.",
            "They board the ferry before sunset.",
        ),
        (
            "point",
            "A point on the map marked the campsite.",
            "Could you point toward the nearest bridge?",
            "The point of the pencil snapped away.",
            "I point to the second paragraph for context.",
        ),
        (
            "copy",
            "The copy was waiting beside the printer.",
            "Please copy the address onto the label.",
            "A copy of the menu was on each table.",
            "They copy the files before updating the laptop.",
        ),
        (
            "mark",
            "A mark remained on the painted wall.",
            "We mark the trail with bright orange flags.",
            "The mark looked like a tiny crescent.",
            "They mark each finished page with a pencil.",
        ),
        (
            "offer",
            "The offer expired before the weekend.",
            "Would you offer the guest a cup of tea?",
            "Their offer included a place to stay.",
            "I offer help whenever the team needs it.",
        ),
    )

    for word, noun_a, verb_a, noun_b, verb_b in examples:
        yield word, noun_a, verb_a, "shift"
        yield word, verb_b, noun_b, "shift"
        yield word, noun_a, noun_b, "same"
        yield word, verb_a, verb_b, "same"

    mixed = (
        ("can", "The can was dented, but we can still use it."),
        ("file", "I file the report beside the file on my desk."),
        ("seal", "The seal watched us seal the box for shipping."),
        ("duck", "A duck made us duck beneath the low branch."),
        ("ring", "Her ring began to ring when the timer sounded."),
        ("face", "His face turned toward the face of the clock."),
        ("tie", "A tie can help tie the rolled blanket shut."),
        ("table", "The table was ready, so we table the motion."),
        ("hand", "A hand reached out to hand me the small package."),
        ("head", "Her head turned as we head toward the exit."),
        ("floor", "The floor was smooth after they floor the room."),
        ("sail", "The sail caught wind as we sail beyond the breakwater."),
    )
    for word, sentence in mixed:
        counterpart = next(entry[1] for entry in examples if entry[0] == word)
        yield word, sentence, counterpart, "mixed"
