"""Experimental V8 stage for positive reports of the speaker's own state.

A restricted application of the predicate/subject distinction from Lambek
(1958), motivated by Jerry's Lambek-VADUGWI synthesis, sections 2 and 6.
The frozen voice licenses possible predicates. An adjective alone never
decides who experiences it. No changes to the engine's default stages.
"""
from dataclasses import replace

from engine.force_flow import compute_flow_modifiers
from engine.pendulum import Pipeline, compute_coefficients


def scoped_reader(predicates):
    licensed = frozenset(predicates)
    baseline = Pipeline()

    def bind(ctx):
        roles = ctx["roles"]
        flow = ctx["force_flow"]
        if (len(roles) < 2 or flow is None or flow.negated
                or flow.actor_idx != 0 or flow.actor_role != "OTHER_REF"
                or flow.target_idx != -1 or flow.force_idx != len(roles) - 1
                or flow.force_valence <= 0):
            return ctx
        # A closed first-person subject takes one state predicate. Contracted
        # forms supply both the subject and the copula at the same position.
        if roles[0].word == "i'm":
            start = 1
        elif roles[0].word == "i" and roles[1].word in {"am", "feel"}:
            start = 2
        else:
            return ctx
        if (start >= len(roles) or roles[-1].word not in licensed
                or roles[-1].role != "EMOTIONAL"
                or any(r.role != "AMPLIFIER" for r in roles[start:-1])):
            return ctx
        # Preserve ambiguous combinations of structural detectors. The
        # single recognized reversal must refer to this subject and head.
        matches = ctx["structures"]
        if (len(matches) != 1 or matches[0].pattern != "DIRECTED_POSITIVE"
                or matches[0].matched_indices != [0, flow.force_idx]):
            return ctx
        bound = replace(flow, target_idx=flow.actor_idx, target_role=flow.actor_role)
        ctx.update(force_flow=bound, flow_mods=compute_flow_modifiers(bound), structures=[])
        return ctx

    stages = Pipeline.default_stages()
    stages.insert(stages.index(compute_coefficients) + 1, bind)
    trial = Pipeline(stages)

    def read(text, perspective="speaker"):
        # Check the complete turn before V8 splits or normalizes it. Quoted,
        # multi-clause, truncated and interrogative material stays on baseline.
        raw = text.strip().replace("’", "'").lower()
        words = raw.rstrip(".!").split()
        eligible = (perspective == "listener" and raw.endswith((".", "!"))
                    and not raw.endswith("..") and len(words) >= 2
                    and words[0] in {"i", "i'm"} and words[-1] in licensed
                    and all(w.isalpha() for w in words[1:]))
        return (trial if eligible else baseline).run(text, perspective=perspective)
    return read
