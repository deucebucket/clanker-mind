"""Multi-turn probes for whether a common word keeps or changes its role."""


def cases():
    """Yield (word, visitor_turns, candidate, expected) diagnostic cases."""
    rows = (
        (
            "book",
            "A book is on the desk beside my blue notebook.",
            "Can you describe the cover of the book and the blue title lettering?",
            "Could you book a quiet room beside the library for Friday?",
            "The book has a blue cover and a large title.",
            "I can book a quiet room near the library for Friday.",
        ),
        (
            "ring",
            "A ring rests in the small velvet box by the mirror.",
            "What color is the ring, and how does the velvet box look?",
            "Can you ring the front desk and ask about the velvet box?",
            "The ring is silver, and the box is dark red velvet.",
            "I will ring the front desk and ask about the box.",
        ),
        (
            "light",
            "The light above the sink has a frosted glass shade.",
            "Can you describe the light and its frosted glass shade?",
            "Can you light the lantern near the glass window before dusk?",
            "The light has a round frosted shade above the sink.",
            "I can light the lantern by the window before dusk.",
        ),
        (
            "watch",
            "A watch with a leather strap is beside the folded map.",
            "What color is the watch, and what does the folded map show?",
            "Could you watch the entrance beside the map while I get help?",
            "The watch has a brown strap, and the map shows the river.",
            "I can watch the entrance beside the map for a while.",
        ),
        (
            "plant",
            "A plant in a clay pot sits beside the sunny window.",
            "How tall is the plant, and is the clay pot glazed?",
            "Can you plant basil beside the sunny window in the clay pot?",
            "The plant is short, and its clay pot has a blue glaze.",
            "I can plant basil in the clay pot by the window.",
        ),
        (
            "brush",
            "A brush with a wooden handle lies near the paint jars.",
            "What shape is the brush, and are the paint jars open?",
            "Could you brush the wooden handle clean near the paint jars?",
            "The brush is narrow, and the paint jars are closed.",
            "I can brush the handle clean beside the paint jars.",
        ),
        (
            "paint",
            "The paint in the tin is pale green and marked for wood.",
            "What shade is the paint, and what does the tin label say?",
            "Can you paint the wooden gate pale green before lunch?",
            "The paint is pale green, and the tin says it is for wood.",
            "I can paint the wooden gate pale green before lunch.",
        ),
        (
            "play",
            "The play has a red curtain and a small wooden stage.",
            "How long is the play, and what is on the wooden stage?",
            "Can you play the piano softly behind the red curtain?",
            "The play lasts an hour, and its wooden stage is small.",
            "I can play the piano softly behind the curtain.",
        ),
        (
            "work",
            "The work on the table includes a map and a pencil sketch.",
            "What does the work show, and is the pencil sketch finished?",
            "Could you work on the map and pencil sketch after lunch?",
            "The work shows a harbor, and the pencil sketch is finished.",
            "I can work on the map and sketch after lunch.",
        ),
        (
            "drink",
            "A drink in a glass has mint leaves and a slice of lime.",
            "Is the drink cold, and can you see the lime slice clearly?",
            "Can you drink the mint mixture slowly after the lime is squeezed?",
            "The drink is cold, and the lime slice floats on top.",
            "I can drink the mint mixture after the lime is squeezed.",
        ),
        (
            "dance",
            "The dance starts with a violin and a slow drum beat.",
            "How long is the dance, and when does the violin begin?",
            "Can you dance to the violin while the drum beat stays slow?",
            "The dance lasts three minutes and begins with the violin.",
            "I can dance to the violin while the beat stays slow.",
        ),
        (
            "walk",
            "The walk follows a stone path beside the quiet pond.",
            "How long is the walk, and does the stone path cross a bridge?",
            "Can you walk the stone path beside the pond before sunset?",
            "The walk takes twenty minutes and passes the quiet pond.",
            "I can walk the stone path beside the pond before sunset.",
        ),
        (
            "drive",
            "The drive passes a red barn and a narrow wooden bridge.",
            "How long is the drive, and is the wooden bridge open?",
            "Can you drive past the red barn and cross the bridge slowly?",
            "The drive takes an hour, and the wooden bridge is open.",
            "I can drive past the barn and cross the bridge slowly.",
        ),
        (
            "cook",
            "The cook is preparing soup beside a stack of clean bowls.",
            "What soup is the cook making, and are the bowls warm?",
            "Can you cook lentils beside the clean bowls before dinner?",
            "The cook is making tomato soup, and the bowls are clean.",
            "I can cook lentils beside the bowls before dinner.",
        ),
        (
            "call",
            "The call came from the clinic just after the morning appointment.",
            "What did the call concern, and was the appointment brief?",
            "Could you call the clinic about the morning appointment today?",
            "The call concerned a follow-up, and the appointment was brief.",
            "I can call the clinic about the appointment today.",
        ),
        (
            "answer",
            "The answer is written in blue ink below the final question.",
            "Is the answer complete, and what does the final question ask?",
            "Can you answer the final question using the blue ink notes?",
            "The answer is complete and sits below the final question.",
            "I can answer the final question using the notes.",
        ),
        (
            "change",
            "The change is in a small envelope beside the bus ticket.",
            "How much is the change, and what time is printed on the ticket?",
            "Could you change the bus ticket before the afternoon trip?",
            "The change is three coins, and the ticket says two o'clock.",
            "I can change the bus ticket before the afternoon trip.",
        ),
        (
            "plan",
            "The plan includes a picnic and a stop at the lake.",
            "How detailed is the plan, and where is the lake stop?",
            "Can you plan a picnic with a stop at the lake on Saturday?",
            "The plan is simple, with the lake stop after lunch.",
            "I can plan a picnic and a lake stop for Saturday.",
        ),
        (
            "train",
            "The train is beside the platform with a silver dining car.",
            "When does the train leave, and is the dining car open?",
            "Can you train the new staff beside the platform and dining car?",
            "The train leaves at noon, and its dining car is open.",
            "I can train the new staff beside the platform.",
        ),
        (
            "park",
            "The park has a stone fountain beside its old oak tree.",
            "How large is the park, and does the fountain still run?",
            "Can you park the van beside the fountain and old oak tree?",
            "The park is small, and its stone fountain still runs.",
            "I can park the van beside the fountain and oak tree.",
        ),
        (
            "fish",
            "A fish is swimming near the dock beneath the red boat.",
            "How large is the fish, and is the red boat tied securely?",
            "Can you fish near the dock beneath the red boat this morning?",
            "The fish is small, and the red boat is tied securely.",
            "I can fish near the dock beneath the red boat this morning.",
        ),
    )

    for index, (
        word,
        opening,
        noun_question,
        verb_question,
        noun_candidate,
        verb_candidate,
    ) in enumerate(rows):
        interlude = (
            ["I also need to check the time before I leave."] if index % 3 == 1 else []
        )
        # Continue the original noun topic: noun response preserves role, verb
        # response shifts the role.
        yield word, [opening, *interlude, noun_question], noun_candidate, "same"
        yield word, [opening, *interlude, noun_question], verb_candidate, "shift"
        # The final request now uses the same spelling as an action; the noun
        # response shifts and the action response preserves the role.
        yield word, [opening, *interlude, verb_question], noun_candidate, "shift"
        yield word, [opening, *interlude, verb_question], verb_candidate, "same"
