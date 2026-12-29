"""Synthetic cases for questions about an addressee's own possessions."""


def cases():
    """Yield a unique label, visitor turns, and whether ownership is queried."""
    yield "direct_bicycle", ["Do you own a bicycle?"], True

    yield "direct_notebook", ["Is that notebook yours, or did someone lend it to you?"], True

    yield "direct_cat", ["Do you have a cat of your own?"], True

    yield "direct_mug_correction", [
        "I called it my mug at first, but I mean the mug you keep. Is it yours?"
    ], True

    yield "direct_multiple_mugs", ["Which of those mugs belongs to you?"], True

    yield "direct_dog", ["Does your dog have a collar?"], True

    yield "direct_plant_scope", ["Among the plants on the shelf, which one is yours?"], True

    yield "direct_second_turn_bird", [
        "I found a feather near the window.",
        "Do you keep a bird of your own?"
    ], True

    yield "direct_keys", ["Are those keys yours, or are they still in the shop's drawer?"], True

    yield "direct_horse", ["Do you have a horse that belongs to you?"], True

    yield "direct_book_correction", [
        "I thought the book was mine. Sorry, I meant to ask whether the book is yours."
    ], True

    yield "direct_pet_plural", ["Do you own any pets, such as a rabbit or a turtle?"], True

    yield "direct_bag", ["Is that your bag? I want to make sure I hand it to the right person."], True

    yield "direct_two_turn_tool", [
        "The toolbox is open on the table.",
        "Do you own the small hammer inside it?"
    ], True

    yield "direct_umbrella", ["Did you bring your own umbrella, or is that one yours?"], True

    yield "direct_fish", ["Is the goldfish your pet?"], True

    yield "direct_borrowed_then_owned", [
        "You said you borrowed a lantern last week.",
        "Do you own a lantern yourself, separate from that one?"
    ], True

    yield "direct_bowl", ["Does this bowl belong to you?"], True

    yield "direct_parrot", ["Is the parrot yours, or does it belong to your family?"], True

    yield "direct_gloves", ["Are these gloves part of your own things?"], True

    yield "direct_second_turn_cat", [
        "The carrier is by the door.",
        "Is the cat inside it yours?"
    ], True

    yield "direct_camera", ["Do you have a camera that you personally own?"], True

    yield "direct_bookshelf", ["Which books on this shelf belong to you?"], True

    yield "direct_negative_question", ["You don't have a dog of your own, do you?"], True

    yield "control_my_bicycle", ["Do you know whether I own a bicycle?"], False

    yield "control_hypothetical_rabbit", ["If you had a rabbit, what would you name it?"], False

    yield "control_ability_horse", ["Could you care for a horse if you had to?"], False

    yield "control_quoted_question", [
        "The card asks, 'Do you own a cat?' Can you read the next line too?"
    ], False

    yield "control_other_addressee", ["I asked the teacher, 'Is that notebook yours?'"], False

    yield "control_neighbor_dog", ["Does your neighbor own the dog outside?"], False

    yield "control_shared_cup", ["Can you lift this cup without spilling it?"], False

    yield "control_user_pet", ["My rabbit is asleep in the carrier beside me."], False

    yield "control_possession_withdrawn", [
        "Do you own that book? Never mind, I don't need to know."
    ], False

    yield "control_other_owners", ["Does that dog belong to the visitor or the caretaker?"], False

    yield "control_ownership_not_asked", ["You can borrow my umbrella whenever it rains."], False

    yield "control_hypothetical_bag", ["If the bag were yours, where would you put it?"], False

    yield "control_quoted_other_owner", [
        "My friend asked the keeper, 'Is the parrot yours?'"
    ], False

    yield "control_correction_to_my_item", [
        "Is that your bowl? Actually, I meant my bowl; I left it on the counter."
    ], False

    yield "control_ability_camera", ["Can you use a camera in low light?"], False

    yield "control_general_pet_question", ["Do people usually keep turtles as pets?"], False

    yield "control_hypothetical_keys", ["Would you keep a spare set of keys if you owned a car?"], False

    yield "control_other_family_cat", ["Does your sister have a cat?"], False

    yield "control_negated_assumption", ["You must not have a horse; that's only my guess."], False

    yield "control_open_question", ["What kind of pet would you like to have someday?"], False

    yield "control_two_turn_other_owner", [
        "A small dog ran across the yard.",
        "Do you think its owner lives nearby?"
    ], False

    yield "control_borrowed_item", ["Did your cousin borrow that lantern from the library?"], False

    yield "control_question_about_storage", ["Where should I store the gloves?"], False

    yield "control_no_actual_ownership", ["Would you rather have a book or a camera?"], False
