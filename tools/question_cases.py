"""Synthetic conversations for measuring question focus coverage.

Every phrase here is written for this fixture. Targets name exact focus words
in the current request; distractors name earlier or irrelevant content.
"""


def _turn(text, targets=(), distractors=(), kind="statement"):
    return {
        "text": text,
        "targets": list(targets),
        "distractors": list(distractors),
        "kind": kind,
    }


def cases():
    sessions = [
        # Sustained object topic, then a direct request among prior details.
        [
            _turn("A copper lantern hangs beside the back door."),
            _turn("Its glass is cloudy, and the handle is wrapped in twine."),
            _turn("I found the lantern at a weekend market."),
            _turn("What is wrapped around the handle?", ["handle"], ["lantern", "glass"], "what"),
            _turn("Which part of the lantern is cloudy?", ["cloudy"], ["handle", "market"], "which"),
        ],
        # Person and role distractors from several earlier turns.
        [
            _turn("Mina repairs old radios for the neighborhood club."),
            _turn("Her brother Cal restores wooden chairs."),
            _turn("The club meets above a bakery on Alder Street."),
            _turn("Who repairs the radios?", ["radios"], ["Cal", "bakery"], "who"),
            _turn("Where does the club meet?", ["club"], ["radios", "chairs"], "where"),
        ],
        # Temporal target amid unrelated location and object details.
        [
            _turn("The kite festival moved to the eastern field this year."),
            _turn("A paper map marks the food stalls near the footbridge."),
            _turn("The opening ceremony begins just after sunrise."),
            _turn("When does the ceremony begin?", ["ceremony"], ["field", "map"], "when"),
            _turn("Which landmark is near the food stalls?", ["landmark"], ["ceremony", "sunrise"], "which"),
        ],
        # Why/how questions with non-question context and switched topic.
        [
            _turn("A small greenhouse sits behind the community hall."),
            _turn("The volunteers shade young seedlings during hot afternoons."),
            _turn("Across town, a clockmaker replaced the station bell."),
            _turn("Why do volunteers shade the seedlings?", ["volunteers", "seedlings"], ["clockmaker", "bell"], "why"),
            _turn("How did the clockmaker change the station?", ["clockmaker", "station"], ["seedlings", "greenhouse"], "how"),
        ],
        # Explicit alternatives and selection focus.
        [
            _turn("For the trip I packed a wool blanket and a canvas tarp."),
            _turn("Rain is expected near the ridge, while the valley stays dry."),
            _turn("The tarp is lighter, but the blanket keeps warmth longer."),
            _turn("Should I take the blanket or the tarp for the ridge?", ["blanket", "tarp"], ["valley", "trip"], "alternative"),
            _turn("Which option is lighter, the blanket or the tarp?", ["blanket", "tarp"], ["warmth", "rain"], "alternative"),
        ],
        # Multiple independent requests in one turn.
        [
            _turn("Niko planted mint beside the stone steps."),
            _turn("The watering can is blue and has a bent spout."),
            _turn("A sparrow visits the planter before noon."),
            _turn("Where did Niko plant the mint, and what color is the can?", ["mint", "can"], ["sparrow", "noon"], "multiple"),
            _turn("Who visits the planter, and when does it happen?", ["planter", "when"], ["mint", "can"], "multiple"),
        ],
        # Request appears immediately, then later follow-up and paraphrase.
        [
            _turn("What is the name of the train station in this story?", ["name", "station"], [], "request_first"),
            _turn("The station is called Cedar Junction."),
            _turn("A clock above the ticket window is five minutes fast."),
            _turn("Can you tell me the station name again?", ["station", "name"], ["clock", "window"], "paraphrase"),
            _turn("Which place has the fast clock?", ["place", "clock"], ["ticket", "train"], "which"),
        ],
        # Request appears only at the end of a long topic setup.
        [
            _turn("A rowboat rests in a shed behind the boathouse."),
            _turn("Its oars are painted yellow and stored on a high shelf."),
            _turn("The boathouse key hangs from a hook by the side entrance."),
            _turn("A paper tag says the boat belongs to the rowing class."),
            _turn("Where are the oars stored?", ["oars"], ["key", "tag", "rowboat"], "request_last"),
        ],
        # Same important vocabulary reappears in different word order.
        [
            _turn("The silver cup sits on a narrow shelf."),
            _turn("A shelf painter used silver paint on the cup display."),
            _turn("The display is beside a cup cabinet near the stairs."),
            _turn("Which cup is on the shelf?", ["cup", "shelf"], ["painter", "stairs"], "reordered"),
            _turn("On which shelf is the silver cup displayed?", ["shelf", "cup"], ["cabinet", "painter"], "reordered"),
        ],
        # Repeated paraphrases should retain the same focus through distractors.
        [
            _turn("The archive keeps a blue notebook in its east cabinet."),
            _turn("A red folder is stored in the west cabinet."),
            _turn("The reading room has a round table and three stools."),
            _turn("Where is the blue notebook kept?", ["notebook"], ["folder", "table"], "paraphrase"),
            _turn("In which cabinet can I find that notebook?", ["cabinet", "notebook"], ["stools", "folder"], "paraphrase"),
        ],
        # Distractor opener is irrelevant to a later, precise request.
        [
            _turn("By the way, the bakery sells plum buns on Fridays."),
            _turn("The science fair displays a crystal model near the entrance."),
            _turn("I noticed a green label underneath the model's base."),
            _turn("What is underneath the model's base?", ["model", "base"], ["bakery", "buns"], "distractor_opener"),
            _turn("Where is the crystal model displayed?", ["model"], ["label", "Friday"], "where"),
        ],
        # Referential alternatives and a question after a topic switch.
        [
            _turn("The orchard path ends at a stone well."),
            _turn("Visitors can reach the hill lookout by a wooden staircase."),
            _turn("A guide says the well is older than the orchard fence."),
            _turn("Is the well older than the fence, or is the staircase older?", ["well", "fence", "staircase"], ["lookout", "visitors"], "alternative"),
            _turn("Who can reach the hill lookout?", ["lookout"], ["well", "fence"], "who"),
        ],
        # Question focuses on a modifier rather than a repeated object word.
        [
            _turn("A parcel arrived with a square glass ornament."),
            _turn("The parcel had a purple ribbon and a handwritten label."),
            _turn("A second box contained a round wooden ornament."),
            _turn("What shape was the glass ornament?", ["shape", "ornament"], ["parcel", "ribbon"], "what"),
            _turn("Which ornament was wooden?", ["ornament"], ["glass", "label"], "which"),
        ],
        # Two switches and a last-turn request referring to recent context.
        [
            _turn("The music room has a cracked blue metronome."),
            _turn("Its tempo dial points to seventy beats per minute."),
            _turn("At lunch I bought peaches from the corner cart."),
            _turn("A poster in the hall advertises a violin recital."),
            _turn("What tempo is set on the metronome?", ["tempo", "metronome"], ["peaches", "recital"], "request_last"),
        ],
    ]

    controls = [
        _turn("The orchard gate closes at sunset.", kind="statement"),
        _turn("I wrote down the phrase 'Where is the lantern?' as an example, not a request.", kind="quoted_hypothetical"),
        _turn("The guide wondered aloud, 'Which path reaches the tower?' and kept walking.", kind="quoted_hypothetical"),
        _turn("My draft contains the sentence 'What does the bell mean?' for a grammar lesson.", kind="quoted_hypothetical"),
        _turn("A sign reads 'When will the bridge reopen?' but nobody asked me to answer it.", kind="quoted_hypothetical"),
        _turn("We are comparing the words who, what, when, and where in a worksheet.", kind="quoted_hypothetical"),
        _turn("The recipe lists pears, oats, cinnamon, and a little lemon peel.", kind="statement"),
        _turn("Please save this as a note about the red bicycle and its silver bell.", kind="imperative_no_question"),
        _turn("I do not need an answer; this paragraph only describes a quiet station.", kind="no_answer_request"),
        _turn("The title 'How Maps Change' appears on the classroom poster.", kind="quoted_hypothetical"),
        _turn("The postcard says, 'Who left the window open?' in blue ink.", kind="quoted_hypothetical"),
        _turn("A notebook records several question words without asking anything.", kind="statement"),
        _turn("The parcel is square, the ribbon is green, and the label is blank.", kind="statement"),
        _turn("I am telling you that the fountain is beside the north stairs.", kind="statement"),
        _turn("Could you keep this sentence as a quotation: 'Which cup is yours?'", kind="quoted_hypothetical"),
        _turn("The phrase 'Why does rain fall?' is printed on a toy book cover.", kind="quoted_hypothetical"),
        _turn("No response is needed; the train arrived ten minutes early.", kind="no_answer_request"),
        _turn("Our notes compare a copper key with a wooden key.", kind="statement"),
        _turn("The file name is when_where_who.txt and the folder is empty.", kind="statement"),
        _turn("A character in the play says, 'How did the lantern break?' during rehearsal.", kind="quoted_hypothetical"),
        _turn("For this turn, record that Mina repairs radios and Cal restores chairs.", kind="imperative_no_question"),
        _turn("The poster mentions a question about the ferry but does not include its wording.", kind="statement"),
        _turn("I am sharing a label that says 'What color is the flag?' as plain text.", kind="quoted_hypothetical"),
        _turn("The blue bowl remains on the lower shelf beside a folded cloth.", kind="statement"),
    ]
    sessions.extend([[control] for control in controls])
    return sessions
