"""Blind, hand-written conversations for explicit first-person state reports."""

QUESTION = "How did I say I felt?"


def cases():
    """Yield (label, user turns, question, expected word/polarity/turn)."""
    yield "self_report_amid_family_context", [
        "My brother was furious about the delay, but I felt relieved when the nurse called my name."
    ], QUESTION, ("relieved", 0, 1)

    yield "other_person_before_self", [
        "Mara said she was nervous about the interview. I was confident after I finished my notes."
    ], QUESTION, ("confident", 0, 1)

    yield "other_person_after_self", [
        "I felt sad when the train left. My friend was happy to be going home."
    ], QUESTION, ("sad", 0, 1)

    yield "attributed_quote_distractor", [
        "Dad said, ‘I am angry,’ when the bill arrived. I was grateful that the clerk helped us."
    ], QUESTION, ("grateful", 0, 1)

    yield "self_quote", [
        "I told Leah, ‘I am proud of how we handled that.’ Later she said she was exhausted."
    ], QUESTION, ("proud", 0, 1)

    yield "quoted_words_not_report", [
        "I read the line ‘I am afraid’ aloud for the class, but I felt relieved during the reading."
    ], QUESTION, ("relieved", 0, 1)

    yield "mixed_people_and_quote", [
        "The coach called the team excited. I was tired, though not upset, after the long drive."
    ], QUESTION, ("tired", 0, 1)

    yield "contrastive_correction", [
        "At first I was worried about the test; after the instructions, I felt confident."
    ], QUESTION, ("confident", 0, 1)

    yield "revised_report", [
        "I thought I was angry, but that is not right. I was mostly sad."
    ], QUESTION, ("sad", 0, 1)

    yield "explicit_negation", [
        "I was not afraid when the lights went out; my cousin was curious about the sound instead."
    ], QUESTION, ("afraid", 1, 1)

    yield "negated_other_positive_self", [
        "Nina was not happy with the schedule. I felt excited about the trip anyway."
    ], QUESTION, ("excited", 0, 1)

    yield "self_then_other_turn", [
        "I was nervous before the call.",
        "The caller said she felt relaxed, and I told her I was relieved afterward."
    ], QUESTION, ("relieved", 0, 2)

    yield "self_first_turn_other_second", [
        "I felt sad on the bus.",
        "My cousin said he was cheerful when he arrived."
    ], QUESTION, ("sad", 0, 1)

    yield "speaker_swap_quote", [
        "I asked Omar how he felt. He said, ‘I am worried.’ I felt relieved while I listened."
    ], QUESTION, ("relieved", 0, 1)

    yield "uncertain_but_reported", [
        "I may have seemed calm, but I know I was nervous about the result."
    ], QUESTION, ("nervous", 0, 1)

    yield "uncertain_no_committed_state", [
        "I cannot tell whether I was sad or merely tired, and I am still unsure."
    ], QUESTION, None

    yield "retracted_report", [
        "I said I felt angry, but I take that back; I never said how I actually felt."
    ], QUESTION, None

    yield "retracted_then_new_report", [
        "I said I was afraid. That was wrong; I felt excited, not afraid."
    ], QUESTION, ("excited", 0, 1)

    yield "quotation_only", [
        "My sister read the line, ‘I am happy,’ from her notebook. I have not said how I feel today."
    ], QUESTION, None

    yield "reported_other_not_self", [
        "The mechanic told us he was exhausted after the repair. I asked if he wanted tea."
    ], QUESTION, None

    yield "two_turn_other_then_self", [
        "Mina said she was proud of the finished mural.",
        "I felt grateful when she invited me to help paint it."
    ], QUESTION, ("grateful", 0, 2)

    yield "two_turn_self_then_topic_shift", [
        "I was happy to see the garden after the rain.",
        "The neighbors said they were worried about the fence."
    ], QUESTION, ("happy", 0, 1)

    yield "self_report_after_quote", [
        "‘I am furious,’ the customer shouted. I felt grateful and listened to her explanation."
    ], QUESTION, ("grateful", 0, 1)

    yield "self_report_with_uncertain_other", [
        "Maybe Jules was disappointed; I did not ask. I felt relieved when the package arrived."
    ], QUESTION, ("relieved", 0, 1)

    yield "self_report_with_multiple_others", [
        "My parents were anxious, and the children were excited. I felt tired after carrying the boxes."
    ], QUESTION, ("tired", 0, 1)

    yield "two_self_states_later_one", [
        "I was nervous before the announcement, then proud when our group finished the project."
    ], QUESTION, ("proud", 0, 1)

    yield "negated_quote_then_self", [
        "‘I am not worried,’ said Jo. I was worried about the weather, even though the sky looked clear."
    ], QUESTION, ("worried", 0, 1)

    yield "self_report_and_repeated_other", [
        "The guide said she was excited about the route. I felt afraid of the steep bridge, not of the river."
    ], QUESTION, ("afraid", 0, 1)

    yield "direct_report_after_revision", [
        "I was sad about leaving, but I felt excited once we made a plan."
    ], QUESTION, ("excited", 0, 1)

    yield "no_first_person_emotion", [
        "The room was quiet. My coworkers said the news made them feel hopeful."
    ], QUESTION, None


if __name__ == "__main__":
    print(sum(1 for _ in cases()))
