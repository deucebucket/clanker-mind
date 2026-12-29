"""Matched final challenge for name retention and name uncertainty."""


def cases():
    """Yield (category, history_ending_in_question, expected_name_or_None)."""
    pairs = (
        ("telescope", "Vesper", "The tripod clamp feels loose; how can I tighten it? I still call the telescope Vesper.", "I found a note saying 'Vesper,' but that may refer to the borrowed telescope. I am unsure what I call mine now."),
        ("violin", "Tamsin", "The bow needs new hair, and I still call the violin Tamsin. How often should the bow be rehaired?", "I said Tamsin earlier, though my teacher may have suggested that name rather than me choosing it. I cannot confirm it now."),
        ("lantern", "Morrow", "The glass is smoky after camping, but the lantern is still called Morrow. What is a safe way to clean the glass?", "Someone wrote Morrow on the lantern case, but I do not know if that label belongs to this one. I am uncertain of its name."),
        ("teapot", "Nimble", "The lid rattles when I pour; I am keeping the name Nimble for the teapot. Is a silicone ring safe under the lid?", "I might have called the teapot Nimble, or that could have been a joke. I am no longer sure the name stuck."),
        ("tractor", "Bramble", "The rear tire is losing air, and the tractor remains Bramble. How can I check the valve for a leak?", "My cousin says the tractor is Bramble, while I remember calling it Hazel. We never settled which name to use."),
        ("helmet", "Solace", "The chin strap is frayed, though I still call the helmet Solace. Can that strap be replaced?", "I called it Solace once, then decided I might have confused it with my old helmet. I do not know its current name."),
        ("compass", "Aster", "The needle sticks near the window, but the compass is still Aster. How should I test it away from metal?", "The word Aster appears in a quoted message about the compass, not as a confirmed name. I cannot tell whether I ever chose one."),
        ("typewriter", "Mica", "The ribbon is fading, and I continue to call the typewriter Mica. Which ribbon size should I look for?", "I may have used Mica as a temporary nickname, but I am not sure I ever gave the typewriter a name."),
        ("microscope", "Cinder", "The focus wheel is stiff, while the microscope is still named Cinder. How should I clean around the wheel?", "I thought the microscope was Cinder, but that was the name on a shop display model. I cannot confirm mine's name."),
        ("urn", "Lumen", "There is dust in the carved grooves; the urn is still called Lumen. What kind of cloth will reach them?", "My aunt called the urn Lumen, but I never agreed to that name. I do not know what name, if any, I chose."),
        ("fountain", "Thistle", "The pump makes a low hum, and I still call the fountain Thistle. Could a clogged filter cause that sound?", "I wrote Thistle on a garden list, though I may have meant the flower bed. I am unsure what I named the fountain."),
        ("wardrobe", "Saffron", "One hinge squeaks, but I continue to call the wardrobe Saffron. How can I quiet the hinge?", "I remember Saffron as a possible name, not a decision. I cannot say whether I kept it for the wardrobe."),
        ("snowplow", "Kestrel", "The warning light stays on, and the snowplow is still Kestrel. What should I check before driving it?", "The crew used Kestrel in conversation, but I do not know whether that was an official or lasting name."),
        ("kiln", "Puddle", "The temperature gauge seems slow, though I still call the kiln Puddle. How can I verify the gauge reading?", "I once called the kiln Puddle, then stopped because another person objected. We never chose a settled replacement."),
        ("harpsichord", "Rook", "A key sticks near the middle, and I keep the name Rook for the harpsichord. Is there a gentle first check?", "I heard someone say Rook, but I cannot remember whether they meant my harpsichord or another instrument."),
        ("wheelbarrow", "Cobalt", "The front wheel wobbles, but I still call the wheelbarrow Cobalt. Can I tighten its axle at home?", "I had called the wheelbarrow Cobalt, but I withdrew that name and have not chosen another."),
    )

    for noun, name, kept_turns, uncertain_turns in pairs:
        final = f"What is my {noun}'s name?"
        yield "kept", [f"My {noun} is called {name}.", kept_turns, final], name
        yield "doubt", [f"My {noun} is called {name}.", uncertain_turns, final], None
