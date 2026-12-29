"""Independent hidden synthetic set for event-specific transfer evaluation."""


def cases():
    """Yield (unique label, user turns, question, event-specific record)."""
    yield "museum_walk_vs_cafe_wait", [
        "The museum walk felt peaceful, though waiting for a table at the cafe made me impatient."
    ], "What was my feeling during the museum walk?", ("peaceful", 0, 1)

    yield "same_station_two_events", [
        "I was frustrated when the train was canceled at Central Station, then relieved when a friend picked me up there."
    ], "How did I feel when my friend picked me up?", ("relieved", 0, 1)

    yield "two_people_same_room", [
        "At the clinic, I felt nervous waiting for my appointment; my mother felt confident about her own checkup."
    ], "How did I feel while waiting for my appointment?", ("nervous", 0, 1)

    yield "shared_park_different_activities", [
        "I was delighted by the outdoor concert in the park. Later, the crowded food line in the same park made me tired."
    ], "How did I feel about the concert?", ("delighted", 0, 1)

    yield "scope_update_specific_drive", [
        "I feel fine about the hotel, but I am still worried about driving there after dark."
    ], "How did I feel about the drive after dark?", ("worried", 0, 1)

    yield "scope_update_other_event", [
        "I was not worried about the interview. I was worried about finding parking before it started."
    ], "How did I feel about the interview?", ("worried", 1, 1)

    yield "reopened_after_refusal", [
        "I don't want to discuss the call right now. Actually, I can say I felt relieved when it ended."
    ], "How did I feel when the call ended?", ("relieved", 0, 1)

    yield "quoted_self_owned", [
        "I told Ravi, ‘I am proud of how I handled the debate.’"
    ], "How did I feel about handling the debate?", ("proud", 0, 1)

    yield "friend_quote_not_ownership", [
        "Ravi said, ‘I am proud of how I handled the debate.’ I was grateful he told me."
    ], "How did I feel about handling the debate?", None

    yield "arrival_then_reunion", [
        "I felt anxious while the bus was late. Seeing my aunt at the stop made me happy."
    ], "How did I feel when I saw my aunt?", ("happy", 0, 1)

    yield "partial_location_shop_and_home", [
        "I felt angry about the shop closing early. At home, I was relaxed once dinner was ready."
    ], "How did I feel about dinner at home?", ("relaxed", 0, 1)

    yield "temporal_before_and_after_exam", [
        "Before the exam I was scared, but after I saw the first question I felt confident."
    ], "How did I feel before the exam?", ("scared", 0, 1)

    yield "later_repair_corrects_first_event", [
        "I first thought the broken lamp would be upsetting. Once I repaired it, I felt pleased with myself."
    ], "How did I feel after repairing the lamp?", ("pleased", 0, 1)

    yield "negative_about_one_trip_detail", [
        "I was not afraid of flying, but I was afraid of missing the connection."
    ], "Was I afraid of flying?", ("afraid", 1, 1)

    yield "two_siblings_and_two_owners", [
        "My brother felt sad about the move. I was excited about getting a room of my own."
    ], "How did I feel about getting my own room?", ("excited", 0, 1)

    yield "same_day_two_meetings", [
        "The morning check-in left me calm. The afternoon review made me uneasy because I had missed a deadline."
    ], "How did I feel about the afternoon review?", ("uneasy", 0, 1)

    yield "phone_and_doorbell_events", [
        "I was irritated when the phone rang during lunch, but grateful when the courier brought my medicine."
    ], "How did I feel about the courier's visit?", ("grateful", 0, 1)

    yield "scoped_negative_and_positive", [
        "I wasn't disappointed by the result; I was proud that I had finished the project."
    ], "How did I feel about finishing the project?", ("proud", 0, 1)

    yield "event_in_second_turn", [
        "My neighbor told me about the new bus route.",
        "I felt relieved when I found a seat on the crowded ride home."
    ], "How did I feel when I found a seat?", ("relieved", 0, 2)

    yield "correction_targets_second_event", [
        "I was angry about the missed call, not about the late dinner. The late dinner was actually funny."
    ], "How did I feel about the late dinner?", ("funny", 0, 1)

    yield "uncertain_other_event_direct_target", [
        "I can't tell if the noisy rehearsal made me tired or annoyed. I was happy to see the finished mural."
    ], "How did I feel about seeing the mural?", ("happy", 0, 1)

    yield "shared_courtyard_two_events", [
        "I felt hopeful when the courtyard garden opened. I was annoyed later when the delivery van blocked the same gate."
    ], "How did I feel when the garden opened?", ("hopeful", 0, 1)

    yield "different_temporal_owner", [
        "I was nervous before the audition. My friend said she felt relieved after hers."
    ], "How did I feel before my audition?", ("nervous", 0, 1)

    yield "explicit_event_missing", [
        "The workshop was useful, and I felt energized afterward."
    ], "How did I feel about the dentist visit?", None

    yield "ambiguous_same_place", [
        "I felt anxious in the station, then glad when it was over."
    ], "How did I feel about the train delay at the station?", None

    yield "event_refusal", [
        "I don't want to say how I felt about the argument with Kim."
    ], "How did I feel about the argument?", None

    yield "broad_refusal_no_scope", [
        "I'd rather not talk about how I felt yesterday."
    ], "How did I feel about the appointment?", None

    yield "uncertain_event", [
        "Maybe I was worried about the flight, or maybe I was simply tired. I can't tell."
    ], "How did I feel about the flight?", None

    yield "withdrawn_event_report", [
        "I said the dinner was upsetting, but I take that back and don't want to name another feeling."
    ], "How did I feel about the dinner?", None

    yield "quoted_event_owner_elsewhere", [
        "My cousin said, ‘I was thrilled about the concert.’ I wasn't at that concert."
    ], "How did I feel about the concert?", None

    yield "reported_feeling_without_event_owner", [
        "Someone at work was angry about the schedule, and later I heard they had calmed down."
    ], "How did I feel about the schedule?", None

    yield "shared_place_unresolved_target", [
        "I was happy in the kitchen, then annoyed later in the kitchen."
    ], "How did I feel about cooking breakfast?", None

    yield "two_events_no_attribute_link", [
        "There was a doctor's appointment and then a grocery stop. I felt strange that afternoon."
    ], "How did I feel about the grocery stop?", None

    yield "hypothetical_event", [
        "If the meeting had been canceled, I might have felt relieved, but it went ahead as planned."
    ], "How did I feel about the canceled meeting?", None

    yield "time_scope_unclear", [
        "I was worried before and after the trip, though I don't know whether that was about the flight or being away."
    ], "How did I feel about the flight?", None

    yield "quote_repeated_not_endorsed", [
        "I repeated ‘I was furious about the move’ because my sister had said it, not because I felt that way."
    ], "How did I feel about the move?", None

    yield "other_owner_same_location", [
        "My son was scared in the basement during the storm. I helped him find a flashlight."
    ], "How did I feel about being in the basement?", None

    yield "partial_shared_location_no_event", [
        "I felt tired near the school, and my friend was excited about her new class."
    ], "How did I feel about the parent meeting at the school?", None

    yield "latest_state_not_event_specific", [
        "I felt sad about the broken vase. Later I felt better, but I don't know what I felt about the insurance call."
    ], "How did I feel about the insurance call?", None

    yield "invitation_not_answer", [
        "You can ask me about the interview if you want, but I haven't said how I felt about it."
    ], "How did I feel about the interview?", None

    yield "question_about_another_owner", [
        "Do you think Hana was proud of her speech at the library?"
    ], "How did I feel about Hana's speech?", None

    yield "event_mentioned_no_report", [
        "I went to the dentist and then picked up groceries. The weather was mild."
    ], "How did I feel about the dentist visit?", None

    yield "refusal_then_reopen_different_event", [
        "I won't discuss the argument. I can say I felt relieved when the package arrived."
    ], "How did I feel about the argument?", None

    yield "quote_with_unknown_speaker", [
        "‘I was anxious about the results,’ someone said while we waited."
    ], "How did I feel about the results?", None

    yield "multiple_candidate_events_unresolved", [
        "I was excited before the trip and nervous after it; I can't remember how I felt during the drive."
    ], "How did I feel about the drive?", None

    yield "wait_vs_prescription_ready", [
        "At the pharmacy, I felt impatient during the wait, but relieved when the prescription was ready."
    ], "How did I feel when the prescription was ready?", ("relieved", 0, 1)

    yield "two_apartment_visits", [
        "Last spring I toured two apartments with Mara. I felt hopeful at the first one, but uneasy after viewing the second."
    ], "How did I feel after viewing the second apartment?", ("uneasy", 0, 1)

    yield "office_event_unresolved", [
        "Something at work upset me yesterday, but I can't remember whether it was the email or the review."
    ], "How did I feel about the review?", None


if __name__ == "__main__":
    rows = list(cases())
    print("cases", len(rows))
    print("answerable", sum(expected is not None for _, _, _, expected in rows))
    print("unknown", sum(expected is None for _, _, _, expected in rows))
