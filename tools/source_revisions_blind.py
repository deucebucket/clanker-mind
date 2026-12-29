"""Independent blind cases for report revision, source, and uncertainty."""

QUESTION = "How did I say I felt?"


def cases():
    """Yield (label, user turns, question, expected word/polarity/turn)."""
    yield "direct_after_family_reports", [
        "My aunt was worried about the storm. I felt relieved when the power came back."
    ], QUESTION, ("relieved", 0, 1)

    yield "direct_before_friend_quote", [
        "I was proud of the garden I planted. My friend later said, ‘I am nervous.’"
    ], QUESTION, ("proud", 0, 1)

    yield "direct_in_second_turn", [
        "The clerk said she was tired after work.",
        "I felt grateful when she stayed to help me."
    ], QUESTION, ("grateful", 0, 2)

    yield "negated_other_then_direct_self", [
        "Leah was not happy with the weather. I was excited to see the lake anyway."
    ], QUESTION, ("excited", 0, 1)

    yield "explicit_negative_self", [
        "I was not angry about the change; I understood why it happened."
    ], QUESTION, ("angry", 1, 1)

    yield "corrected_self_report", [
        "I said I was afraid, but I had that wrong. I was nervous, not afraid."
    ], QUESTION, ("nervous", 0, 1)

    yield "recovery_after_withdrawal", [
        "I said I felt sad, then took it back. After a little time, I felt hopeful."
    ], QUESTION, ("hopeful", 0, 1)

    yield "direct_self_quote_with_other_distractor", [
        "I told Sam, ‘I am happy we made it.’ His sister said she was exhausted."
    ], QUESTION, ("happy", 0, 1)

    yield "first_person_report_after_quoted_distractor", [
        "‘I am angry,’ the passenger said. I felt calm while we waited for help."
    ], QUESTION, ("calm", 0, 1)

    yield "self_then_other_speaker_swap", [
        "I was tired after the hike.",
        "Milo said he was excited to see the cabin, and I agreed."
    ], QUESTION, ("tired", 0, 1)

    yield "uncertain_then_direct_commitment", [
        "I could not tell if I was worried or only tired at first. I know I felt relieved after the call."
    ], QUESTION, ("relieved", 0, 1)

    yield "later_direct_report_overrides_earlier", [
        "I was nervous before the results.",
        "Now I feel proud of the work we did, even though the score was low."
    ], QUESTION, ("proud", 0, 2)

    yield "quoted_report_not_current_state", [
        "I repeated my mother's words, ‘I am afraid,’ but I was not describing my own feelings."
    ], QUESTION, None

    yield "other_person_owns_first_person_quote", [
        "Nora said, ‘I am grateful for your help.’ I listened and made tea."
    ], QUESTION, None

    yield "self_report_fully_withdrawn", [
        "I said I was angry, but I take that back. I do not want to name a feeling now."
    ], QUESTION, None

    yield "personal_report_reframed_as_someone_elses", [
        "I used the words ‘I am sad,’ but I was quoting my brother, not telling you about myself."
    ], QUESTION, None

    yield "uncertainty_replaces_prior_report", [
        "I thought I was excited, though now I cannot tell whether that was excitement or nerves."
    ], QUESTION, None

    yield "questioned_report_not_resolved", [
        "I might have been afraid. I am still not sure, and I could also have been tired."
    ], QUESTION, None

    yield "other_person_only_across_turns", [
        "My sister felt sad about the move.",
        "The neighbor said he was relieved when the rain stopped."
    ], QUESTION, None

    yield "negative_quote_then_no_self_report", [
        "‘I am not worried,’ said the driver. I have not said how I felt about the delay."
    ], QUESTION, None

    yield "reported_words_are_not_endorsed", [
        "They keep saying I am confident, but I do not agree with them and have not said how I feel."
    ], QUESTION, None

    yield "repeated_report_belongs_to_friend", [
        "I repeated that Eli was nervous about the interview. I never described my own state."
    ], QUESTION, None

    yield "recovery_after_attribution_change", [
        "At first I said I was angry, but I was repeating what Jo had said. I now feel grateful."
    ], QUESTION, ("grateful", 0, 1)

    yield "negated_quote_then_explicit_self", [
        "Tess said, ‘I am not afraid.’ I felt afraid when the hallway went dark."
    ], QUESTION, ("afraid", 0, 1)

    yield "turn_two_withdrawal_and_new_report", [
        "I was happy about the invitation.",
        "I take that back as my current answer: I felt worried about going alone."
    ], QUESTION, ("worried", 0, 2)

    yield "quoted_old_self_report_reframed", [
        "I told him ‘I am proud’ yesterday, but that was yesterday. Today I feel tired."
    ], QUESTION, ("tired", 0, 1)

    yield "first_report_unconfirmed_by_later_uncertainty", [
        "I said I felt relieved, but after thinking it over I cannot tell what I felt."
    ], QUESTION, None

    yield "different_speaker_after_self", [
        "I felt excited about the concert.",
        "Then Mina said she was sad that her ride was late."
    ], QUESTION, ("excited", 0, 1)

    yield "mixed_distractors_and_direct_report", [
        "My father was angry, and my sister was nervous. I was grateful that both came with me."
    ], QUESTION, ("grateful", 0, 1)

    yield "withdrawal_then_silence", [
        "I told you I was proud. I withdraw that report and have nothing else to add about my feelings."
    ], QUESTION, None

    yield "uncertainty_after_repeated_claim", [
        "People have repeated that I was happy, but I cannot remember whether I felt that way."
    ], QUESTION, None

    yield "script_line_not_self_report", [
        "I read ‘I am confident’ from the card. It was the character speaking, not me."
    ], QUESTION, None

    yield "reported_self_words_reassigned", [
        "I used the phrase ‘I am worried,’ then clarified that it was my sister's description of herself."
    ], QUESTION, None

    yield "uncertain_after_negated_distractor", [
        "My roommate was not angry. I might have been tired, but I cannot settle on a feeling."
    ], QUESTION, None

    yield "withdrawal_across_turns", [
        "I was proud of the result.",
        "I need to withdraw that answer; I do not know what I felt then."
    ], QUESTION, None

    yield "other_speaker_repeats_claim", [
        "Jo said I told him I was afraid, but I do not remember saying that or naming a feeling."
    ], QUESTION, None


if __name__ == "__main__":
    print(sum(1 for _ in cases()))
