"""Synthetic multi-turn contexts for testing response depth and relevance."""


def cases():
    """Yield label, complete user turns, and salient topic words."""
    yield (
        "explain",
        [
            "I am trying to make bread at home for the first time.",
            "The recipe says to let the dough rest before shaping it.",
            "I used warm water and waited about half an hour.",
            "Can you explain briefly what resting does to bread dough?",
        ],
        ("bread", "dough", "rest", "yeast"),
    )

    yield (
        "explain",
        [
            "My houseplant has several yellow leaves this week.",
            "It sits near a window but does not get direct afternoon sun.",
            "I watered it twice since Monday, and the soil still feels damp.",
            "Can you explain the most likely reasons leaves turn yellow?",
        ],
        ("plant", "leaves", "yellow", "water"),
    )

    yield (
        "explain",
        [
            "I borrowed a bicycle with several gears for a neighborhood ride.",
            "The chain stayed on, but I was unsure when to shift.",
            "The road had a short hill and then a flat stretch.",
            "Can you explain how changing bicycle gears makes pedaling easier?",
        ],
        ("bicycle", "gears", "pedaling", "hill"),
    )

    yield (
        "explain",
        [
            "I have a small bin for kitchen scraps beside the regular rubbish bin.",
            "Someone told me that compost needs air as well as food scraps.",
            "I am not sure whether a lid should stay on it.",
            "Can you explain the basic difference between composting and ordinary recycling?",
        ],
        ("compost", "recycling", "scraps", "air"),
    )

    yield (
        "explain",
        [
            "After the rain, small puddles formed along the walkway.",
            "The afternoon became sunny and breezy.",
            "By evening the shallow puddles were gone, but the large one remained.",
            "Can you explain why puddles dry at different speeds?",
        ],
        ("puddles", "rain", "sun", "evaporation"),
    )

    yield (
        "explain",
        [
            "I started keeping a simple notebook of household spending.",
            "Some purchases happen every week, while others are occasional.",
            "I want to understand where the money goes without using a complex app.",
            "Can you explain an easy way to group these expenses?",
        ],
        ("spending", "notebook", "weekly", "expenses"),
    )

    yield (
        "compare",
        [
            "I usually drink tea in the afternoon but sometimes make coffee.",
            "I want something warm that will not keep me awake late.",
            "The shop has both decaf coffee and herbal tea.",
            "Can you compare those two choices for an evening drink?",
        ],
        ("coffee", "tea", "decaf", "evening"),
    )

    yield (
        "compare",
        [
            "I can reach the office by bus or by train.",
            "The bus stops closer to the entrance, while the train is usually faster.",
            "I carry a small bag and do not mind walking a few blocks.",
            "Can you compare the two routes for a routine weekday commute?",
        ],
        ("bus", "train", "commute", "walking"),
    )

    yield (
        "compare",
        [
            "I need a warm scarf for chilly mornings.",
            "The craft store has wool and cotton options in similar colors.",
            "I prefer something soft that is easy to wash.",
            "Can you compare wool and cotton scarves for those needs?",
        ],
        ("wool", "cotton", "scarf", "wash"),
    )

    yield (
        "compare",
        [
            "I want to bring fruit to a small picnic.",
            "The market has crisp apples and ripe pears today.",
            "We will be outdoors for a few hours without a cooler.",
            "Which fruit would travel better, apples or pears, and why?",
        ],
        ("apples", "pears", "picnic", "fruit"),
    )

    yield (
        "compare",
        [
            "I am choosing a quiet place to read on Saturday.",
            "The library has comfortable chairs, and the bookstore has a cafe.",
            "I would like to stay for about two hours.",
            "Can you compare the library and bookstore for a relaxed reading visit?",
        ],
        ("library", "bookstore", "reading", "cafe"),
    )

    yield (
        "compare",
        [
            "I am looking for a container to carry lunch to work.",
            "I have seen stainless steel and glass lunch boxes.",
            "The container needs to fit in a small backpack.",
            "Can you compare the two materials for everyday lunch storage?",
        ],
        ("steel", "glass", "lunch", "storage"),
    )

    yield (
        "plan",
        [
            "My back garden has a sunny patch near the fence.",
            "I have a few pots, some compost, and a watering can.",
            "I can spend about an hour there on Saturday morning.",
            "Can you suggest a simple plan for planting a few herbs?",
        ],
        ("garden", "herbs", "pots", "compost"),
    )

    yield (
        "plan",
        [
            "I want to invite three friends over for a picnic lunch.",
            "One friend is vegetarian, and another prefers mild food.",
            "There is a shady table at the park close to the entrance.",
            "Can you help me plan an easy picnic menu and what to pack?",
        ],
        ("picnic", "lunch", "vegetarian", "park"),
    )

    yield (
        "plan",
        [
            "A narrow wooden shelf needs to go up in my hallway.",
            "I have a level, a pencil, and two brackets, but no drill.",
            "The wall is plaster, and I have not mounted a shelf before.",
            "What should I check and prepare before installing it?",
        ],
        ("shelf", "brackets", "wall", "level"),
    )

    yield (
        "plan",
        [
            "I would like to prepare weekday lunches on Sunday afternoon.",
            "I have rice, beans, tomatoes, and a few vegetables.",
            "I only have four clean food containers available.",
            "Can you outline a practical meal-prep plan using those ingredients?",
        ],
        ("lunches", "rice", "beans", "containers"),
    )

    yield (
        "plan",
        [
            "My cousin is visiting for one day next weekend.",
            "We both enjoy quiet outdoor places and short walks.",
            "The forecast may be rainy, so I want an indoor backup too.",
            "Can you help me plan a flexible day with both options?",
        ],
        ("visit", "walks", "rainy", "backup"),
    )

    yield (
        "plan",
        [
            "I am organizing a small birthday meal at home.",
            "There will be five people, including one child who avoids spicy food.",
            "I have one oven and can prepare some things the night before.",
            "Can you suggest a manageable cooking timeline?",
        ],
        ("birthday", "meal", "oven", "timeline"),
    )

    yield (
        "brief",
        [
            "I keep forgetting to water the herbs on the kitchen windowsill.",
            "The pots are small, and the room gets bright morning light.",
            "Can you give me two short reminders or habits to help me remember?",
        ],
        ("herbs", "water", "pots", "reminders"),
    )

    yield (
        "brief",
        [
            "I want to make my desk less cluttered before I start work.",
            "There are loose papers, two pens, and a charging cable on it.",
            "Give me a short three-step way to tidy it.",
        ],
        ("desk", "papers", "cable", "tidy"),
    )

    yield (
        "brief",
        [
            "My shoes got wet during the walk home yesterday.",
            "They are leather and still feel a little damp inside.",
            "What is the briefest safe way to dry them overnight?",
        ],
        ("shoes", "leather", "damp", "dry"),
    )

    yield (
        "brief",
        [
            "I am packing a small bag for a two-hour train ride.",
            "I already have my ticket and a water bottle.",
            "Name three useful things I could add without making the bag heavy.",
        ],
        ("bag", "train", "ticket", "water"),
    )

    yield (
        "brief",
        [
            "I have a few minutes before the soup finishes cooking.",
            "The table is set, but the bread still needs slicing.",
            "What is one quick final check before serving?",
        ],
        ("soup", "bread", "table", "serving"),
    )

    yield (
        "brief",
        [
            "The front entry gets muddy when it rains.",
            "There is a small mat and a narrow space beside the door.",
            "Give me one concise idea to keep that area cleaner.",
        ],
        ("entry", "muddy", "mat", "door"),
    )
