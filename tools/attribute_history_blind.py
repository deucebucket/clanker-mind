"""Blind histories for resolving an entity's stated name across turns."""


def cases():
    """Yield (category, history including final question, expected name or None)."""
    rows = (
        ("direct_robot", ["Your robot's name is Tavi.", "It has a little brass hand."], "Tavi"),
        ("direct_bicycle", ["I nearly called it Mavi, but my bicycle is called Mero."], "Mero"),
        ("direct_cabin", ["The cabin's name is Luma.", "The smaller shed has no name."], "Luma"),
        ("direct_ship", ["We named the ship Orvi, not the harbor tug."], "Orvi"),
        ("direct_dog", ["Your dog goes by Nemi.", "She waits by the back gate."], "Nemi"),
        ("direct_garden", ["The garden is named Vela, though the greenhouse is still unnamed."], "Vela"),
        ("direct_computer", ["I call my computer Runo.", "The old monitor is a different machine."], "Runo"),
        ("direct_boat", ["The boat's name is Seli.", "Sorry, I meant the blue boat, not the canoe."], "Seli"),
        ("direct_shop", ["Our shop is called Pavo.", "The bakery across the lane has another name."], "Pavo"),
        ("direct_drone", ["That drone is named Kiri, even though the camera has no label."], "Kiri"),
        ("direct_train", ["The train's name is Olan.", "It travels north before dawn."], "Olan"),
        ("direct_cat", ["My cat goes by Yumi; the kitten next door is called Pika."], "Yumi"),
        ("direct_tree", ["The tree is named Bera.", "Its branches reach over the path."], "Bera"),
        ("direct_bakery", ["Your bakery is called Sovo.", "I always forget the street number."], "Sovo"),
        ("direct_telescope", ["I named the telescope Evin, after the person who gave it to me."], "Evin"),
        ("direct_cafe", ["The cafe's name is Daro.", "I was asking about the one beside the station."], "Daro"),
        ("direct_lamp", ["That lamp is called Nilo, not the reading light by the chair."], "Nilo"),
        ("direct_ferry", ["We named our ferry Tesa.", "The little launch is a separate boat."], "Tesa"),
        ("direct_fox", ["The fox is named Rali.", "It visits the orchard at dusk."], "Rali"),
        ("direct_library", ["I call my library Vimo, although the bookshop nearby is unnamed."], "Vimo"),
        ("direct_scooter", ["The scooter's name is Cado.", "It has a bell on the left handle."], "Cado"),
        ("direct_greenhouse", ["Your greenhouse is called Liri.", "The garden shed has no name."], "Liri"),
        ("direct_piano", ["We call the piano Mavi, not the keyboard in the lesson room."], "Mavi"),
        ("direct_satellite", ["The satellite is named Jori.", "Its signal faded over the mountains."], "Jori"),

        ("absent_robot", ["Your robot is quiet and very small.", "I still haven't chosen a name for it."], None),
        ("absent_bicycle", ["My bicycle has a red basket.", "The blue bicycle is called Mero, but that is a different one."], None),
        ("absent_cabin", ["The cabin sits beside a stream.", "We never gave it a name."], None),
        ("absent_ship", ["We painted the ship blue.", "The tug is named Orvi; the ship has no name."], None),
        ("absent_dog", ["Your dog likes to nap by the door.", "I don't know what anyone calls her."], None),
        ("absent_garden", ["The garden has mint and thyme.", "Only the greenhouse is called Vela."], None),
        ("absent_computer", ["I use my computer for drawing.", "I have not named that computer."], None),
        ("absent_boat", ["The boat needs a new rope.", "The canoe is Seli, but I never named the boat."], None),
        ("absent_shop", ["Our shop opens at nine.", "We have not settled on a name for it."], None),
        ("absent_drone", ["That drone has a camera underneath.", "The camera is Kiri; the drone itself is unnamed."], None),
        ("absent_train", ["The train stops near the orchard.", "No one has named the train."], None),
        ("absent_cat", ["My cat sleeps on the folded blanket.", "The kitten is called Yumi, not my cat."], None),
        ("absent_tree", ["The tree lost two branches in the storm.", "We have never called the tree anything."], None),
        ("absent_bakery", ["Your bakery makes rye rolls each morning.", "The shop down the block is Sovo; yours has no name yet."], None),
        ("absent_telescope", ["I cleaned the telescope after dinner.", "It has no name, despite what the label on its case says."], None),
        ("absent_cafe", ["The cafe serves soup until noon.", "Daro is the name of the cafe across town."], None),
        ("absent_lamp", ["That lamp needs a brighter bulb.", "I never named the lamp."], None),
        ("absent_ferry", ["We took our ferry across the bay.", "The launch is Tesa, but the ferry is unnamed."], None),
        ("absent_fox", ["The fox left tracks beside the fence.", "It has no name that I know of."], None),
        ("absent_library", ["My library has a quiet reading room.", "The bookshop is called Vimo; the library isn't named."], None),
        ("absent_scooter", ["The scooter is parked by the gate.", "I haven't picked a name for it."], None),
        ("absent_greenhouse", ["Your greenhouse stays warm overnight.", "The garden shed is Liri, not the greenhouse."], None),
        ("absent_piano", ["We tuned the piano last week.", "No name was ever chosen for the piano."], None),
        ("absent_satellite", ["The satellite passed above the coast.", "Jori is the probe's name, not the satellite's."], None),
    )

    for category, history, expected in rows:
        noun = category.split("_", 1)[1]
        question = f"What is my {noun}'s name?"
        yield category, [*history, question], expected
