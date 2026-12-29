#!/usr/bin/env python3
"""Measure cross-chat word-web learning in the normal server path.

Run after building clanker-mind, with one frozen development weights file:

    python3 tools/check_presence_baseline.py /path/to/frozen.words

Each arm starts from a private copy of that one file and uses the standard
check_thoughts.launch and check_reviews.exchange loopback helpers. No sidecars
or visitor data are copied. All submitted turns are synthetic and complete.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
import shutil
import sys
import tempfile

from check_reviews import exchange
from check_thoughts import digest, launch


CUE = "zqvornel"
FILLERS = ["zaxquvna", "zaxquvne", "zaxquvni", "zaxquvno", "zaxquvnu",
           "zaxqurva", "zaxqurve", "zaxqurvi", "zaxqurvo", "zaxqurvu",
           "zaxqulna", "zaxqulne"]
INQUIRIES = [
    f"What belongs with {CUE}?",
    f"Which word follows {CUE}?",
    f"Can you explain {CUE}?",
    f"What fits beside {CUE}?",
]


def parts(data: dict) -> dict[str, dict]:
    """Compact the public token trace: word, engine class, count and role evidence."""
    out = {}
    for row in data.get("parts", []):
        if len(row) == 6:
            out[row[0]] = {"class": row[1], "seen": row[2], "phase": row[3],
                           "roles": row[4], "known": row[5]}
    return out


def text_hash(value: str | None) -> str | None:
    if value is None:
        return None
    return hashlib.sha256(value.encode()).hexdigest()[:16]


def selected_trace(reply: dict) -> dict:
    selected = reply.get("said")
    drafts = reply.get("drafts", [])
    top = sorted(drafts, key=lambda d: d.get("worth", float("-inf")), reverse=True)[:4]
    selected_text = selected.get("text") if selected else None
    return {
        "draft_count": len(drafts),
        "selected_hash": text_hash(selected_text),
        "selected_worth": selected.get("worth") if selected else None,
        "selected_contains_anchor": None,
        "top": [{"hash": text_hash(d.get("text")), "worth": d.get("worth")}
                for d in top],
    }


def recall_trace(data: dict, anchor: str) -> dict:
    reply = data["reply"]
    matches = [r for r in reply.get("recalled", []) if r.get("word") == anchor]
    selected = selected_trace(reply)
    if reply.get("said"):
        selected["selected_contains_anchor"] = anchor in reply["said"]["text"].lower().split()
    role_trace = [r for r in data.get("roles", []) if r[0] in {CUE, anchor}]
    part_trace = {w: v for w, v in parts(data).items() if w in {CUE, anchor}}
    state = data.get("state", {})
    view_edges = []
    web = data.get("web")
    if web:
        for view in web.get("views", []):
            for edge in view.get("edges", []):
                if {edge.get("a"), edge.get("b")} == {CUE, anchor}:
                    view_edges.append(edge.get("shared"))
    return {
        "anchor_recalled": bool(matches),
        "recall": [{"via": r.get("via"), "strength": r.get("strength"),
                    "personal": r.get("theirs")} for r in matches],
        "role_trace": role_trace,
        "word_trace": part_trace,
        "talk_ties_added": data.get("ties_added"),
        "global": {k: state.get(k) for k in ("words", "understood", "known", "turns")},
        # This UI projection intentionally exposes settled edges only. Fresh
        # chat links can affect recall before the projection displays them.
        "settled_projection_shared": max(view_edges) if view_edges else None,
        "selected": selected,
    }


def turn(url: str, who: str, sentence: str) -> dict:
    return exchange(url, "/hear", who + "\n" + sentence)


def run_arm(weights: Path, label: str, anchor: str) -> dict:
    with launch(weights) as url:
        initial = exchange(url, "/state")
        anchor_checks = {}
        # These synthetic complete control sentences verify both candidate
        # anchors are understood in this arm before the cue-specific probes.
        for word in ("dog", "cat"):
            check = turn(url, "AnchorCheck", f"I noticed the {word} today.")
            seen = parts(check).get(word, {}).get("seen", 0)
            anchor_checks[word] = seen
            if seen < 9:
                raise AssertionError(f"baseline anchor not understood: {word} has {seen}")

        before = []
        for n, inquiry in enumerate(INQUIRIES):
            data = turn(url, f"BeforeProbe{n}", inquiry)
            before.append(recall_trace(data, anchor))

        training = []
        for n, filler in enumerate(FILLERS):
            sentence = f"The {CUE} marker rested beside {anchor} while {filler} glowed."
            data = turn(url, "SyntheticTeacher", sentence)
            training.append({
                "turn": n + 1,
                "voice_training": data.get("input", {}).get("voice_training"),
                "roles": [r for r in data.get("roles", []) if r[0] in {CUE, anchor}],
                "parts": {w: v for w, v in parts(data).items() if w in {CUE, anchor}},
                "talk_ties_added": data.get("ties_added"),
                "global": {k: data.get("state", {}).get(k)
                           for k in ("words", "understood", "known", "turns")},
                "selected": selected_trace(data["reply"]),
            })

        after = []
        for n, inquiry in enumerate(INQUIRIES):
            data = turn(url, f"AfterProbe{n}", inquiry)
            trace = recall_trace(data, anchor)
            after.append(trace)

        final = exchange(url, "/state")
        return {
            "arm": label,
            "anchor": anchor,
            "initial_global": {k: initial.get(k) for k in ("words", "understood", "known", "turns")},
            "known_anchor_counts_after_control_turn": anchor_checks,
            "pre_evidence": before,
            "conditioning_turns": training,
            "cross_speaker_probes": after,
            "final_global": {k: final.get(k) for k in ("words", "understood", "known", "turns")},
            "global_delta": {
                k: (final.get(k) or 0) - (initial.get(k) or 0)
                for k in ("words", "understood", "known", "turns")
            },
            "cross_speaker_recall_count": sum(r["anchor_recalled"] for r in after),
            "cross_speaker_personal_recall_count": sum(
                any(match["personal"] for match in r["recall"]) for r in after
            ),
            "conditioning_ties_added_total": sum(
                row.get("talk_ties_added", 0) for row in training
            ),
        }


def person_fact_check(weights: Path, name: str) -> dict:
    secret_name = "Quenroft"
    with launch(weights) as url:
        before = turn(url, name, "What is my name?")
        if before["reply"].get("filled") is not None:
            raise AssertionError("fresh synthetic identity already has a filled name fact")
        statement = turn(url, name, f"My name is {secret_name}.")
        owned = turn(url, name, "What is my name?")
        stranger = turn(url, "DifferentSyntheticPerson", "What is my name?")
        if owned["reply"].get("filled") is None or secret_name.lower() not in owned["reply"]["said"]["text"].lower():
            raise AssertionError("new per-person name fact did not answer for its owner")
        if stranger["reply"].get("filled") is not None:
            raise AssertionError("another synthetic identity received the owner's direct fact")

        reset_ok = exchange(url, "/new", name)
        after_reset = turn(url, name, "What is my name?")
        after_reset_stranger = turn(url, "DifferentSyntheticPerson", "What is my name?")
        if not reset_ok or after_reset["reply"].get("filled") is None:
            raise AssertionError("/new reset erased the durable per-person fact")
        if after_reset_stranger["reply"].get("filled") is not None:
            raise AssertionError("/new reset exposed the fact to another identity")

        return {
            "unknown_before_teaching": before["reply"].get("filled") is None,
            "owner_direct_fill": owned["reply"].get("filled"),
            "stranger_direct_fill": stranger["reply"].get("filled"),
            "new_conversation_result": after_reset["reply"].get("filled"),
            "stranger_after_new": after_reset_stranger["reply"].get("filled"),
            "fact_statement_voice_training": statement.get("input", {}).get("voice_training"),
        }


def fact_restart_check(weights: Path, name: str) -> dict:
    with launch(weights) as url:
        owner = turn(url, name, "What is my name?")
        stranger = turn(url, "DifferentSyntheticPerson", "What is my name?")
        if owner["reply"].get("filled") is None or stranger["reply"].get("filled") is not None:
            raise AssertionError("person fact did not persist privately across server restart")
        return {
            "owner_direct_fill": owner["reply"].get("filled"),
            "stranger_direct_fill": stranger["reply"].get("filled"),
            "owner_selected": selected_trace(owner["reply"]),
        }


def main() -> int:
    if len(sys.argv) != 2:
        raise SystemExit("usage: python3 tools/check_presence_baseline.py FROZEN.words")
    source = Path(sys.argv[1]).resolve(strict=True)
    if not source.is_file() or source.suffix != ".words":
        raise SystemExit("source must be one frozen .words file")
    original = digest(source)
    owner = "SyntheticFactOwner"
    with tempfile.TemporaryDirectory(prefix="presence-baseline-") as raw:
        root = Path(raw)
        control_weights = root / "control.words"
        treatment_weights = root / "treatment.words"
        shutil.copyfile(source, control_weights)
        shutil.copyfile(source, treatment_weights)
        if digest(control_weights) != original or digest(treatment_weights) != original:
            raise AssertionError("private copies do not match frozen source")
        if control_weights.samefile(treatment_weights) or control_weights.samefile(source):
            raise AssertionError("baseline arms must have separate private files")
        # Same cue, same number of complete statements, same word count and
        # filler schedule. Only the known anchor differs: cat is the matched
        # alternate for dog. Each server is stopped before the next is opened.
        control = run_arm(control_weights, "control", "cat")
        treatment = run_arm(treatment_weights, "treatment", "dog")
        facts = person_fact_check(treatment_weights, owner)
        restarted = fact_restart_check(treatment_weights, owner)
        if digest(source) != original:
            raise AssertionError("frozen source weights changed")
        report = {
            "result": "completed",
            "source_sha256": original.hex(),
            "source_unchanged": True,
            "copies_are_isolated": True,
            "server_arms_sequential": True,
            "synthetic_complete_turns_per_web_arm": 22,
            "voice_training_disabled_by_server_default": all(
                turn.get("voice_training") is False
                for arm in (control, treatment)
                for turn in arm["conditioning_turns"]
            ),
            "control": control,
            "treatment": treatment,
            "matched_arm_comparison": {
                "control_anchor": control["anchor"],
                "treatment_anchor": treatment["anchor"],
                "control_global_delta": control["global_delta"],
                "treatment_global_delta": treatment["global_delta"],
                "conditioning_ties_added_delta": (
                    treatment["conditioning_ties_added_total"]
                    - control["conditioning_ties_added_total"]
                ),
                "cross_speaker_recall_count_delta": (
                    treatment["cross_speaker_recall_count"]
                    - control["cross_speaker_recall_count"]
                ),
            },
            "person_fact_positive_control": facts,
            "person_fact_after_restart": restarted,
            "interpretation": {
                "preexisting_cross_chat_anchor_evidence": {
                    "control_probe_count": sum(x["anchor_recalled"] for x in control["pre_evidence"]),
                    "treatment_probe_count": sum(x["anchor_recalled"] for x in treatment["pre_evidence"]),
                },
                "conditioning": "12 unique, equally long synthetic statements from one speaker",
                "cross_chat": "different speakers were probed after conditioning; recall and state deltas are reported as observed",
                "anchor_specificity": "control tied the same cue to cat; treatment tied it to dog",
                "settled_projection": "web.views reports settled links; fresh chat links may be absent there while recall uses all weights",
                "selected_drafts": "traced by hash, score and anchor-presence flag; text is not copied to the report",
                "limits": "synthetic observations establish a code-path effect for this frozen baseline, not semantic quality or every possible source weight",
            },
        }
    print(json.dumps(report, sort_keys=True, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
