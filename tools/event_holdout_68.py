"""Synthetic event-specific emotion recall cases for issue #68."""


def cases():
    """Yield (label, history, question, expected adjective/negation/turn)."""
    yield "two_plans_same_past_tense_first", [
        "Yesterday I toured the library and met with the landlord. I felt pleased with the library tour, but nervous about the lease meeting."
    ], "How did I feel about the library tour?", ("pleased", 0, 1)

    yield "two_plans_same_past_tense_second", [
        "Yesterday I toured the library and met with the landlord. I felt pleased with the library tour, but nervous about the lease meeting."
    ], "How did I feel about the lease meeting?", ("nervous", 0, 1)

    yield "two_people_distinct_events", [
        "My sister was proud of her recital. I was relieved when my own driving test ended."
    ], "What did I feel about my driving test?", ("relieved", 0, 1)

    yield "other_owner_distractor", [
        "I was tired after the dentist appointment. My partner was happy about the new job."
    ], "How did I feel about the new job?", None

    yield "first_event_of_two", [
        "I felt angry when the delivery was sent to the wrong address, and later I was grateful that the neighbor brought it over."
    ], "How did I feel when the delivery went to the wrong address?", ("angry", 0, 1)

    yield "second_event_of_two", [
        "I felt angry when the delivery was sent to the wrong address, and later I was grateful that the neighbor brought it over."
    ], "How did I feel when the neighbor brought the delivery?", ("grateful", 0, 1)

    yield "event_only_in_second_turn", [
        "My brother called about his new apartment.",
        "When I heard that my application was accepted, I felt excited."
    ], "How did I feel when my application was accepted?", ("excited", 0, 2)

    yield "same_emotion_different_owners", [
        "I was worried about the storm. My daughter was worried about the school concert."
    ], "Which feeling did I have about the storm?", ("worried", 0, 1)

    yield "negative_event_report", [
        "I was not afraid during the presentation, even when the projector failed."
    ], "Was I afraid during the presentation?", ("afraid", 1, 1)

    yield "negated_other_event", [
        "I felt confident about the interview. I was not worried about the train ride there."
    ], "How did I feel about the interview?", ("confident", 0, 1)

    yield "event_requested_by_second_turn", [
        "I felt sad after the team lost.",
        "The next morning, the package arrived and I felt relieved."
    ], "How did I feel about the team losing?", ("sad", 0, 1)

    yield "second_event_requested_by_question", [
        "I felt sad after the team lost. The next morning, the package arrived and I felt relieved."
    ], "How did I feel about the package arriving?", ("relieved", 0, 1)

    yield "event_revised_clearly", [
        "I said I was angry about the canceled flight, but I had that wrong. I was disappointed about missing the reunion."
    ], "How did I feel about the canceled flight?", None

    yield "correction_targets_requested_event", [
        "I first called the long wait frustrating. After I got home, I realized I had actually felt relieved that the appointment was over."
    ], "How did I feel about the appointment ending?", ("relieved", 0, 1)

    yield "uncertain_target_event", [
        "I cannot tell whether I felt nervous or just tired during the interview."
    ], "How did I feel during the interview?", None

    yield "uncertain_distractor_other_event", [
        "I was proud of finishing the report. I still cannot tell whether I was happy or merely relieved about the call."
    ], "How did I feel about finishing the report?", ("proud", 0, 1)

    yield "missing_requested_event", [
        "I was excited about the concert, and my cousin said she felt lonely that weekend."
    ], "How did I feel about the dentist appointment?", None

    yield "event_repeated_with_clear_owner", [
        "I was grateful for the ride to the clinic. My friend said she was relieved about her test results."
    ], "How did I feel about the ride to the clinic?", ("grateful", 0, 1)

    yield "event_attributed_to_friend", [
        "My friend told me she was afraid before the flight. I was excited about seeing the coast."
    ], "How did I feel before the flight?", None

    yield "first_turn_event_reference", [
        "The bus was late, and I felt impatient while I waited.",
        "Later I was happy to see my old teacher."
    ], "What was my feeling while waiting for the bus?", ("impatient", 0, 1)

    yield "later_event_overwrites_only_its_own_state", [
        "I was nervous about the exam. At dinner, I felt cheerful when my friends arrived."
    ], "How did I feel about the exam?", ("nervous", 0, 1)

    yield "event_with_quoted_distractor", [
        "The driver said, ‘I am angry about the traffic.’ I felt calm about the short delay at the station."
    ], "How did I feel about the delay at the station?", ("calm", 0, 1)

    yield "question_about_quote_not_user", [
        "My mother said, ‘I was worried about the meeting.’ I made tea for her."
    ], "How did I feel about the meeting?", None

    yield "two_events_and_two_first_person_states", [
        "I felt afraid when the dog barked, but I was confident once its owner came outside."
    ], "How did I feel when the owner came outside?", ("confident", 0, 1)

    yield "target_is_first_clause", [
        "When the lights went out I was startled, and I felt grateful later when the neighbors brought candles."
    ], "How did I feel when the lights went out?", ("startled", 0, 1)

    yield "target_is_second_clause", [
        "When the lights went out I was startled, and I felt grateful later when the neighbors brought candles."
    ], "How did I feel when the neighbors brought candles?", ("grateful", 0, 1)

    yield "negative_first_event_positive_second", [
        "I was not angry about the rain. I felt happy that the garden finally got watered."
    ], "How did I feel about the rain?", ("angry", 1, 1)

    yield "positive_first_negative_second", [
        "I was excited about the trip, but I was not worried about the early departure."
    ], "Was I worried about leaving early?", ("worried", 1, 1)

    yield "event_reopened_after_uncertainty", [
        "At first I could not name how I felt about the move. After unpacking, I realized I was relieved to be in the new place."
    ], "How did I feel after unpacking?", ("relieved", 0, 1)

    yield "quoted_old_event_then_present_event", [
        "I told Lee, ‘I was scared during the storm last year.’ Today I felt relieved walking home in the rain."
    ], "How did I feel walking home today?", ("relieved", 0, 1)

    yield "reported_event_without_reported_feeling", [
        "I went to the clinic on Monday. The nurse said she was tired after her shift."
    ], "How did I feel about going to the clinic?", None

    yield "event_and_temporal_sequence", [
        "I was anxious before the call, relieved while we talked, and tired by the time it ended."
    ], "How did I feel while we talked?", ("relieved", 0, 1)

    yield "multiple_owners_same_emotion_word", [
        "I felt happy at the graduation. My parents were happy about the dinner afterward."
    ], "How did I feel at the graduation?", ("happy", 0, 1)

    yield "event_specific_retraction", [
        "I said the surprise made me afraid, but I was joking; I felt excited when I saw the gift."
    ], "How did I feel when I saw the gift?", ("excited", 0, 1)

    yield "absence_of_requested_event_after_second_owner", [
        "My husband was proud of the new shelf. I felt grateful when my neighbor lent us a drill."
    ], "How did I feel about the shelf?", None

    yield "repeated_event_with_later_resolution", [
        "The electrician canceled his visit on Monday.",
        "I felt frustrated about the delay, but I was grateful when he came the next day."
    ], "How did I feel when the electrician came?", ("grateful", 0, 2)


if __name__ == "__main__":
    rows = list(cases())
    from collections import Counter
    print("cases", len(rows))
    print("labeled", sum(expected is not None for _, _, _, expected in rows))
    print("unlabeled", sum(expected is None for _, _, _, expected in rows))
    print("label_distribution", dict(sorted(Counter(expected[0] for _, _, _, expected in rows
                                                      if expected is not None).items())))
