"""Fresh, paired conversations. Test material only. No reply templates."""
import ast
import hashlib
import pathlib
import re
import subprocess
import sys
from collections import Counter


def trials():
    # Same final question, different histories. Flip who did what too.
    for slot, a, b in [
        ("dog", "River", "Poppy"), ("cat", "Clover", "Cedar"),
        ("name", "Pearl", "Rosa"), ("horse", "Willow", "Storm"),
        ("city", "London", "Paris"), ("job", "nurse", "painter"),
    ]:
        for x,y in [(a,b),(b,a)]:
            for gap in [[], ["The garage needs a new roof.", "My bike is red.", "The sky looks dark."]]:
                yield "slot",x,y,[f"My {slot} is {x}.",*gap,f"What is my {slot}?"]
            yield "correction",y,x,[f"My {slot} is {x}.",f"My {slot} is {y}.",f"What is my {slot}?"]
    for actor,other,verb,obj in [
        ("Asha","Ben","painted","boat"), ("Lucy","Max","fixed","radio"),
        ("Ravi","Iris","opened","gate"), ("Ari","Rose","baked","cake"),
        ("Nora","Kai","found","key"), ("Jade","Tom","washed","truck"),
        ("Vin","Sazed","carried","letter"), ("Shyri","Boyd","lost","map"),
    ]:
        for x,y in [(actor,other),(other,actor)]:
            yield "roles",x,y,[f"{x} {verb} the {obj}.", f"{y} watched the game.",f"Who {verb} the {obj}?"]
            yield "swapped",x,y,[f"{y} {verb} the door.",f"{x} {verb} the {obj}.",f"Who {verb} the {obj}?"]
    for prompt in [
        "I finally got my motorcycle running! What color should I paint the tank?",
        "My sister died yesterday. I miss her.",
        "I nearly died laughing at the joke about my bike. Do you enjoy comedy?",
        "I just went out to the car, and it won't start. What would you check?",
        "The repair worked and the car starts now. What should we try next?",
        "I am reading a novel about a wolf. What do you like to read?",
        "Do you prefer the beach or the mountains?",
        "What do you know about Vin?",
        "What happened when Kelsier landed on the boat?",
        "What can you tell me about the boy from Mexico?",
        "Why is there snow on the ground?",
        "Have you ever felt scared and angry at the same time?",
    ]:
        yield "open","","",[prompt]


def tokens(s):
    return tuple(re.findall(r"\w+", s.casefold()))


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def main(directory, sources, program, engine, *flags):
    groups=list(trials())
    prompts="\n\n".join("\n".join(g[-1]) for g in groups)+"\n"
    source=[tokens(p) for file in pathlib.Path(sources).glob("*.passages")
            for p in file.read_text().split("\n\n")]
    assert len(source)==37
    grams={w[i:i+5] for w in source for i in range(len(w)-4)}
    answers={}
    for arm in ("base","mixed","prose"):
        path=pathlib.Path(directory)
        before={f:digest(f) for f in path.glob(arm+".*") if f.suffix!=".log"}
        run=subprocess.run([program,path/(arm+".words"),engine,*flags],input=prompts,
                           capture_output=True,text=True,check=True,timeout=1200)
        assert before=={f:digest(f) for f in path.glob(arm+".*") if f.suffix!=".log"}
        print(arm,run.stderr.strip(),flush=True)
        rows=iter(run.stdout.splitlines())
        score=Counter()
        answers[arm]=[]
        for kind,x,y,group in groups:
            for _ in group:
                line=next(rows)
                said,drafts,filled=line.split("\t")
                said,drafts=ast.literal_eval(said),ast.literal_eval(drafts)
                words=tokens(said)
                answers[arm].append(said)
                score["turns"]+=1
                score["spoken"]+=bool(words)
                score["overlap5"]+=any(words[i:i+5] in grams for i in range(len(words)-4))
                score["terminal"]+=said.endswith((".","?","!"))
            if kind=="open":
                print(kind,said)
                continue
            def correct(s):
                return x.lower() in tokens(s) and y.lower() not in tokens(s)
            score[kind]+=1
            score[kind+"_fixed"]+=int(filled)
            score[kind+"_win"]+=correct(said)
            score[kind+"_draft"]+=any(map(correct,drafts))
        assert next(rows,None) is None
        print(dict(score),flush=True)
    print("changed",sum(a!=b for a,b in zip(answers["base"],answers["mixed"],strict=True)))


if __name__=="__main__":
    main(*sys.argv[1:])
