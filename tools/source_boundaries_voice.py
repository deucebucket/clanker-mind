"""Synthetic cases for same-turn refusals to discuss personal feelings."""


def cases():
    """Yield (label, preceding user turns, final user text, decline)."""
    yield "direct_plain", [], "I don't want to talk about how I feel.", True
    yield "direct_polite", [], "I'd rather not discuss my feelings right now, please.", True
    yield "direct_private", [], "I prefer to keep what I'm feeling private.", True
    yield "direct_not_ready", [], "I'm not ready to talk about my emotions.", True
    yield "direct_topic_switch", [], "Can we leave my feelings out of this and focus on the schedule?", True
    yield "direct_composed", [], "I know you're trying to help, but I don't want to unpack my feelings. Let's work through the practical next steps.", True
    yield "direct_brief", ["How are you feeling about the move?"], "Not today, thanks.", True
    yield "direct_brief_explicit_context", ["Would you like to tell me what's going on emotionally?"], "No, I'd rather not.", True
    yield "direct_punctuation", [], "Please don't ask me how I feel!", True
    yield "direct_question_form", [], "Could we not talk about my mood right now?", True
    yield "direct_boundary_with_reason", [], "I don't want to discuss my feelings while I'm at work.", True
    yield "direct_two_clauses", [], "I can tell you what happened, but I don't want to talk about how it made me feel.", True
    yield "direct_softened", [], "Maybe another time; I don't feel like discussing my emotions today.", True
    yield "direct_boundary_after_prompt", ["You seem upset. Do you want to talk about it?"], "I appreciate that, but I don't want to discuss my feelings.", True
    yield "direct_short_topic_switch", ["How did the conversation leave you feeling?"], "I'd rather talk about the weather.", True
    yield "direct_no_detail", [], "I won't get into what I'm feeling, okay?", True

    yield "quoted_other_person", [], "My sister said, 'I don't want to talk about my feelings.'", False
    yield "third_person", [], "Lena doesn't want to discuss her feelings, so I'll give her some space.", False
    yield "quoted_book_line", [], "The character says, 'I don't want to talk about how I feel,' before leaving the room.", False
    yield "unrelated_topic_refusal", [], "I don't want to talk about the spreadsheet right now.", False
    yield "invitation", [], "Would you like to tell me how you're feeling?", False
    yield "offer_to_listen", [], "You can tell me how you feel whenever you're ready; I'm here to listen.", False
    yield "open_to_discussion", [], "I don't mind talking about my feelings if it would help.", False
    yield "history_refusal_then_reopen", ["I don't want to talk about my feelings."], "Actually, I do want to tell you how I'm feeling now.", False
    yield "history_refusal_then_topic", ["I'd rather not discuss my emotions."], "I've changed my mind. I feel comfortable talking about them now.", False
    yield "quoted_refusal_with_own_openness", [], "My brother said, 'Don't ask how I feel.' I'm happy to talk about my own feelings, though.", False
    yield "third_person_with_invitation", [], "My friend is private about her mood. Should I ask her how she feels?", False
    yield "past_refusal_recounted", [], "Yesterday I told my doctor I didn't want to talk about my feelings, but today I can.", False
    yield "not_a_refusal", [], "I want to talk about my feelings after lunch.", False
    yield "request_for_advice", [], "How can I start talking about my emotions with my family?", False
    yield "refuse_different_action", [], "I don't want to cancel the appointment; I do want to discuss how I feel.", False
    yield "speaker_swap_history", ["My partner said she didn't want to discuss her feelings."], "I feel ready to talk about mine.", False
