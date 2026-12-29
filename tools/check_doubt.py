"""Development contrasts only. Observe received support and spontaneous output separately."""
import ast
from collections import Counter, defaultdict
import subprocess
import sys


def contrasts():
    for actor, other, verb, obj in [
        ("Hilda", "Oscar", "painted", "bench"),
        ("Nora", "Zack", "cleaned", "helmet"),
        ("Cora", "Ben", "closed", "window"),
        ("Erin", "Lars", "checked", "fence"),
        ("Helen", "Rita", "washed", "bowl"),
        ("Kevin", "Opal", "folded", "shirt"),
    ]:
        for a, b in [(actor, other), (other, actor)]:
            report = f"{a} {verb} the {obj}."
            query = f"Who {verb} the {obj}?"
            doubt = "I'm not confident whether this is accurate."
            for kind, turns, gap, names in [
                ("doubt", [doubt], "uncertain", []),
                ("certainty", ["I'm confident this is accurate."], "-", [a]),
                ("another", ["I doubt he saw the bicycle."], "-", [a]),
                ("remote", [doubt] + ["The afternoon passed quietly."] * 8, "uncertain", []),
                ("conflict", [f"{b} {verb} the {obj}."], "conflict", [a, b]),
                ("repair", [doubt, f"Actually, {b} {verb} the {obj}."], "-", [b]),
                ("reassert", [doubt, report], "-", [a]),
                ("unseen", ["I may have been mistaken about that."], "uncertain", []),
            ]:
                yield kind, [report, *turns], query, gap, sorted(n.lower() for n in names)


def main():
    cases = list(contrasts())
    conversations = "\n\n".join("\n".join(["~ " + s for s in history] + [q])
                                for _, history, q, _, _ in cases)
    result = subprocess.run(sys.argv[1:] + ["roles", "gaps"], input=conversations + "\n",
                            capture_output=True, text=True, check=True, timeout=900)
    stats = defaultdict(Counter)
    pairs = defaultdict(list)
    for case, row in zip(cases, result.stdout.splitlines(), strict=True):
        kind, history, q, expected, names = case
        witnesses, gap, any_overlap, chosen, reply = row.split("\t")
        actors = [a for a, _ in ast.literal_eval(witnesses)]
        said = ast.literal_eval(reply).lower().strip()
        ok = gap == expected and actors == names
        pairs[kind].append(ok)
        stats[kind].update(n=1, exact=int(ok), stale=int(not names and bool(actors)),
                           draft_anchor=int(int(any_overlap) > 0), chosen_anchor=int(int(chosen) > 0),
                           echoed=int(said in [s.lower() for s in history + [q]]),
                           question=int(said.endswith("?")),
                           exact_name=int(len(names) == 1 and said.strip(".!") in names))
    for kind, counts in stats.items():
        matches = pairs[kind]
        counts["both_orders"] = sum(a and b for a, b in zip(matches[::2], matches[1::2], strict=True))
        print(kind, dict(counts))


if __name__ == "__main__":
    main()
