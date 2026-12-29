"""Whole-turn diagnostic on an isolated copy. No public requests or real logs."""
import math
from pathlib import Path
import shutil
import sys
import tempfile
from check_reviews import exchange
from check_thoughts import launch, digest


def main():
    contrasts = [
        ("We laughed at a dark joke about death.", "I am grieving the death of my mother."),
        ("We beat that topic to death.", "The death of my mother devastated me."),
        ("I laughed until I cried.", "I cried until I fell asleep."),
        ("I am happy about the news.", "I am sad about the news."),
        ("I love this job.", "I hate this job."),
        ("Great, I won the prize.", "Great, I lost my job."),
        ("I am thrilled to see you.", "I am furious with you."),
        ("I am so glad you came.", "I am so angry you came."),
        ("I thought I lost the dog. We found him!", "I thought we found the dog. We lost him!"),
        ("I am not sad. I am happy.", "I am not happy. I am sad."),
        ("My mother was sick. She recovered.", "My mother was healthy. She died."),
        ("The doctor said my mother is healthy.", "The doctor said my mother is dying."),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp)/"copy.words"
        shutil.copyfile(sys.argv[1], path)
        frozen = digest(path)
        with launch(path) as url:
            histories = {}

            def hear(who, line):
                data = exchange(url, "/hear", who+"\n"+line)
                h = histories.setdefault(who, [])
                r, web = data["reply"], data["web"]
                if web:
                    assert web["prior_turns"] == len(h) and web["recent"] == min(8, len(h))
                    assert web["mean"] == ([round(sum(col)/len(h)) for col in zip(*h)] if h else None)
                    assert 1 <= len(web["views"]) <= 6
                    for view in web["views"]:
                        assert 1 <= len(view["edges"]) <= 22
                        for e in view["edges"]:
                            assert e["shared"] >= 3 and 0 <= e["fit"] <= 1
                            assert all(math.isfinite(e[k]) and e[k] >= 0 for k in ("base", "context", "support"))
                h.append(r["heard"])
                return r, web

            correct = opposed = replies = 0
            death = []
            for i, pair in enumerate(contrasts):
                vals = []
                for side, line in enumerate(pair):
                    r, web = hear(f"Probe{i}Side{side}", line)
                    v = r["heard"][0]
                    vals.append(v)
                    if r["said"]:
                        reply = r["said"]["reading"][0]
                        replies += 1
                        opposed += (v-128)*(reply-128) < 0
                    if "death" in line:
                        edges = next(x["edges"] for x in web["views"] if x["focus"] == "death")
                        death.append(edges)
                        print("death", v, [(e["b"],round(e["context"],5)) for e in edges[:6]])
                print(i, vals)
                correct += vals[0] > vals[1]
            print("first higher", correct, "of", len(contrasts), "opposite sides", opposed, "of", replies)
            assert len(death) == 4
            for edges in death[1:]:
                assert [(e["a"],e["b"],e["shared"],e["base"]) for e in edges] == [
                    (e["a"],e["b"],e["shared"],e["base"]) for e in death[0]]
                assert any(x["context"] != y["context"] for x,y in zip(edges,death[0]))
            for line in ("My name is Jerry.", "My mother's name is Mary.", "My mother was sick.",
                         "My neighbor's name is Mary.", "My neighbor's hobby is fishing."):
                hear("Ledger", line)
            for question, wanted in [("What is my name?", "Jerry"), ("What is my mother's name?", "Mary"),
                                     ("What was my mother?", "sick"), ("What is my neighbor's hobby?", "fishing")]:
                r,_ = hear("Ledger", question)
                print(question, r["filled"], r["said"]["text"])
                assert r["filled"] and wanted in r["said"]["text"]
                assert hear("Outsider", question)[0]["filled"] is None
            for i in range(16):
                assert hear("Ledger", contrasts[i%12][i%2])[1]
            assert exchange(url, "/new", "Ledger")
            histories.pop("Ledger")
            assert hear("Ledger", "My mother was sick.")[1]["prior_turns"] == 0
            assert "Ledger" not in str(exchange(url, "/thoughts"))
        assert digest(path) == frozen
        print("Context and isolation checks passed.")


if __name__ == "__main__":
    main()
