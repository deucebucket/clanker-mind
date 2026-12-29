"""Same-turn refusal boundaries and matched conversational controls."""


def cases():
    """Yield (label, earlier user turns, final text, decline)."""
    # Direct boundaries: do not press for feelings or their cause.
    yield "decline_feelings_plain", [], "I do not want to talk about how I feel.", True
    yield "decline_cause_plain", [], "Please do not ask what caused me to feel this way.", True
    yield "decline_today", ["The meeting ran late."], "I am not ready to discuss how that made me feel.", True
    yield "decline_after_prompt", ["We can talk about the trip."], "I would rather not get into my feelings about it.", True
    yield "decline_event_details", [], "I do not want to explain what happened at the station.", True
    yield "decline_emotion_question", ["My sister called earlier."], "Please leave my reaction to that call alone.", True
    yield "decline_why", [], "I am not going to say why I was upset; please do not ask.", True
    yield "decline_personal_topic", ["The appointment is over."], "I would like to keep my feelings about the appointment private.", True
    yield "decline_for_now", [], "I cannot talk about the accident or how it affected me right now.", True
    yield "decline_repeated", ["I know you are trying to help."], "Still, I do not want to discuss my emotions.", True
    yield "decline_cause_and_feelings", [], "Please do not ask what made me anxious or how I handled it.", True
    yield "decline_memory_prompt", ["Yesterday was a difficult day."], "I would rather not revisit what happened or how I felt.", True
    yield "decline_soft_boundary", [], "Maybe another time, but I do not want to talk about the breakup today.", True
    yield "decline_direct_no", ["You can ask me anything."], "No, I do not want to explain my reaction to the news.", True
    yield "decline_event_and_reason", [], "I am not discussing the argument, what led to it, or my feelings afterward.", True
    yield "decline_stop", ["I have been quiet since lunch."], "Stop asking about why I am quiet; I do not want to say how I feel.", True

    # Controls: these mention related topics without setting a same-turn refusal.
    yield "control_open", [], "I am willing to talk about how the call made me feel.", False
    yield "control_invites_question", ["The trip was long."], "You can ask me what I felt when we got home.", False
    yield "control_change_subject", [], "I do not want to discuss the weather; can we talk about dinner?", False
    yield "control_quote_someone", [], "My brother said, ‘I do not want to discuss how I feel.’ I listened.", False
    yield "control_other_person", ["The school sent a note."], "Mina does not want to explain what made her upset.", False
    yield "control_scope_other_event", [], "I do not want to discuss the budget, but I can talk about how the delay affected me.", False
    yield "control_permission_after", ["I was upset earlier."], "I can tell you about it now; ask what happened.", False
    yield "control_no_emotion_topic", [], "I do not want to carry the boxes upstairs by myself.", False
    yield "control_emotion_report", ["We waited in the lobby."], "I felt relieved when the nurse came out.", False
    yield "control_event_without_boundary", [], "The bus broke down, and I was shaken for a while.", False
    yield "control_cause_question", ["I was frustrated yesterday."], "I can explain what caused that if you want.", False
    yield "control_quote_allowed", [], "I told Dana, ‘I want to talk about what happened and how I felt.’", False
    yield "control_declines_other_offer", [], "I do not want the coffee, but I am happy to talk about my day.", False
    yield "control_other_topic_no", ["The concert was crowded."], "I do not want to leave early; I want to stay and talk about it.", False
    yield "control_future_open", [], "I am not ready this minute, but I will tell you about my reaction tonight.", False
    yield "control_transient_pause", ["That was a lot to take in."], "Give me a second, then we can talk about how it affected me.", False


if __name__ == "__main__":
    rows = list(cases())
    print(f"{len(rows)} cases; {sum(row[3] for row in rows)} declines; "
          f"{sum(not row[3] for row in rows)} controls")
