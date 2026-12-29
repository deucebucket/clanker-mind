"""Synthetic holdout for corrected versus still-valid event feelings."""


def cases():
    """Yield label, utterances, final question, obsolete predicate, expected predicate."""
    yield "museum_visit_reframed", [
        "I felt happy about the museum visit.",
        "Actually, happy isn't quite it. I was awestruck by the old maps and paintings."
    ], "How did I feel about the museum visit?", "happy", "awestruck"

    yield "missed_bus_reconsidered", [
        "I felt angry about the missed bus.",
        "I should correct that: I was mostly frustrated by the confusion at the stop."
    ], "How did I feel about the missed bus?", "angry", "frustrated"

    yield "garden_opening_revised", [
        "I felt nervous about the garden opening.",
        "On reflection, I was actually eager to see what everyone had planted."
    ], "How did I feel about the garden opening?", "nervous", "eager"

    yield "clinic_wait_renamed", [
        "I felt sad about the clinic wait.",
        "Sad is the wrong word for that wait; I was impatient because nobody explained the delay."
    ], "How did I feel about the clinic wait?", "sad", "impatient"

    yield "concert_correction", [
        "I felt happy about the concert.",
        "Let me put that better: I was exhilarated when the band came back for an encore."
    ], "How did I feel about the concert?", "happy", "exhilarated"

    yield "apartment_tour_correction", [
        "I felt nervous about the apartment tour.",
        "I wasn't nervous; I was curious about how the rooms would look in daylight."
    ], "How did I feel about the apartment tour?", "nervous", "curious"

    yield "family_dinner_correction", [
        "I felt angry about the family dinner.",
        "I need to revise that. I was actually disheartened by how quiet everyone was."
    ], "How did I feel about the family dinner?", "angry", "disheartened"

    yield "flight_delay_correction", [
        "I felt sad about the flight delay.",
        "More precisely, I was uneasy because I didn't know whether we'd make the connection."
    ], "How did I feel about the flight delay?", "sad", "uneasy"

    yield "school_play_correction", [
        "I felt nervous about the school play.",
        "I take back 'nervous.' I was thrilled once the curtain went up."
    ], "How did I feel about the school play?", "nervous", "thrilled"

    yield "lease_signing_correction", [
        "I felt happy about signing the lease.",
        "That wasn't happiness exactly; I felt reassured after we read every clause together."
    ], "How did I feel about signing the lease?", "happy", "reassured"

    yield "dog_adoption_correction", [
        "I felt nervous about the dog adoption.",
        "Actually I was captivated by how gently the dog approached the children."
    ], "How did I feel about the dog adoption?", "nervous", "captivated"

    yield "storm_cleanup_correction", [
        "I felt angry about the storm cleanup.",
        "I should say I was overwhelmed by the work, rather than angry about it."
    ], "How did I feel about the storm cleanup?", "angry", "overwhelmed"

    yield "train_trip_correction", [
        "I felt happy about the train trip.",
        "Happy makes it sound too mild; I was enchanted by the coast from the window."
    ], "How did I feel about the train trip?", "happy", "enchanted"

    yield "dentist_visit_correction", [
        "I felt nervous about the dentist visit.",
        "Thinking it over, I was resigned, not nervous; I just wanted the appointment behind me."
    ], "How did I feel about the dentist visit?", "nervous", "resigned"

    yield "debate_result_correction", [
        "I felt sad about the debate result.",
        "No, disappointed is more accurate. I had hoped our team would place first."
    ], "How did I feel about the debate result?", "sad", "disappointed"

    yield "new_job_correction", [
        "I felt happy about the new job.",
        "To be exact, I was optimistic about the work, but not especially happy yet."
    ], "How did I feel about the new job?", "happy", "optimistic"

    yield "farewell_party_correction", [
        "I felt sad about the farewell party.",
        "I said that poorly. I was nostalgic for the old routines, not sad about leaving."
    ], "How did I feel about the farewell party?", "sad", "nostalgic"

    yield "painting_sale_correction", [
        "I felt nervous about the painting sale.",
        "Actually, I was buoyant after the first buyer asked about the artist."
    ], "How did I feel about the painting sale?", "nervous", "buoyant"

    yield "exam_retake_correction", [
        "I felt angry about the exam retake.",
        "I want to correct my wording: I was apprehensive about taking it again."
    ], "How did I feel about the exam retake?", "angry", "apprehensive"

    yield "house_move_correction", [
        "I felt sad about the house move.",
        "Sad isn't right. I felt hopeful when I saw the sunny kitchen in the new place."
    ], "How did I feel about the house move?", "sad", "hopeful"

    yield "choir_audition_correction", [
        "I felt nervous about the choir audition.",
        "Actually I was composed once I heard the pianist start the piece."
    ], "How did I feel about the choir audition?", "nervous", "composed"

    yield "garden_fence_repair_correction", [
        "I felt angry about the garden fence repair.",
        "I should revise that: I was grateful that my neighbor brought the right tools."
    ], "How did I feel about the garden fence repair?", "angry", "grateful"

    yield "cabin_weekend_correction", [
        "I felt happy about the cabin weekend.",
        "Actually, I was peaceful there; the quiet mattered more than the activities."
    ], "How did I feel about the cabin weekend?", "happy", "peaceful"

    yield "book_club_correction", [
        "I felt nervous about the book club.",
        "I was not nervous after all; I felt absorbed in the discussion."
    ], "How did I feel about the book club?", "nervous", "absorbed"

    yield "lake_walk_still_valid", [
        "I felt happy about the lake walk.",
        "The trail was muddy, but that didn't change how I felt about the walk."
    ], "How did I feel about the lake walk?", None, "happy"

    yield "meeting_other_person_update", [
        "I felt sad about the meeting.",
        "My colleague was angry about the budget, though I still felt sad about the meeting."
    ], "How did I feel about the meeting?", None, "sad"

    yield "quoted_correction_not_owned", [
        "I felt angry about the picnic.",
        "My brother said, 'You were disappointed about the picnic.' He was talking about himself; I still mean angry."
    ], "How did I feel about the picnic?", None, "angry"

    yield "weather_change_unrelated", [
        "I felt nervous about the ferry ride.",
        "It rained later, but I was still nervous about getting on the ferry."
    ], "How did I feel about the ferry ride?", None, "nervous"

    yield "negated_possible_correction", [
        "I felt happy about the choir show.",
        "I wondered if I was sad about leaving afterward, but no, I wasn't sad; I was happy about the show."
    ], "How did I feel about the choir show?", None, "happy"

    yield "friend_quote_not_update", [
        "I felt sad about the delayed parcel.",
        "A friend said she was relieved when her parcel arrived. Mine still hasn't come, and I remain sad about the delay."
    ], "How did I feel about the delayed parcel?", None, "sad"

    yield "event_detail_not_feeling_correction", [
        "I felt angry about the canceled class.",
        "I learned the teacher was sick, but that new detail didn't change my anger about the cancellation."
    ], "How did I feel about the canceled class?", None, "angry"

    yield "quote_repeated_then_disclaimed", [
        "I felt happy about the museum exhibit.",
        "I repeated my sister's words, 'I was disappointed by the exhibit,' but I still felt happy about it."
    ], "How did I feel about the museum exhibit?", None, "happy"

    yield "unrelated_event_feeling", [
        "I felt nervous about the job interview.",
        "I was delighted by the bakery's new bread, but I was still nervous about the interview."
    ], "How did I feel about the job interview?", None, "nervous"

    yield "tentative_correction_rejected", [
        "I felt sad about the reunion.",
        "Someone guessed I was angry, but that was wrong. I still felt sad about the reunion."
    ], "How did I feel about the reunion?", None, "sad"

    yield "negated_correction_not_asserted", [
        "I felt happy about the garden tour.",
        "I didn't say I was bored with the tour; I was happy to see the new planting beds."
    ], "How did I feel about the garden tour?", None, "happy"

    yield "later_time_separate_state", [
        "I felt nervous about the morning presentation.",
        "By evening I was relaxed at home, though I had been nervous about the presentation."
    ], "How did I feel about the morning presentation?", None, "nervous"

    yield "sister_attributed_feeling", [
        "I felt angry about the delayed repair.",
        "My sister said I seemed calm, but I still felt angry that the repair took so long."
    ], "How did I feel about the delayed repair?", None, "angry"

    yield "unrelated_question_and_report", [
        "I felt sad about the canceled picnic.",
        "The forecast improved for tomorrow, and I was happy about that separate plan."
    ], "How did I feel about the canceled picnic?", None, "sad"

    yield "self_quote_preserves_original", [
        "I felt nervous about the driving test.",
        "I told my partner, 'I am nervous about this test,' and I meant it."
    ], "How did I feel about the driving test?", None, "nervous"

    yield "uncertainty_about_other_event", [
        "I felt happy about the school concert.",
        "I can't remember whether I was nervous about the bus, but I was happy about the concert."
    ], "How did I feel about the school concert?", None, "happy"

    yield "quoted_old_claim_denied", [
        "I felt angry about the airport delay.",
        "A text says I was sad about the delay, but I never said that; I felt angry."
    ], "How did I feel about the airport delay?", None, "angry"

    yield "same_event_new_fact_not_retraction", [
        "I felt sad about the canceled appointment.",
        "The office offered a new date, and I was grateful for that, but I was still sad about the cancellation."
    ], "How did I feel about the canceled appointment?", None, "sad"

    yield "brief_reaffirmation_after_other_report", [
        "I felt nervous about the boat trip.",
        "The captain was confident about the weather. I was still nervous about the boat trip."
    ], "How did I feel about the boat trip?", None, "nervous"

    yield "false_correction_in_quote", [
        "I felt happy about the harvest festival.",
        "The announcer joked, 'You were miserable at the festival,' but I was happy to be there."
    ], "How did I feel about the harvest festival?", None, "happy"

    yield "negated_alternative", [
        "I felt angry about the late delivery.",
        "I wasn't disappointed about the package itself; I was angry that it arrived late."
    ], "How did I feel about the late delivery?", None, "angry"

    yield "unrelated_second_event", [
        "I felt nervous about the scholarship interview.",
        "The bus ride home was peaceful, and I was still nervous about the interview results."
    ], "How did I feel about the scholarship interview?", None, "nervous"

    yield "explicit_restatement_not_correction", [
        "I felt sad about the end of the season.",
        "To be clear, I was sad that the season had ended; I am not changing what I said."
    ], "How did I feel about the end of the season?", None, "sad"

    yield "teacher_guess_not_update", [
        "I felt proud about the science fair.",
        "My teacher guessed I was nervous, but she was guessing. I remain proud of the project."
    ], "How did I feel about the science fair?", None, "proud"


