"""Independent synthetic probes for noun/verb role shifts of common words."""


def cases():
    """Yield (target_word, source_utterance, candidate_utterance, expected)."""
    examples = (
        (
            "book",
            "The book rested beside the lamp.",
            "Please book a table for Friday.",
            "They read the book before bed.",
            "She will book the tickets online.",
        ),
        (
            "light",
            "A light shone through the curtains.",
            "They light the lantern at dusk.",
            "The light above the sink flickered.",
            "Please light the stove carefully.",
        ),
        (
            "watch",
            "His watch stopped during the hike.",
            "We watch the clouds from the porch.",
            "The watch has a cracked face.",
            "They watch the children after school.",
        ),
        (
            "plant",
            "A plant grew beside the fence.",
            "We plant beans in early spring.",
            "That plant needs more sunlight.",
            "They plant trees along the road.",
        ),
        (
            "brush",
            "A brush lay on the workbench.",
            "Please brush the dog after the walk.",
            "The brush has a wooden handle.",
            "He will brush the dust from the shelf.",
        ),
        (
            "paint",
            "The paint dried on the tray.",
            "They paint the hallway every summer.",
            "Fresh paint covered the old marks.",
            "I paint small landscapes on weekends.",
        ),
        (
            "play",
            "The play begins at eight tonight.",
            "The children play outside after lunch.",
            "Her play received warm reviews.",
            "They play chess on rainy afternoons.",
        ),
        (
            "work",
            "The work took most of the afternoon.",
            "I work at the bakery on Saturdays.",
            "Their work was displayed in the gallery.",
            "They work from home twice a week.",
        ),
        (
            "drink",
            "A cold drink sat on the counter.",
            "We drink water after the run.",
            "The drink had a slice of lemon.",
            "They drink tea before breakfast.",
        ),
        (
            "dance",
            "The dance lasted nearly an hour.",
            "They dance together at family parties.",
            "A folk dance opened the festival.",
            "We dance when the band starts.",
        ),
        (
            "walk",
            "The walk along the river was peaceful.",
            "I walk to the market each morning.",
            "Their evening walk took twenty minutes.",
            "They walk home when the weather is clear.",
        ),
        (
            "drive",
            "The drive through the hills was scenic.",
            "They drive to work before sunrise.",
            "Our drive lasted three hours.",
            "They drive carefully on icy roads.",
        ),
        (
            "cook",
            "The cook prepared a vegetable soup.",
            "I cook dinner after my shift.",
            "A cook joined the kitchen staff today.",
            "They cook lentils on Sundays.",
        ),
        (
            "call",
            "Her call came just before noon.",
            "Please call the clinic tomorrow.",
            "I missed a call during the meeting.",
            "They call their grandparents each week.",
        ),
        (
            "answer",
            "His answer surprised the class.",
            "Please answer the final question.",
            "The answer was written on the board.",
            "They answer emails after lunch.",
        ),
        (
            "change",
            "The change in temperature was sudden.",
            "We change the sheets every week.",
            "A small change improved the recipe.",
            "They change trains at the next station.",
        ),
        (
            "rain",
            "The rain tapped softly on the roof.",
            "Dark clouds rain over the valley in spring.",
            "Rain filled the garden barrel overnight.",
            "It may rain before the picnic.",
        ),
        (
            "snow",
            "The snow covered the front steps.",
            "It may snow in the mountains tonight.",
            "Fresh snow blocked the narrow path.",
            "The clouds snow over the ridge in winter.",
        ),
        (
            "smile",
            "Her smile made the child feel welcome.",
            "They smile when the camera appears.",
            "A broad smile crossed his face.",
            "I smile at the silly drawing.",
        ),
        (
            "hope",
            "Their hope grew after the good news.",
            "We hope the garden survives the frost.",
            "Hope helped them through the long wait.",
            "I hope you enjoy the concert.",
        ),
        (
            "plan",
            "The plan includes a stop by the lake.",
            "We plan the trip together each year.",
            "Her plan was easy to follow.",
            "They plan to leave before dawn.",
        ),
        (
            "train",
            "The train arrived ten minutes early.",
            "They train the new volunteers on Mondays.",
            "A train passed behind the station.",
            "They train for the race after work.",
        ),
        (
            "park",
            "The park closes at sunset.",
            "Please park beside the blue van.",
            "A park near the river has new benches.",
            "They park on the lower level.",
        ),
        (
            "fish",
            "A fish swam beneath the dock.",
            "They fish from the shore at dawn.",
            "The fish came from a local market.",
            "We fish when the lake is calm.",
        ),
    )

    for word, noun_a, verb_a, noun_b, verb_b in examples:
        # Role shifts in both directions, plus same-role comparison controls.
        yield word, noun_a, verb_a, "shift"
        yield word, verb_b, noun_b, "shift"
        yield word, noun_a, noun_b, "same"
        yield word, verb_a, verb_b, "same"

    mixed = (
        ("book", "I book the book club room before reading the book."),
        ("light", "They light the light beside the doorway at dusk."),
        ("watch", "We watch the watch while the jeweler repairs it."),
        ("plant", "They plant the plant near the fence each spring."),
        ("brush", "They brush the brush after grooming the horse."),
        ("paint", "We paint the paint sample onto a wooden panel."),
        ("play", "They play the play again at the small theater."),
        ("work", "I work on the work that arrived this morning."),
        ("drink", "They drink the drink before heading to work."),
        ("dance", "They dance the dance they learned last summer."),
        ("train", "We train the train crew beside the station."),
        ("fish", "They fish for fish near the old bridge."),
    )
    for word, sentence in mixed:
        yield word, sentence, next(e[1] for e in examples if e[0] == word), "mixed"
