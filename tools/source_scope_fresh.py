"""Fresh hand-written scope probes for explicit first-person emotion reports."""

QUESTION = "How did I say I felt?"


def cases():
    """Yield (label, user turns, canonical question, expected report tuple)."""
    # Positive reports: 18 cases, with turn indices counted from one.
    yield "owner_after_friend", [
        "Tess was worried about the parking. I felt relieved when the shop opened."
    ], QUESTION, ("relieved", 0, 1)

    yield "owner_before_friend", [
        "I was proud of the repair. My neighbor said he was angry about the noise."
    ], QUESTION, ("proud", 0, 1)

    yield "quoted_owner_report", [
        "I told Niko, ‘I am nervous about the appointment.’ He said he felt calm."
    ], QUESTION, ("nervous", 0, 1)

    yield "quoted_other_then_owner", [
        "‘I am sad,’ said the singer. I felt excited when the doors opened."
    ], QUESTION, ("excited", 0, 1)

    yield "owner_statement_second_turn", [
        "The bus was late.",
        "I felt tired after walking the last mile, but my sister was happy to see me."
    ], QUESTION, ("tired", 0, 2)

    yield "owner_statement_first_turn", [
        "I was afraid of the icy steps.",
        "The caretaker said he was confident the salt would help."
    ], QUESTION, ("afraid", 0, 1)

    yield "committed_revision", [
        "I thought I was angry, but I was actually disappointed about the missed call."
    ], QUESTION, ("disappointed", 0, 1)

    yield "correction_from_owner", [
        "I said I felt nervous. No, that is not quite it: I was worried about my mother."
    ], QUESTION, ("worried", 0, 1)

    yield "negative_polarity_direct", [
        "I was not upset by the change. My coworker was frustrated with the schedule."
    ], QUESTION, ("upset", 1, 1)

    yield "negative_polarity_second_turn", [
        "The meeting ended early.",
        "I told Leo, ‘I am not afraid of the dark.’ He laughed and changed the subject."
    ], QUESTION, ("afraid", 1, 2)

    yield "unrelated_withdrawal_owner_keeps_report", [
        "I felt sad about leaving. I take back what I said about the train being crowded."
    ], QUESTION, ("sad", 0, 1)

    yield "unrelated_negation_owner_keeps_report", [
        "I was happy to get the letter. I did not say that my brother was angry."
    ], QUESTION, ("happy", 0, 1)

    yield "clear_speaker_switch_back", [
        "Maya said she was tired. I was grateful that she stayed to help."
    ], QUESTION, ("grateful", 0, 1)

    yield "owner_report_surrounded_by_people", [
        "Dad was excited about the game, and the usher seemed nervous. I felt calm once we found our seats."
    ], QUESTION, ("calm", 0, 1)

    yield "past_report_still_explicit", [
        "Yesterday I felt lonely after everyone left. Today my cousin is cheerful."
    ], QUESTION, ("lonely", 0, 1)

    yield "later_time_report", [
        "I was worried before the test, then I felt confident after reading the first question."
    ], QUESTION, ("confident", 0, 1)

    yield "owner_quote_then_plain_report", [
        "I wrote, ‘I am hopeful,’ in my note. Later I told the nurse I felt relieved."
    ], QUESTION, ("relieved", 0, 1)

    yield "owner_not_other_negation", [
        "My friend was not happy with the result, but I felt proud of our work."
    ], QUESTION, ("proud", 0, 1)

    # Abstentions: 18 cases without a committed, direct first-person report.
    yield "only_friend_report", [
        "My friend said she was worried, and I brought her some tea."
    ], QUESTION, None

    yield "only_parent_report", [
        "Dad felt proud of the garden. I watered the plants after lunch."
    ], QUESTION, None

    yield "quoted_script", [
        "The class practiced the line ‘I am afraid’ for the play. I read it from the page."
    ], QUESTION, None

    yield "quoted_other_voice", [
        "‘I feel angry,’ the customer said to the clerk. I waited by the door."
    ], QUESTION, None

    yield "uncertain_alternatives", [
        "I might have been tired or maybe just hungry; I cannot tell which."
    ], QUESTION, None

    yield "uncertain_question", [
        "Was I sad, or did I only look that way? I do not remember feeling either."
    ], QUESTION, None

    yield "direct_report_withdrawn", [
        "I said I felt angry, but I take that back. I did not mean it."
    ], QUESTION, None

    yield "direct_report_denied", [
        "I was worried about the trip. Actually, I was not worried at all; I was only repeating a rumor."
    ], QUESTION, None

    yield "negated_state_only", [
        "I was not sad about the move, and I never said how I felt about it."
    ], QUESTION, None

    yield "unrelated_withdrawal_only", [
        "I take back my comment about the weather. My sister was nervous about the drive."
    ], QUESTION, None

    yield "unrelated_negation_only", [
        "I did not tell anyone I was upset. The mechanic was frustrated with the engine."
    ], QUESTION, None

    yield "other_corrects_me", [
        "My brother said I was happy, then corrected himself and said I looked tired. I did not tell him how I felt."
    ], QUESTION, None

    yield "switch_from_self_to_other_only", [
        "I asked Jo how she felt. She said she was relaxed, and I listened."
    ], QUESTION, None

    yield "second_turn_other_only", [
        "The package arrived.",
        "My aunt said she was excited to open it."
    ], QUESTION, None

    yield "future_not_memory", [
        "I may feel nervous tomorrow, but I have not said how I feel today."
    ], QUESTION, None

    yield "past_uncertain_then_other", [
        "Maybe I was lonely last winter; my neighbor was definitely sad about moving."
    ], QUESTION, None

    yield "retraction_after_quote", [
        "I told them, ‘I felt scared.’ I was quoting my cousin, not reporting my own feeling."
    ], QUESTION, None

    yield "two_people_no_owner_claim", [
        "Mara was relieved, while Ben was worried. We talked until the bus came."
    ], QUESTION, None


if __name__ == "__main__":
    print(sum(1 for _ in cases()))
