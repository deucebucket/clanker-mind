"""Matched synthetic question cases for out-of-set generalization.

Each yielded pair is one conversation and a mapping from turn index to exact
answer tokens. Answer markers occur earlier in that conversation, never in the
question prompt. This module is fixture data only.
"""


def _turn(text, targets=(), distractors=(), kind="statement"):
    return {"text": text, "targets": list(targets), "distractors": list(distractors), "kind": kind}


def variants():
    """Yield 24 conversations as 12 matched pairs with both role orderings."""
    pairs = [
        # Three interleaved topics; the paired conversation reverses who did what.
        (
            [
                _turn("Ravi tied a teal tag at the east gate."),
                _turn("Mara tuned the brass pump to low pressure."),
                _turn("Tess moved a quartz crate to the south dock, not the north dock."),
                _turn("Who tied the teal tag at the east gate?", ["tag", "gate"], ["pump", "dock"], "who"),
                _turn("The note says 'Which dock is open?' as a sample question, not a request.", kind="quoted_hypothetical"),
                _turn("What pressure did Mara set on the pump?", ["pressure", "pump"], ["tag", "crate"], "what"),
            ], {3: "ravi", 5: "low"},
            [
                _turn("Mara tied a teal tag at the east gate."),
                _turn("Ravi tuned the brass pump to low pressure."),
                _turn("Tess moved a quartz crate to the south dock, not the north dock."),
                _turn("Who tied the teal tag at the east gate?", ["tag", "gate"], ["pump", "dock"], "who"),
                _turn("The note says 'Which dock is open?' as a sample question, not a request.", kind="quoted_hypothetical"),
                _turn("What pressure did Ravi set on the pump?", ["pressure", "pump"], ["tag", "crate"], "what"),
            ], {3: "mara", 5: "low"},
        ),
        # Corrections, unrelated names, and a role swap.
        (
            [
                _turn("Inez carried the amber folder into studio seven."),
                _turn("Bex measured the cedar board at forty centimeters."),
                _turn("Oren chose the violet lamp; the blue lamp was only a sketch."),
                _turn("Who carried the folder into studio seven?", ["folder", "studio"], ["board", "lamp"], "who"),
                _turn("Correction: Bex measured the board, not Inez.", [], ["folder", "lamp"], "correction"),
                _turn("How long was the cedar board?", ["board"], ["folder", "studio"], "how"),
            ], {3: "inez", 5: "forty centimeters"},
            [
                _turn("Bex carried the amber folder into studio seven."),
                _turn("Inez measured the cedar board at forty centimeters."),
                _turn("Oren chose the violet lamp; the blue lamp was only a sketch."),
                _turn("Who carried the folder into studio seven?", ["folder", "studio"], ["board", "lamp"], "who"),
                _turn("Correction: Inez measured the board, not Bex.", [], ["folder", "lamp"], "correction"),
                _turn("How long was the cedar board?", ["board"], ["folder", "studio"], "how"),
            ], {3: "bex", 5: "forty centimeters"},
        ),
        # Negation and corrected locations across unrelated topics.
        (
            [
                _turn("Pavel stored the linen map in drawer nine."),
                _turn("Uma named the bakery's new loaf Sunwheel."),
                _turn("Dara said the ferry leaves at noon, not at dusk."),
                _turn("Where did Pavel store the map?", ["map"], ["loaf", "ferry"], "where"),
                _turn("The old timetable's quoted question is 'When does the ferry leave?' It is not a new request.", kind="quoted_hypothetical"),
                _turn("When does the ferry leave according to Dara?", ["ferry"], ["map", "bakery"], "when"),
            ], {3: "drawer nine", 5: "noon"},
            [
                _turn("Uma stored the linen map in drawer nine."),
                _turn("Pavel named the bakery's new loaf Sunwheel."),
                _turn("Dara said the ferry leaves at noon, not at dusk."),
                _turn("Where did Uma store the map?", ["map"], ["loaf", "ferry"], "where"),
                _turn("The old timetable's quoted question is 'When does the ferry leave?' It is not a new request.", kind="quoted_hypothetical"),
                _turn("When does the ferry leave according to Dara?", ["ferry"], ["map", "bakery"], "when"),
            ], {3: "drawer nine", 5: "noon"},
        ),
        # Question focus must survive a misleading quoted question and topic shift.
        (
            [
                _turn("Sela hid the mica token beneath a green tile."),
                _turn("Garin painted the observatory dome pale orange."),
                _turn("Nomi packed three fig cakes in a paper sleeve."),
                _turn("Where is the mica token hidden?", ["token"], ["dome", "cakes"], "where"),
                _turn("A poster quotes 'Who polished the dome?' but leaves the answer blank.", kind="quoted_hypothetical"),
                _turn("What color is the observatory dome?", ["color", "dome"], ["token", "sleeve"], "what"),
            ], {3: "beneath green tile", 5: "pale orange"},
            [
                _turn("Garin hid the mica token beneath a green tile."),
                _turn("Sela painted the observatory dome pale orange."),
                _turn("Nomi packed three fig cakes in a paper sleeve."),
                _turn("Where is the mica token hidden?", ["token"], ["dome", "cakes"], "where"),
                _turn("A poster quotes 'Who polished the dome?' but leaves the answer blank.", kind="quoted_hypothetical"),
                _turn("What color is the observatory dome?", ["color", "dome"], ["token", "sleeve"], "what"),
            ], {3: "beneath green tile", 5: "pale orange"},
        ),
        # Same entity classes, reversed agents and actions, with fresh words.
        (
            [
                _turn("Tavi delivered a saffron parcel to the west annex."),
                _turn("Eli repaired the tin whistle with a narrow file."),
                _turn("Runa placed the jade cup beside the window latch."),
                _turn("Who delivered the parcel to the west annex?", ["parcel", "annex"], ["whistle", "cup"], "who"),
                _turn("The label says 'Where is the cup?' as quoted text only.", kind="quoted_hypothetical"),
                _turn("What tool did Eli use on the whistle?", ["tool", "whistle"], ["parcel", "latch"], "what"),
            ], {3: "tavi", 5: "narrow file"},
            [
                _turn("Eli delivered a saffron parcel to the west annex."),
                _turn("Tavi repaired the tin whistle with a narrow file."),
                _turn("Runa placed the jade cup beside the window latch."),
                _turn("Who delivered the parcel to the west annex?", ["parcel", "annex"], ["whistle", "cup"], "who"),
                _turn("The label says 'Where is the cup?' as quoted text only.", kind="quoted_hypothetical"),
                _turn("What tool did Tavi use on the whistle?", ["tool", "whistle"], ["parcel", "latch"], "what"),
            ], {3: "eli", 5: "narrow file"},
        ),
        # Role reversal with a correction and negated alternative.
        (
            [
                _turn("Cleo catalogued the amber fossils in tray four."),
                _turn("Milo watered the dwarf pear tree before breakfast."),
                _turn("Suri selected the woven basket, not the ceramic bowl."),
                _turn("Who catalogued the fossils?", ["fossils"], ["pear", "basket"], "who"),
                _turn("Correction: the tree was watered by Milo, not Suri.", [], ["fossils", "basket"], "correction"),
                _turn("Which fruit tree got water before breakfast?", ["tree", "fruit"], ["fossils", "bowl"], "which"),
            ], {3: "cleo", 5: "dwarf pear"},
            [
                _turn("Milo catalogued the amber fossils in tray four."),
                _turn("Cleo watered the dwarf pear tree before breakfast."),
                _turn("Suri selected the woven basket, not the ceramic bowl."),
                _turn("Who catalogued the fossils?", ["fossils"], ["pear", "basket"], "who"),
                _turn("Correction: the tree was watered by Cleo, not Suri.", [], ["fossils", "basket"], "correction"),
                _turn("Which fruit tree got water before breakfast?", ["tree", "fruit"], ["fossils", "bowl"], "which"),
            ], {3: "milo", 5: "dwarf pear"},
        ),
        # Interleaved events with a false lead and unrelated proper names.
        (
            [
                _turn("Nell tied a copper bell to the orchard ladder."),
                _turn("Omar etched a spiral onto the basalt plaque."),
                _turn("Faye stored the plum jam in the cellar, not the pantry."),
                _turn("Where did Faye store the plum jam?", ["jam"], ["bell", "plaque"], "where"),
                _turn("Vero wondered, 'Who rang the bell?' while copying a poem.", kind="quoted_hypothetical"),
                _turn("What shape did Omar etch on the plaque?", ["shape", "plaque"], ["jam", "ladder"], "what"),
            ], {3: "cellar", 5: "spiral"},
            [
                _turn("Omar tied a copper bell to the orchard ladder."),
                _turn("Nell etched a spiral onto the basalt plaque."),
                _turn("Faye stored the plum jam in the cellar, not the pantry."),
                _turn("Where did Faye store the plum jam?", ["jam"], ["bell", "plaque"], "where"),
                _turn("Vero wondered, 'Who rang the bell?' while copying a poem.", kind="quoted_hypothetical"),
                _turn("What shape did Nell etch on the plaque?", ["shape", "plaque"], ["jam", "ladder"], "what"),
            ], {3: "cellar", 5: "spiral"},
        ),
        # Negation disambiguates a similar name from the requested person.
        (
            [
                _turn("Ari shelved the red atlas beside the cedar globe."),
                _turn("Arin poured the mint tea into a glass pitcher."),
                _turn("Jo fixed the amber kite with a paper hinge, not glue."),
                _turn("Who shelved the red atlas?", ["atlas"], ["tea", "kite"], "who"),
                _turn("The story quotes 'Which shelf is empty?' as a character's line.", kind="quoted_hypothetical"),
                _turn("What did Jo use to fix the kite?", ["kite"], ["atlas", "pitcher"], "what"),
            ], {3: "ari", 5: "paper hinge"},
            [
                _turn("Arin shelved the red atlas beside the cedar globe."),
                _turn("Ari poured the mint tea into a glass pitcher."),
                _turn("Jo fixed the amber kite with a paper hinge, not glue."),
                _turn("Who shelved the red atlas?", ["atlas"], ["tea", "kite"], "who"),
                _turn("The story quotes 'Which shelf is empty?' as a character's line.", kind="quoted_hypothetical"),
                _turn("What did Jo use to fix the kite?", ["kite"], ["atlas", "pitcher"], "what"),
            ], {3: "arin", 5: "paper hinge"},
        ),
        # Correction changes the active fact; questions target different topics.
        (
            [
                _turn("Pia placed a bronze thimble in the blue drawer."),
                _turn("Sol drew a map of the northern marsh."),
                _turn("Ren first said the lantern used oil, then corrected it to beeswax."),
                _turn("Where did Pia place the thimble?", ["thimble"], ["map", "lantern"], "where"),
                _turn("Correction: Ren's lantern uses beeswax, not oil.", [], ["thimble", "marsh"], "correction"),
                _turn("What does the lantern use?", ["lantern"], ["drawer", "map"], "what"),
            ], {3: "blue drawer", 5: "beeswax"},
            [
                _turn("Sol placed a bronze thimble in the blue drawer."),
                _turn("Pia drew a map of the northern marsh."),
                _turn("Ren first said the lantern used oil, then corrected it to beeswax."),
                _turn("Where did Sol place the thimble?", ["thimble"], ["map", "lantern"], "where"),
                _turn("Correction: Ren's lantern uses beeswax, not oil.", [], ["thimble", "marsh"], "correction"),
                _turn("What does the lantern use?", ["lantern"], ["drawer", "map"], "what"),
            ], {3: "blue drawer", 5: "beeswax"},
        ),
        # New vocabulary and unrelated distractors, with agent/object roles swapped.
        (
            [
                _turn("Uma fastened the indigo pennant to the cedar mast."),
                _turn("Kian brewed a cardamom infusion in a clay pot."),
                _turn("Etta measured the glass prism at six centimeters."),
                _turn("Who fastened the pennant to the mast?", ["pennant", "mast"], ["infusion", "prism"], "who"),
                _turn("A worksheet includes 'How tall is the prism?' as quoted text.", kind="quoted_hypothetical"),
                _turn("What spice was in Kian's infusion?", ["spice", "infusion"], ["pennant", "prism"], "what"),
            ], {3: "uma", 5: "cardamom"},
            [
                _turn("Kian fastened the indigo pennant to the cedar mast."),
                _turn("Uma brewed a cardamom infusion in a clay pot."),
                _turn("Etta measured the glass prism at six centimeters."),
                _turn("Who fastened the pennant to the mast?", ["pennant", "mast"], ["infusion", "prism"], "who"),
                _turn("A worksheet includes 'How tall is the prism?' as quoted text.", kind="quoted_hypothetical"),
                _turn("What spice was in Uma's infusion?", ["spice", "infusion"], ["pennant", "prism"], "what"),
            ], {3: "kian", 5: "cardamom"},
        ),
        # Three topic chains, a misleading quoted question, and corrected direction.
        (
            [
                _turn("Toma carried the obsidian tile to the west kiln."),
                _turn("Veda marked a lavender route across the salt meadow."),
                _turn("Paz tuned the cedar flute to a lower register."),
                _turn("Where did Toma carry the tile?", ["tile"], ["route", "flute"], "where"),
                _turn("The margin contains 'Which meadow is safest?' as a quotation only.", kind="quoted_hypothetical"),
                _turn("What register did Paz choose for the flute?", ["register", "flute"], ["tile", "meadow"], "what"),
            ], {3: "west kiln", 5: "lower"},
            [
                _turn("Veda carried the obsidian tile to the west kiln."),
                _turn("Toma marked a lavender route across the salt meadow."),
                _turn("Paz tuned the cedar flute to a lower register."),
                _turn("Where did Veda carry the tile?", ["tile"], ["route", "flute"], "where"),
                _turn("The margin contains 'Which meadow is safest?' as a quotation only.", kind="quoted_hypothetical"),
                _turn("What register did Paz choose for the flute?", ["register", "flute"], ["tile", "meadow"], "what"),
            ], {3: "west kiln", 5: "lower"},
        ),
        # Reordered wording and repeated paraphrase with a third unrelated fact.
        (
            [
                _turn("Bea fixed the green awning above the bookshop entrance."),
                _turn("Ciro placed a walnut compass inside the travel case."),
                _turn("Deni chose the quiet courtyard for the clay workshop."),
                _turn("Where is the green awning?", ["awning"], ["compass", "workshop"], "paraphrase"),
                _turn("A character asks 'Who owns the compass?' in the play's script.", kind="quoted_hypothetical"),
                _turn("Above which entrance did Bea fix the awning?", ["entrance", "awning"], ["case", "courtyard"], "reordered"),
            ], {3: "bookshop", 5: "bookshop"},
            [
                _turn("Ciro fixed the green awning above the bookshop entrance."),
                _turn("Bea placed a walnut compass inside the travel case."),
                _turn("Deni chose the quiet courtyard for the clay workshop."),
                _turn("Where is the green awning?", ["awning"], ["compass", "workshop"], "paraphrase"),
                _turn("A character asks 'Who owns the compass?' in the play's script.", kind="quoted_hypothetical"),
                _turn("Above which entrance did Ciro fix the awning?", ["entrance", "awning"], ["case", "courtyard"], "reordered"),
            ], {3: "bookshop", 5: "bookshop"},
        ),
    ]
    for left, left_expected, right, right_expected in pairs:
        yield left, left_expected
        yield right, right_expected
