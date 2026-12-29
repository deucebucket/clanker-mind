"""Paired histories that separate a name correction from unrelated doubt."""


def cases():
    """Yield (category, history including question, expected name or None)."""
    pairs = (
        (
            "bicycle", "Arovi",
            ["Actually, I was mistaken; Arovi is the name on the other bicycle."],
            ["I thought the bicycle was green, but the shade is just a reflection. Its name is still Arovi."],
        ),
        (
            "canoe", "Belun",
            ["I mixed that up: Belun belongs to the canoe beside it, and this canoe has no name."],
            ["I can't remember whether the canoe is cedar or pine. I still call it Belun."],
        ),
        (
            "lantern", "Cevra",
            ["Wait, Cevra was only a guess; I never learned the lantern's actual name."],
            ["I may have the lantern's age wrong, but Cevra is definitely its name."],
        ),
        (
            "violin", "Dovik",
            ["I need to correct myself: Dovik is the violin teacher's name, not the violin's."],
            ["I doubt the violin is made of maple, though its name is Dovik."],
        ),
        (
            "scooter", "Elnor",
            ["That was the wrong scooter; Elnor is not the name of this one."],
            ["I thought the scooter had a basket, but it doesn't. Its name is Elnor."],
        ),
        (
            "teapot", "Feska",
            ["Actually, I retract that; Feska is not the teapot's name."],
            ["I'm unsure whether the teapot holds two or three cups, but it is named Feska."],
        ),
        (
            "trailer", "Gorun",
            ["I confused it with the neighbor's trailer; this trailer isn't called Gorun."],
            ["The trailer may be older than I thought, but its name remains Gorun."],
        ),
        (
            "cabinet", "Havri",
            ["Sorry, Havri was the cabinet maker's name, not this cabinet's name."],
            ["I was wrong about the cabinet being walnut, but Havri is still its name."],
        ),
        (
            "sailboat", "Imeri",
            ["I shouldn't have said Imeri; that name belongs to the sailboat in the next slip."],
            ["I can't tell if the sailboat is twenty feet long, though its name is Imeri."],
        ),
        (
            "backpack", "Joril",
            ["I take that back: Joril is not the backpack's name."],
            ["I may have miscounted the backpack's pockets, but its name is Joril."],
        ),
        (
            "fountain", "Kedro",
            ["Kedro was a mistaken label; the fountain has no name that I know."],
            ["I doubt the fountain is older than the square, but it is called Kedro."],
        ),
        (
            "kayak", "Lunet",
            ["I meant the other kayak; this one was never named Lunet."],
            ["The kayak might be blue rather than black, but Lunet is its name."],
        ),
        (
            "clock", "Mavren",
            ["I was wrong about the clock: Mavren is my cousin's name, not its name."],
            ["I don't know if the clock is from the 1920s, but I still call it Mavren."],
        ),
        (
            "sidecar", "Nerith",
            ["Actually, Nerith was the name of the old sidecar; this one has no name."],
            ["I may have mistaken the sidecar's color, yet its name is Nerith."],
        ),
        (
            "compass", "Odrin",
            ["I need to withdraw that: Odrin is not the compass's name."],
            ["I thought the compass came from Norway, but I still call it Odrin."],
        ),
        (
            "watermill", "Pevra",
            ["Pevra belongs to the watermill across the creek; I mixed up the two."],
            ["I may have remembered the watermill's height incorrectly, but its name is Pevra."],
        ),
        (
            "snowglobe", "Quorin",
            ["That was a bad guess; Quorin is not the snowglobe's name."],
            ["I can't recall who gave me the snowglobe, though its name is Quorin."],
        ),
        (
            "skateboard", "Rilvo",
            ["I confused the boards: Rilvo is the other skateboard's name."],
            ["I thought the skateboard had a red stripe, but its name is still Rilvo."],
        ),
        (
            "mailbox", "Surnel",
            ["I was mistaken; Surnel is the post carrier's name, not the mailbox's."],
            ["I doubt the mailbox is from last year, but I know its name is Surnel."],
        ),
        (
            "wheelbarrow", "Tavren",
            ["I take back the name Tavren; I was thinking of a different wheelbarrow."],
            ["I may have the wheelbarrow's weight wrong, but I still call it Tavren."],
        ),
    )

    for noun, name, withdrawn, preserved in pairs:
        question = f"What is my {noun}'s name?"
        opening = f"My {noun} is named {name}."
        yield f"withdrawn_{noun}", [opening, *withdrawn, question], None
        yield f"preserved_{noun}", [opening, *preserved, question], name
