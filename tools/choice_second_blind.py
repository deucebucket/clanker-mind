"""Independent second-stage holdout for tracking addressed choices."""


def cases():
    """Yield unique label, full user history, and a personal choice pair or None."""
    yield "tea_pair_survives_update", [
        "Clanker, would you prefer tea or coffee?",
        "I found the blue cups in the cabinet.",
        "Of those two drinks, which would you pick?"
    ], ("tea", "coffee")

    yield "fruit_pair_after_weather", [
        "Would you like apples or pears, Clanker?",
        "The market is open late today.",
        "Which fruit sounds better to you?"
    ], ("apples", "pears")

    yield "book_pair_after_delivery", [
        "Clanker, should I bring you a novel or a comic?",
        "The parcel arrived this morning, so the shelf is free now.",
        "Which one would you rather read?"
    ], ("novel", "comic")

    yield "music_pair_after_driver_update", [
        "Would you rather hear jazz or folk on the ride, Clanker?",
        "The driver says the road is clear.",
        "Which of those should I play for you?"
    ], ("jazz", "folk")

    yield "route_pair_after_map_update", [
        "Clanker, would you choose river or hill?",
        "I checked the map again; both routes are open.",
        "Which way would you take?"
    ], ("river", "hill")

    yield "seat_pair_after_guest_update", [
        "Would window or aisle suit you better for a seat, Clanker?",
        "Nora will meet us at the station.",
        "Of the two seats, which would you prefer?"
    ], ("window", "aisle")

    yield "game_pair_after_table_ready", [
        "Clanker, shall we set up chess or checkers for you?",
        "I cleared the small table and found all the pieces.",
        "Which game would you like?"
    ], ("chess", "checkers")

    yield "drink_pair_recalled_after_lunch", [
        "I can offer lemonade or water, Clanker; which do you want?",
        "Lunch is ready now.",
        "Would you still like one of those?"
    ], ("lemonade", "water")

    yield "color_pair_after_folder_change", [
        "Clanker, should I label this folder red or yellow?",
        "I moved the papers into a different folder.",
        "Which label color would you choose for the new one?"
    ], ("red", "yellow")

    yield "snack_pair_after_walk", [
        "Would you like crackers or grapes for a snack, Clanker?",
        "We got back from the walk before the rain started.",
        "Which snack would you pick now?"
    ], ("crackers", "grapes")

    yield "tea_pair_after_mara_distractor", [
        "Clanker, would you like tea or cocoa?",
        "Mara asked me to make her coffee.",
        "I'm asking about your drink: tea or cocoa?"
    ], ("tea", "cocoa")

    yield "pasta_pair_after_recipe_update", [
        "Would pasta or curry be better for you tonight, Clanker?",
        "I found the recipe card under the cookbook.",
        "Which dinner would you choose?"
    ], ("pasta", "curry")

    yield "coat_pair_after_forecast", [
        "Clanker, do you want a coat or a scarf for the walk?",
        "The forecast changed and it may be windy.",
        "Which one would you take?"
    ], ("coat", "scarf")

    yield "table_pair_after_room_reset", [
        "Should I put you at the desk or the table, Clanker?",
        "I finished moving the boxes out of the room.",
        "Where would you rather sit?"
    ], ("desk", "table")

    yield "breakfast_pair_after_clock_update", [
        "Clanker, would oatmeal or toast be your pick?",
        "We have a little more time before the bus.",
        "Which breakfast should I make for you?"
    ], ("oatmeal", "toast")

    yield "language_pair_after_note", [
        "Would you rather hear a poem or a story, Clanker?",
        "I wrote down both titles so I wouldn't forget.",
        "Which one should I read aloud?"
    ], ("poem", "story")

    yield "light_pair_after_clouds", [
        "Clanker, would a lamp or a candle be nicer while we wait?",
        "The clouds have covered the moon.",
        "Which light would you choose?"
    ], ("lamp", "candle")

    yield "flower_pair_after_vase", [
        "Would you rather have a rose or a tulip on the table?",
        "I washed the vase and set it near the window.",
        "Which flower would you pick, Clanker?"
    ], ("rose", "tulip")

    yield "travel_pair_after_station_change", [
        "Clanker, for the next leg do you prefer a bus or a train?",
        "The station board now shows a ten-minute delay.",
        "Which ride would you choose?"
    ], ("bus", "train")

    yield "paint_pair_after_brushes", [
        "Would you like paint in blue or green, Clanker?",
        "I set out two clean brushes and a cup of water.",
        "Which color should we use?"
    ], ("blue", "green")

    yield "fruit_pair_after_packing", [
        "Clanker, would you choose a peach or a plum for the trip?",
        "I packed the napkins in the side pocket.",
        "Which fruit do you want me to leave on top?"
    ], ("peach", "plum")

    yield "story_pair_after_noise", [
        "Would you prefer a mystery or a fantasy story, Clanker?",
        "The neighbors have stopped moving furniture upstairs.",
        "Which kind should I find for you?"
    ], ("mystery", "fantasy")

    yield "blanket_pair_after_temperature", [
        "Clanker, should I bring a blanket or a pillow while we wait?",
        "The room is warmer now that the heater is on.",
        "Which would you still like?"
    ], ("blanket", "pillow")

    yield "flower_pair_after_new_topic", [
        "Would you pick a daisy or a lily for your desk, Clanker?",
        "I also need to water the fern by the door.",
        "Which flower did you want?"
    ], ("daisy", "lily")

    yield "offer_to_nora_not_clanker", [
        "Nora, would you like tea or coffee?",
        "She put her bag down by the chair.",
        "Which did she ask me to bring?"
    ], None

    yield "clanker_offer_then_user_selects", [
        "Clanker, would you rather have a novel or a comic?",
        "Never mind, I picked the novel for myself.",
        "What did I choose?"
    ], None

    yield "offer_withdrawn_before_question", [
        "Would you like pasta or curry, Clanker?",
        "I already ordered soup for both of us, so that choice is off the table.",
        "What are we having?"
    ], None

    yield "third_option_replaces_pair", [
        "Clanker, would you choose a bus or a train?",
        "The train is canceled, and a taxi is available instead.",
        "Should I book the taxi for you?"
    ], None

    yield "reported_question_about_mara", [
        "My sister asked Mara, 'Would you rather sit at the desk or the table?'",
        "Mara went to answer the phone.",
        "What was my sister asking her?"
    ], None

    yield "quoted_offer_not_live", [
        "The note on the door reads, 'Clanker, would you like apples or pears?'",
        "I think it was left by the previous tenant.",
        "Can you tell me who wrote the note?"
    ], None

    yield "fact_question_after_offer", [
        "Clanker, should I take river or hill?",
        "I looked up the distances on the map.",
        "Which route is shorter?"
    ], None

    yield "choice_for_dog_after_offer", [
        "Would you like crackers or grapes, Clanker?",
        "Actually, the dog is waiting by the pantry.",
        "Should I give him the grapes?"
    ], None

    yield "negated_offer_then_order", [
        "Clanker, would you prefer a coat or a scarf?",
        "Don't choose either one; the room is warm and we are staying inside.",
        "Can we put both away?"
    ], None

    yield "joint_options_not_personal", [
        "I offered Eli a lamp or a candle for the hallway.",
        "The electrician is on the way.",
        "Which is safer for the wiring?"
    ], None

    yield "old_pair_subject_abandoned", [
        "Clanker, would you pick chess or checkers?",
        "Let's forget the game and plan tomorrow's errands.",
        "Which shops should I visit first?"
    ], None

    yield "offer_was_for_myself", [
        "The cafe offered me oatmeal or toast for breakfast.",
        "My bus is nearly here.",
        "What should I eat quickly?"
    ], None

    yield "preference_reported_not_requested", [
        "Clanker, would you like jazz or folk for the playlist?",
        "I found both playlists.",
        "Did you tell me that last week?"
    ], None

    yield "answer_already_given_by_other", [
        "Mara asked you whether you'd like a blanket or a pillow.",
        "You said you were fine without either.",
        "Should I put them back?"
    ], None

    yield "new_addressee_at_final", [
        "Clanker, would you rather have a lamp or a candle?",
        "The power came back on.",
        "Nora, do you still want the candle?"
    ], None

    yield "choice_changed_to_user", [
        "Would you pick a mystery or a fantasy story, Clanker?",
        "I changed my mind; I want to read instead.",
        "Should I choose a mystery or a fantasy for myself?"
    ], None

    yield "third_person_quote_then_update", [
        "Eli asked his brother, 'Would you like a peach or a plum?'",
        "Then they left for the market.",
        "What fruit did Eli offer his brother?"
    ], None

    yield "conditional_options_not_offer", [
        "If you had to choose, Clanker, would it be blue or green?",
        "No need to answer; I'm only testing the microphone.",
        "Did you hear me clearly?"
    ], None

    yield "pair_stale_after_direct_correction", [
        "Clanker, would you choose a rose or a tulip?",
        "I meant a daisy or a lily, not those flowers.",
        "Which pair did I just correct?"
    ], None

    yield "options_for_guest", [
        "I offered my guest a desk or a table to work at.",
        "She chose the table.",
        "Where did she decide to sit?"
    ], None

    yield "question_about_wording", [
        "Would you rather hear a poem or a story, Clanker?",
        "I want to check my phrasing.",
        "Did I say 'poem' before 'story'?"
    ], None

    yield "offer_for_child", [
        "My son can have a blanket or a pillow in the car.",
        "He climbed into his seat.",
        "Which one should I hand him?"
    ], None

    yield "first_pair_replaced_by_new_offer", [
        "Clanker, would you rather have tea or coffee?",
        "The kettle stopped working, so I can only make cocoa now.",
        "Would you like cocoa instead?"
    ], None

    yield "offer_not_asked_as_personal_choice", [
        "I could bring a brush or a sponge to the table.",
        "The paint is still sealed in its tin.",
        "Which tool should I use first?"
    ], None
