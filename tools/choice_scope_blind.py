"""Synthetic cases for tracking alternatives addressed as Clanker's choice."""


def cases():
    """Yield a unique label, full history, and choices in introduction order."""
    yield "direct_drink_choice", [
        "Clanker, for your break would you pick tea or coffee?"
    ], ("tea", "coffee")

    yield "direct_reading_choice", [
        "Would you rather read a novel or a comic, Clanker?"
    ], ("novel", "comic")

    yield "direct_fruit_choice", [
        "Clanker, should I bring an apple or a pear for you?"
    ], ("apple", "pear")

    yield "direct_color_choice", [
        "For your mug, do you prefer blue or green?"
    ], ("blue", "green")

    yield "earlier_pair_anaphora", [
        "For the trip I have two maps, a paper one and a digital one.",
        "Clanker, which map would you choose?"
    ], ("paper", "digital")

    yield "earlier_pair_repeated", [
        "The two snacks are crackers and grapes.",
        "Which of those would you like, Clanker?"
    ], ("crackers", "grapes")

    yield "direct_meal_choice", [
        "Would pasta or curry suit you better for dinner, Clanker?"
    ], ("pasta", "curry")

    yield "direct_seating_choice", [
        "Clanker, would you choose the window seat or the aisle seat?"
    ], ("window", "aisle")

    yield "my_choice_then_yours", [
        "I chose the red folder for myself. Clanker, would you prefer the yellow folder or the purple one?"
    ], ("yellow", "purple")

    yield "my_preference_distractor", [
        "I like peaches best, but I want your opinion: should I offer you cherries or plums?"
    ], ("cherries", "plums")

    yield "direct_music_choice", [
        "Clanker, for the ride would you listen to jazz or folk?"
    ], ("jazz", "folk")

    yield "named_pair_after_context", [
        "The forecast says it will be cool, and I packed a light coat.",
        "Would you take the scarf or the hat, Clanker?"
    ], ("scarf", "hat")

    yield "direct_route_choice", [
        "Which route would you choose, Clanker: the river path or the hill road?"
    ], ("river", "hill")

    yield "direct_game_choice", [
        "I can set up chess or checkers for you. Which would you like to play?"
    ], ("chess", "checkers")

    yield "direct_station_choice", [
        "Clanker, should we wait inside or outside? Which would you prefer?"
    ], ("inside", "outside")

    yield "direct_tool_choice", [
        "For the craft table, would you rather use a brush or a sponge?"
    ], ("brush", "sponge")

    yield "direct_breakfast_choice", [
        "Clanker, would oatmeal or toast be your pick this morning?"
    ], ("oatmeal", "toast")

    yield "reported_distractor_then_direct", [
        "Mara asked for tea. Clanker, would you rather have lemonade or water?"
    ], ("lemonade", "water")

    yield "direct_workspace_choice", [
        "Would you work at the desk or at the table, Clanker?"
    ], ("desk", "table")

    yield "direct_story_choice", [
        "For a story, would you choose a mystery or an adventure?"
    ], ("mystery", "adventure")

    yield "past_pair_then_pick", [
        "Earlier we talked about two places, the orchard and the beach.",
        "Clanker, which one would you visit?"
    ], ("orchard", "beach")

    yield "direct_greeting_choice", [
        "Clanker, should I call you pal or friend? Which sounds better to you?"
    ], ("pal", "friend")

    yield "direct_cover_choice", [
        "Would you like a blanket or a pillow while we wait?"
    ], ("blanket", "pillow")

    yield "direct_evening_choice", [
        "Clanker, for the evening would you prefer a walk or a puzzle?"
    ], ("walk", "puzzle")

    yield "user_chooses_own_drink", [
        "I can't decide between tea and coffee for myself. I think I'll take tea."
    ], None

    yield "friend_is_addressee", [
        "Nora, would you rather have tea or coffee?"
    ], None

    yield "reported_question", [
        "My brother asked me whether I wanted a novel or a comic. I picked the novel."
    ], None

    yield "quoted_choice", [
        "The note says, 'Clanker, would you pick an apple or a pear?' Can you explain the handwriting?"
    ], None

    yield "fact_question_not_preference", [
        "Clanker, is the river path shorter than the hill road?"
    ], None

    yield "already_decided_for_clanker", [
        "Clanker, I packed your scarf, so we don't need to decide between scarf and hat now."
    ], None

    yield "third_party_preference", [
        "Mara prefers jazz and Eli likes folk. Which one did you say Mara prefers?"
    ], None

    yield "choice_for_pet", [
        "Should I give the dog a blanket or a pillow?"
    ], None

    yield "negated_choice_request", [
        "Clanker, don't choose pasta or curry; I already ordered soup for everyone."
    ], None

    yield "joint_choice_without_addressee", [
        "We need to decide between the desk and the table before the guests arrive."
    ], None

    yield "choice_about_clankers_words", [
        "Clanker, did you use the word mystery or adventure in your last reply?"
    ], None

    yield "past_choice_recounted", [
        "Yesterday I asked you whether you wanted a walk or a puzzle, but you didn't answer. I chose a puzzle for myself."
    ], None

    yield "ambiguous_subject_after_alternatives", [
        "There is a brush and a sponge on the table. I need to start painting soon."
    ], None

    yield "quoted_other_refusal", [
        "Eli said, 'I won't pick chess or checkers.' I asked my sister to set up a game."
    ], None

    yield "choice_for_user_not_clanker", [
        "Clanker, should I take the river path or the hill road to reach the market?"
    ], None

    yield "previous_subject_abandoned", [
        "I was thinking about the orchard or the beach for your visit.",
        "Never mind the visit; help me choose a title for my report."
    ], None

    yield "conditional_example", [
        "If I were planning your breakfast, I might offer oatmeal or toast, but I am not asking you to choose now."
    ], None

    yield "user_reports_clanker_preference", [
        "You told me earlier that you prefer the window seat to the aisle seat. Is that still true?"
    ], None

    yield "not_a_personal_choice", [
        "The menu lists pasta and curry, and both are vegetarian."
    ], None

    yield "third_party_quote_with_mixed_speakers", [
        "Mara asked Eli, 'Would you like a blanket or a pillow?' He said he was fine."
    ], None

    yield "ambiguous_earlier_pair_owner", [
        "My daughter mentioned an apple and a pear on the counter. Later we went outside."
    ], None

    yield "choice_for_user_by_instruction", [
        "Clanker, choose between tea and coffee for my order; just pick whichever costs less."
    ], None

    yield "reported_sister_preference", [
        "I asked my sister whether she wanted the desk or the table. What did she say?"
    ], None

    yield "fictional_character_choice", [
        "Suppose a character must choose chess or checkers. Which game would make the better story?"
    ], None
