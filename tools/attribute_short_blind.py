"""Blind histories for resolving an entity's stated name across turns."""


def cases():
    """Yield (category, history including final question, expected name or None)."""
    rows = (
        ("direct_robot", ["Your robot's name is Tavi."], "Tavi"),
        ("direct_bicycle", ["My bicycle is called Mero."], "Mero"),
        ("direct_cabin", ["The cabin's name is Luma."], "Luma"),
        ("direct_ship", ["We named the ship Orvi."], "Orvi"),
        ("direct_dog", ["Your dog goes by Nemi."], "Nemi"),
        ("direct_garden", ["The garden is named Vela."], "Vela"),
        ("direct_computer", ["I call my computer Runo."], "Runo"),
        ("direct_boat", ["The boat's name is Seli."], "Seli"),
        ("direct_shop", ["Our shop is called Pavo."], "Pavo"),
        ("direct_drone", ["That drone is named Kiri."], "Kiri"),
        ("direct_train", ["The train's name is Olan."], "Olan"),
        ("direct_cat", ["My cat goes by Yumi."], "Yumi"),
        ("direct_tree", ["The tree is named Bera."], "Bera"),
        ("direct_bakery", ["Your bakery is called Sovo."], "Sovo"),
        ("direct_telescope", ["I named the telescope Evin."], "Evin"),
        ("direct_cafe", ["The cafe's name is Daro."], "Daro"),
        ("direct_lamp", ["That lamp is called Nilo."], "Nilo"),
        ("direct_ferry", ["We named our ferry Tesa."], "Tesa"),
        ("direct_fox", ["The fox is named Rali."], "Rali"),
        ("direct_library", ["My library goes by name of Vimo."], "Vimo"),
        ("direct_scooter", ["The scooter's name is Cado."], "Cado"),
        ("direct_greenhouse", ["Your greenhouse is called Liri."], "Liri"),
        ("direct_piano", ["We call the piano Mavi."], "Mavi"),
        ("direct_satellite", ["The satellite is named Jori."], "Jori"),

        ("absent_robot", ["Your robot is quiet and very small."], None),
        ("absent_bicycle", ["My bicycle has a red basket."], None),
        ("absent_cabin", ["The cabin sits beside a stream."], None),
        ("absent_ship", ["We painted the ship blue."], None),
        ("absent_dog", ["Your dog likes to nap by the door."], None),
        ("absent_garden", ["The garden has mint and thyme."], None),
        ("absent_computer", ["I use my computer for drawing."], None),
        ("absent_boat", ["The boat needs a new rope."], None),
        ("absent_shop", ["Our shop opens at nine."], None),
        ("absent_drone", ["That drone has a camera underneath."], None),
        ("absent_train", ["The train stops near the orchard."], None),
        ("absent_cat", ["My cat sleeps on the folded blanket."], None),
        ("absent_tree", ["The tree lost two branches in the storm."], None),
        ("absent_bakery", ["Your bakery makes rye rolls each morning."], None),
        ("absent_telescope", ["I cleaned the telescope after dinner."], None),
        ("absent_cafe", ["The cafe serves soup until noon."], None),
        ("absent_lamp", ["That lamp needs a brighter bulb."], None),
        ("absent_ferry", ["We took our ferry across the bay."], None),
        ("absent_fox", ["The fox left tracks beside the fence."], None),
        ("absent_library", ["My library has a quiet reading room."], None),
        ("absent_scooter", ["The scooter is parked by the gate."], None),
        ("absent_greenhouse", ["Your greenhouse stays warm overnight."], None),
        ("absent_piano", ["We tuned the piano last week."], None),
        ("absent_satellite", ["The satellite passed above the coast."], None),
    )

    for category, history, expected in rows:
        noun = category.split("_", 1)[1]
        question = f"What is my {noun}'s name?"
        yield category, [*history, question], expected
