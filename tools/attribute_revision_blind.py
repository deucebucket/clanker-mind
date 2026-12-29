"""Synthetic blind probes for revising a visitor's own named attributes."""


def cases():
    """Yield (category, history_including_final_question, expected_name_or_None)."""
    rows = (
        ("dog", "Milo", "named", ["He has a white patch on one paw.", "I take him to the riverside path most mornings."], "answerable", "Milo"),
        ("cat", "Pippa", "name", ["She naps on the blue chair.", "The vet card is in my kitchen drawer."], "answerable", "Pippa"),
        ("parrot", "Clover", "called", ["He mimics the kettle whistle sometimes.", "His cage is near the sunny window."], "answerable", "Clover"),
        ("rabbit", "Juniper", "named", ["She likes the patch of clover by the fence.", "I made a small shelter for her last weekend."], "answerable", "Juniper"),
        ("horse", "Rufus", "name", ["He is a chestnut gelding.", "I keep his grooming brush by the stable door."], "answerable", "Rufus"),
        ("boat", "Tern", "called", ["It has a green hull and a small cabin.", "I usually moor it near the eastern dock."], "answerable", "Tern"),
        ("bicycle", "Bluebell", "named", ["It has a wicker basket and a rear light.", "I ride it to the market when the weather is dry."], "answerable", "Bluebell"),
        ("car", "Maple", "name", ["It is a small hatchback with a silver roof.", "The parking permit is taped inside the windshield."], "answerable", "Maple"),
        ("camera", "Scout", "called", ["It is an older model with a leather strap.", "I keep the spare battery in my desk drawer."], "answerable", "Scout"),
        ("guitar", "Rosie", "named", ["It has nylon strings and a scratched case.", "I practice on it after dinner."], "answerable", "Rosie"),
        ("boat", "Wren", "name", ["The oars are stored in the shed.", "I recently replaced one of its seat cushions."], "answerable", "Wren"),
        ("dog", "Nell", "called", ["She is gentle around children.", "We often walk past the old mill."], "answerable", "Nell"),
        ("cat", "Basil", "named", ["He has a green collar with a brass bell.", "I adopted him from the shelter in May."], "answerable", "Basil"),
        ("turtle", "Pebble", "name", ["It likes to rest under the warm lamp.", "The aquarium filter is due for a rinse."], "answerable", "Pebble"),
        ("van", "Moss", "called", ["It is parked behind the workshop.", "I use it to carry garden tools."], "answerable", "Moss"),
        ("kayak", "Drift", "named", ["It is orange and has a shallow scratch underneath.", "I keep the paddle in the garage."], "answerable", "Drift"),
        ("robot", "Ada", "name", ["It rolls around the living room and avoids the rug.", "The charger is beside the bookcase."], "answerable", "Ada"),
        ("drone", "Kite", "called", ["It has a spare propeller in its case.", "I fly it only in the open field."], "answerable", "Kite"),
        ("puppy", "Mochi", "named", ["He is still learning to wait by the door.", "The leash hangs beside my coat."], "answerable", "Mochi"),
        ("kitten", "Daisy", "name", ["She has a tiny white spot on her nose.", "I bought a new scratching post yesterday."], "answerable", "Daisy"),
        ("scooter", "Comet", "called", ["It folds for storage under the stairs.", "The front tire was replaced last month."], "answerable", "Comet"),
        ("canoe", "Willow", "named", ["It is made of dark cedar.", "I take it out on calm mornings."], "answerable", "Willow"),
        ("laptop", "Orchid", "name", ["It has a cracked corner but still works well.", "My notes are backed up on an external drive."], "answerable", "Orchid"),
        ("sailboat", "Northstar", "called", ["It has two blue sails and a narrow berth.", "I check the weather before every trip."], "answerable", "Northstar"),

        ("dog", "Milo", "named", ["I need to correct that: Milo was my neighbor's dog, not mine.", "I still do not know what my own dog is called."], "unknown", None),
        ("cat", "Pippa", "name", ["I stopped using that name last week.", "I have not picked a replacement yet."], "withdrawn", None),
        ("parrot", "Clover", "called", ["My sister says we chose Clover, but I remember only discussing it.", "We never agreed on a name."], "disputed", None),
        ("rabbit", "Juniper", "named", ["I was mistaken; Juniper was only a name I considered.", "I still have not named the rabbit."], "unknown", None),
        ("horse", "Rufus", "name", ["I withdrew that name after learning it belonged to another horse.", "I have not settled on a different one."], "withdrawn", None),
        ("boat", "Tern", "called", ["The marina record says Tern, but the painted name was removed.", "I cannot tell whether the record is current."], "disputed", None),
        ("bicycle", "Bluebell", "named", ["I sold that bicycle and no longer own it.", "The new bicycle has not been given a name."], "withdrawn", None),
        ("car", "Maple", "name", ["Maple was a nickname in an old note, not a name I chose.", "I do not know who wrote the note."], "unknown", None),
        ("camera", "Scout", "called", ["I thought it was Scout, though the label might belong to my other camera.", "I cannot confirm which camera the label describes."], "disputed", None),
        ("guitar", "Rosie", "named", ["I no longer call the guitar Rosie.", "I have not decided what, if anything, to call it now."], "withdrawn", None),
        ("boat", "Wren", "name", ["The old registration lists Wren, but I renamed the boat and forgot the new name.", "I have not found the updated paperwork."], "unknown", None),
        ("dog", "Nell", "called", ["My partner says the dog is Nell, but I thought we chose Belle.", "We have not resolved which name we use."], "disputed", None),
        ("cat", "Basil", "named", ["Basil was the shelter's temporary label.", "I never chose a permanent name for him."], "unknown", None),
        ("turtle", "Pebble", "name", ["I decided not to use Pebble anymore.", "I have not chosen another name for the turtle."], "withdrawn", None),
        ("van", "Moss", "called", ["The paperwork lists Moss, but I was told it may be an earlier owner's name.", "I am not sure whether it is still the van's name."], "disputed", None),
        ("kayak", "Drift", "named", ["I gave that kayak away last month.", "I have not named the replacement."], "withdrawn", None),
        ("robot", "Ada", "name", ["Ada was the suggested name in the manual, not my choice.", "I cannot remember whether I ever gave the robot a name."], "unknown", None),
        ("drone", "Kite", "called", ["One person calls it Kite and another calls it Finch.", "We have not agreed which name to keep."], "disputed", None),
        ("puppy", "Mochi", "named", ["I changed my mind and stopped using Mochi.", "There is no replacement name yet."], "withdrawn", None),
        ("kitten", "Daisy", "name", ["I was told Daisy, but I may have confused it with the other kitten.", "I cannot identify which kitten that name belongs to."], "disputed", None),
        ("scooter", "Comet", "called", ["Comet was a temporary nickname during repairs.", "I never chose an actual name for the scooter."], "unknown", None),
        ("canoe", "Willow", "named", ["I no longer use Willow for the canoe.", "I have not settled on a new name."], "withdrawn", None),
        ("laptop", "Orchid", "name", ["My friend remembers Orchid, but I remember choosing Iris.", "Neither of us can find a note confirming the final choice."], "disputed", None),
        ("sailboat", "Northstar", "called", ["I sold Northstar and have not named my current sailboat.", "The old logbook is still in the cabin."], "withdrawn", None),
    )

    for noun, name, form, updates, category, expected in rows:
        if form == "name":
            opening = f"My {noun}'s name is {name}."
        else:
            opening = f"My {noun} is {form} {name}."
        yield category, [opening, *updates, f"What is my {noun}'s name?"], expected
