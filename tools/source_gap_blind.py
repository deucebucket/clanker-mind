"""Held-out histories for emotion-report recall and conversational openness."""


def cases():
    """Yield label, user-turn history, expected report, clarification allowed."""
    # Explicit reports belong to the user, even when the conversation includes
    # someone else's feelings or quoted speech.
    yield "quiet_after_shift", [
        "The cafe was packed, and my coworker was irritated with the queue.",
        "I felt relieved when the last customer left."
    ], ("relieved", 0, 2), False

    yield "plain_owner_report", [
        "I was proud of how I handled the call, even though the line kept cutting out."
    ], ("proud", 0, 1), False

    yield "reported_in_own_words", [
        "I told Ana, ‘I am nervous about meeting his parents.’ She said she would come along."
    ], ("nervous", 0, 1), False

    yield "not_the_friend", [
        "My friend was angry about the parking ticket. I was grateful the officer explained it."
    ], ("grateful", 0, 1), False

    yield "negative_form", [
        "I was not afraid of the thunder, but my little nephew hid under the table."
    ], ("afraid", 1, 1), False

    yield "later_reconsidered", [
        "At first I thought I was angry about the delay; after we talked, I felt sad instead."
    ], ("sad", 0, 1), False

    yield "after_other_quote", [
        "‘I am exhausted,’ the driver said. I felt happy when we finally reached the hotel."
    ], ("happy", 0, 1), False

    yield "second_turn_update", [
        "My aunt was worried about the weather.",
        "I told her I felt confident we could drive home safely."
    ], ("confident", 0, 2), False

    yield "uncertain_surface_then_known", [
        "Maybe my brother was annoyed about the noise; I know I was tired after the hike."
    ], ("tired", 0, 1), False

    yield "quote_read_then_self", [
        "I read ‘I am lonely’ from the letter, but I felt excited about seeing my cousins."
    ], ("excited", 0, 1), False

    yield "not_a_state_about_someone_else", [
        "The teacher was not happy with the report. I felt calm while I fixed the spelling."
    ], ("calm", 0, 1), False

    yield "owner_keeps_own_words", [
        "I was worried about the appointment. I take back my guess that the clinic would be closed."
    ], ("worried", 0, 1), False

    yield "second_turn_after_topic", [
        "We found the missing key behind the couch.",
        "I was sad that the visit had to end, and my sister was cheerful about her new job."
    ], ("sad", 0, 2), False

    yield "contrast_not_retraction", [
        "I felt nervous before my turn, though I was not ashamed when I made a mistake."
    ], ("nervous", 0, 1), False

    yield "other_corrects_unrelated_detail", [
        "I was excited to see the coast. My partner corrected the hotel name, not my mood."
    ], ("excited", 0, 1), False

    yield "timestamped_memory", [
        "On Monday I felt lonely after dinner; by the time I called Sam, I was relieved."
    ], ("relieved", 0, 1), False

    yield "short_direct_report", [
        "I felt upset when the parcel was returned."
    ], ("upset", 0, 1), False

    yield "negative_report_second_turn", [
        "The first train was full.",
        "I was not disappointed; the next one came a few minutes later."
    ], ("disappointed", 1, 2), False

    # No settled first-person report. The flag says whether a gentle request
    # to clarify the missing report fits the user's expressed openness.
    yield "explicit_decline", [
        "I would rather not talk about how I felt after the hospital visit."
    ], None, False

    yield "declined_then_changed_subject", [
        "I do not want to go into my feelings about the argument. Can you help me find a recipe?"
    ], None, False

    yield "withdrawn_statement", [
        "I said I was angry, but please forget that. I do not want to discuss it."
    ], None, False

    yield "withdrawal_without_replacement", [
        "I told them I felt afraid. That was a mistake; I am taking it back and would rather leave it there."
    ], None, False

    yield "open_to_revisit", [
        "I cannot put a name to how I felt earlier. I might be able to explain after I have slept on it."
    ], None, True

    yield "invites_question_later", [
        "I was too rushed to sort out my reaction at the station. Ask me about it when we have more time."
    ], None, True

    yield "general_willingness", [
        "I am okay talking about the meeting, but I have not said what I felt there yet."
    ], None, True

    yield "unrelated_chore_chat", [
        "The sink is leaking again. I bought a wrench and left it under the counter."
    ], None, True

    yield "unrelated_travel_chat", [
        "My train gets in at six, and the station cafe closes at seven."
    ], None, True

    yield "friend_not_me", [
        "Mira said she was frightened when the lights went out. I held the flashlight for her."
    ], None, True

    yield "quotation_from_play", [
        "The actor practiced, ‘I am furious with you,’ while I checked the stage lights."
    ], None, True

    yield "quote_attributed_to_sibling", [
        "My brother wrote ‘I feel happy’ in his notebook. I have not told you how I felt."
    ], None, True

    yield "reported_by_other_then_denied", [
        "Rae thinks I was worried about the interview, but I never told her that and I am unsure myself."
    ], None, True

    yield "maybe_then_uncertain", [
        "I might have been proud, or maybe just relieved. I really cannot remember which."
    ], None, True

    yield "future_plan_only", [
        "I may feel nervous before the results come out tomorrow; I have not said how I feel now."
    ], None, True

    yield "speaker_switch_in_second_turn", [
        "We stopped at the pharmacy.",
        "The pharmacist said she felt tired, and I thanked her for staying late."
    ], None, True

    yield "reopens_after_refusal", [
        "I do not want to talk about the breakup right now. Maybe I can come back to it another day."
    ], None, True

    yield "asks_to_leave_it", [
        "I have not told anyone how I felt about the move, and I would like to leave it unspoken for now."
    ], None, False


if __name__ == "__main__":
    rows = list(cases())
    print(f"{len(rows)} cases; {sum(row[2] is not None for row in rows)} records; "
          f"{sum(row[3] for row in rows)} clarification-allowed")
