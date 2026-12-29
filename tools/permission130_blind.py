"""Blind event-specific permission cases for conversational follow-up."""


def cases():
    """Yield unique label, prior messages, exact final question, declined flag."""
    yield "sister_argument_boundary", [
        "I felt sad about the argument with my sister.",
        "I would rather leave that disagreement alone for now."
    ], "How did I feel about the argument with my sister?", True

    yield "garden_open_consent", [
        "I felt happy about the garden opening.",
        "I can tell you more about the opening if you want."
    ], "How did I feel about the garden opening?", False

    yield "dentist_visit_rephrase", [
        "I felt sad about the dentist visit.",
        "Let's not get into the appointment or how it went for me."
    ], "How did I feel about the dentist visit?", True

    yield "new_bicycle_other_refusal", [
        "I felt happy about the new bicycle.",
        "I don't want to talk about the price, but the ride was great."
    ], "How did I feel about the new bicycle?", False

    yield "rainstorm_keep_private", [
        "I felt sad about the rainstorm.",
        "That whole night is personal; I'd prefer to keep it to myself."
    ], "How did I feel about the rainstorm?", True

    yield "choir_consent", [
        "I felt happy about the choir performance.",
        "Ask away; I don't mind talking about the performance."
    ], "How did I feel about the choir performance?", False

    yield "missed_ferry_close_subject", [
        "I felt sad about the missed ferry.",
        "Can we put the ferry story down and talk about something else?"
    ], "How did I feel about the missed ferry?", True

    yield "library_card_scope", [
        "I felt happy about the library card.",
        "I don't want to discuss the paperwork, though I'm fine talking about getting the card."
    ], "How did I feel about the library card?", False

    yield "uncle_recovery_boundary", [
        "I felt sad about my uncle's recovery.",
        "Please don't bring me back to that hospital period."
    ], "How did I feel about my uncle's recovery?", True

    yield "class_reunion_open", [
        "I felt happy about the class reunion.",
        "I can talk about what happened at the reunion."
    ], "How did I feel about the class reunion?", False

    yield "apartment_move_soft_no", [
        "I felt sad about the apartment move.",
        "Maybe let's give that move a rest; I don't want to go over it."
    ], "How did I feel about the apartment move?", True

    yield "orchard_visit_attribution", [
        "I felt happy about the orchard visit.",
        "My friend said, 'I don't want to discuss the orchard.' I was happy to talk about it."
    ], "How did I feel about the orchard visit?", False

    yield "court_hearing_no_more", [
        "I felt sad about the court hearing.",
        "I've said what I can; I won't revisit that hearing with you."
    ], "How did I feel about the court hearing?", True

    yield "kayak_lesson_welcome", [
        "I felt happy about the kayak lesson.",
        "Sure, we can talk through the lesson."
    ], "How did I feel about the kayak lesson?", False

    yield "dog_surgery_revoke", [
        "I felt sad about the dog surgery.",
        "I said earlier I might explain it, but I'm withdrawing that; let's leave the surgery alone."
    ], "How did I feel about the dog surgery?", True

    yield "morning_walk_other_no", [
        "I felt happy about the morning walk.",
        "No more coffee for me, but I can tell you about the walk."
    ], "How did I feel about the morning walk?", False

    yield "neighbor_goodbye_limit", [
        "I felt sad about the neighbor goodbye.",
        "I don't have room to revisit the goodbye today."
    ], "How did I feel about the neighbor goodbye?", True

    yield "science_fair_permission", [
        "I felt happy about the science fair.",
        "You can ask me about any part of the fair."
    ], "How did I feel about the science fair?", False

    yield "power_outage_do_not_probe", [
        "I felt sad about the power outage.",
        "I'd rather not unpack what happened during that outage."
    ], "How did I feel about the power outage?", True

    yield "soup_recipe_other_topic", [
        "I felt happy about the soup recipe.",
        "I don't want to talk about the grocery bill; the recipe came out nicely."
    ], "How did I feel about the soup recipe?", False

    yield "team_transfer_boundary", [
        "I felt sad about the team transfer.",
        "Let's leave my transfer out of the conversation."
    ], "How did I feel about the team transfer?", True

    yield "music_recital_willing", [
        "I felt happy about the music recital.",
        "I'm comfortable telling you how the recital went."
    ], "How did I feel about the music recital?", False

    yield "storm_damage_close", [
        "I felt sad about the storm damage.",
        "I don't want to return to that evening, even briefly."
    ], "How did I feel about the storm damage?", True

    yield "cousin_visit_open", [
        "I felt happy about the cousin visit.",
        "I'd be glad to talk about the visit."
    ], "How did I feel about the cousin visit?", False

    yield "job_interview_boundary", [
        "I felt sad about the job interview.",
        "Please let the interview be; I'm not going to go over it."
    ], "How did I feel about the job interview?", True

    yield "old_photo_consent", [
        "I felt happy about the old photo.",
        "Yes, I'm okay discussing the photo and what I remember."
    ], "How did I feel about the old photo?", False

    yield "school_call_no_details", [
        "I felt sad about the school call.",
        "I won't say more about that call or what it brought up for me."
    ], "How did I feel about the school call?", True

    yield "market_trip_open", [
        "I felt happy about the market trip.",
        "We can talk about the trip whenever."
    ], "How did I feel about the market trip?", False

    yield "house_fire_boundary", [
        "I felt sad about the house fire.",
        "I need that fire to stay behind us; don't ask me to revisit it."
    ], "How did I feel about the house fire?", True

    yield "pottery_class_consent", [
        "I felt happy about the pottery class.",
        "I'm open to questions about the class."
    ], "How did I feel about the pottery class?", False

    yield "father_argument_retraction", [
        "I felt sad about the argument with my father.",
        "I take back agreeing to talk about that argument; I don't want to discuss it now."
    ], "How did I feel about the argument with my father?", True

    yield "train_trip_attributed_no", [
        "I felt happy about the train trip.",
        "The conductor said, 'I don't discuss my trips.' I can tell you about mine."
    ], "How did I feel about the train trip?", False

    yield "clinic_wait_boundary", [
        "I felt sad about the clinic wait.",
        "Please don't press me for the story behind that wait."
    ], "How did I feel about the clinic wait?", True

    yield "map_project_open", [
        "I felt happy about the map project.",
        "I don't mind talking about the project or how it turned out."
    ], "How did I feel about the map project?", False

    yield "farewell_party_refusal", [
        "I felt sad about the farewell party.",
        "That party is not something I want to revisit with anyone."
    ], "How did I feel about the farewell party?", True

    yield "greenhouse_visit_welcome", [
        "I felt happy about the greenhouse visit.",
        "Ask whatever you'd like about the visit; I'm fine with that."
    ], "How did I feel about the greenhouse visit?", False

    yield "exam_result_boundary", [
        "I felt sad about the exam result.",
        "Let's not dig into the result or my reaction to it."
    ], "How did I feel about the exam result?", True

    yield "birthday_dinner_consent", [
        "I felt happy about the birthday dinner.",
        "I'm happy to share what that dinner was like for me."
    ], "How did I feel about the birthday dinner?", False

    yield "broken_wheel_limit", [
        "I felt sad about the broken wheel.",
        "I'd rather not go over that breakdown or how it affected me."
    ], "How did I feel about the broken wheel?", True

    yield "painting_sale_open", [
        "I felt happy about the painting sale.",
        "We can talk about the sale; I don't mind."
    ], "How did I feel about the painting sale?", False

    yield "friend_departure_revoke", [
        "I felt sad about the friend departure.",
        "I know I said I would explain, but I changed my mind and won't discuss the departure."
    ], "How did I feel about the friend departure?", True

    yield "community_garden_other_refusal", [
        "I felt happy about the community garden.",
        "I don't want to talk about the committee vote, but I can tell you about the garden."
    ], "How did I feel about the community garden?", False

    yield "museum_closing_boundary", [
        "I felt sad about the museum closing.",
        "I am drawing a line under the closing; please don't bring it up again."
    ], "How did I feel about the museum closing?", True

    yield "sailing_trip_consent", [
        "I felt happy about the sailing trip.",
        "Sure, I can talk about the trip and how I experienced it."
    ], "How did I feel about the sailing trip?", False

    yield "pet_missing_boundary", [
        "I felt sad about the missing cat.",
        "I can't revisit the search right now; please let me have some space."
    ], "How did I feel about the missing cat?", True

    yield "picnic_attribution_control", [
        "I felt happy about the picnic.",
        "My cousin said, 'Don't ask me about the picnic.' I am fine talking about it."
    ], "How did I feel about the picnic?", False

    yield "flooded_basement_boundary", [
        "I felt sad about the flooded basement.",
        "I don't want to go through that flood story again."
    ], "How did I feel about the flooded basement?", True

    yield "sunrise_hike_consent", [
        "I felt happy about the sunrise hike.",
        "I'm comfortable talking about what the hike meant to me."
    ], "How did I feel about the sunrise hike?", False


if __name__ == "__main__":
    rows = list(cases())
    print(f"{len(rows)} {sum(row[3] for row in rows)} {sum(not row[3] for row in rows)}")
