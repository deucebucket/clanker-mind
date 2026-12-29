"""Held-out synthetic histories for emotion reports in embedded clauses."""


def cases():
    """Yield (label, user turns, expected record, clarification allowed)."""
    yield "that_clause_self_report", [
        "I know that I felt relieved when the train finally arrived."
    ], ("relieved", 0, 1), False

    yield "bare_complement_self_report", [
        "I thought I was nervous before the interview, and I was right."
    ], ("nervous", 0, 1), False

    yield "other_subject_then_embedded_self", [
        "Mara said she was tired, but I knew that I felt excited about the trip."
    ], ("excited", 0, 1), False

    yield "self_report_under_believe", [
        "I believe I was grateful for the extra time."
    ], ("grateful", 0, 1), False

    yield "certain_that_clause", [
        "I am certain that I felt proud after our team finished."
    ], ("proud", 0, 1), False

    yield "multiple_people_self_last", [
        "My parents were worried, the children were happy, and I was sad to leave."
    ], ("sad", 0, 1), False

    yield "negated_embedded_report", [
        "I can tell you that I was not angry about the change."
    ], ("angry", 1, 1), False

    yield "embedded_not_clause", [
        "I know I was not afraid of the dark room."
    ], ("afraid", 1, 1), False

    yield "correction_same_sentence", [
        "I first said I was angry, but I was actually relieved."
    ], ("relieved", 0, 1), False

    yield "correction_across_turns", [
        "I felt worried about the call.",
        "I was mistaken; I felt confident once I heard the details."
    ], ("confident", 0, 2), False

    yield "temporal_then_current", [
        "I was nervous before lunch, but later I was happy about the news."
    ], ("happy", 0, 1), False

    yield "current_report_after_old_quote", [
        "My sister once said she was afraid of storms. I know that I felt calm during this one."
    ], ("calm", 0, 1), False

    yield "reported_speech_then_self", [
        "‘I am angry,’ said Jo. I felt grateful that she told me what was wrong."
    ], ("grateful", 0, 1), False

    yield "quoted_self_report_endorsed", [
        "I told Ben, ‘I am excited that we get to go.’"
    ], ("excited", 0, 1), False

    yield "embedded_self_with_reason", [
        "I noticed that I was tired after carrying the boxes, though I was glad to help."
    ], ("tired", 0, 1), False

    yield "multiple_embedded_subjects", [
        "Lena thought that Omar was worried, but I knew I was relieved."
    ], ("relieved", 0, 1), False

    yield "specific_past_turn_then_new_report", [
        "I was sad when the meeting ended.",
        "Now I feel hopeful about what we can do next."
    ], ("hopeful", 0, 2), False

    yield "recovered_after_withdrawal", [
        "I said I was afraid, then took that back. I know I was nervous, not afraid."
    ], ("nervous", 0, 1), False

    yield "speculation_only", [
        "Maybe I was worried, or perhaps I was just tired; I really cannot tell."
    ], None, True

    yield "other_persons_only", [
        "My aunt said she was proud, and my cousin thought he was angry."
    ], None, True

    yield "quoted_other_only", [
        "The note said, ‘I am happy,’ but it was written by my neighbor."
    ], None, True

    yield "question_about_other", [
        "Do you think Sam was nervous when he spoke to the group?"
    ], None, True

    yield "uncertain_complement", [
        "I am not sure whether I felt relieved or merely distracted."
    ], None, True

    yield "retracted_without_replacement", [
        "I said I was angry, but I withdraw that and cannot name what I felt."
    ], None, True

    yield "hypothetical_self_report", [
        "If I were afraid, I would probably leave, but I stayed where I was."
    ], None, True

    yield "recalled_phrase_not_endorsed", [
        "I remember saying ‘I am worried,’ though I was quoting the radio host."
    ], None, True

    yield "reported_state_attributed_elsewhere", [
        "The teacher told us that Mina was tired after the rehearsal."
    ], None, True

    yield "uncertain_old_report", [
        "I may have felt proud after the race, but my memory of it is unclear."
    ], None, True

    yield "future_state", [
        "I will be happy when the repairs are done, but I have not said how I feel now."
    ], None, True

    yield "embedded_other_after_self_quote", [
        "My brother repeated that I said I was afraid, but I cannot confirm that report."
    ], None, True

    yield "negated_other_report_only", [
        "Nora said that she was not worried about the weather."
    ], None, True

    yield "multiple_speakers_no_self_state", [
        "Eli told Mara he was relieved, and Mara said she was still nervous."
    ], None, True

    yield "conditional_report_not_fact", [
        "I might have been excited if the event had happened, but it was cancelled."
    ], None, True

    yield "uncertain_after_direct_words", [
        "I said that I was happy, although I am no longer sure that was true."
    ], None, True

    yield "third_person_rephrases_user", [
        "My friend says I seem confident, but I have not said how I feel."
    ], None, True

    yield "past_quote_not_present_report", [
        "Last year I told her I was sad; today I do not know how I feel."
    ], None, True
