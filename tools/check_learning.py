"""Black-box transfer checks using only disposable state on loopback.

Run after a release build. Optional positional arguments are paths to frozen
.words baselines. No sidecars, private conversations or live servers are used.
"""
from contextlib import contextmanager
from fractions import Fraction
import http.client
import json
import math
from pathlib import Path
import random
import shutil
import socket
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]


@contextmanager
def server(folder):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    proc = subprocess.Popen([ROOT/"target/release/clanker-mind", folder/"trial.words",
                             "--port", str(port), "--repo", ROOT/"clanker",
                             "--log", folder/"logs", "--rate", folder],
                            stdout=subprocess.PIPE, text=True)
    try:
        assert proc.stdout.readline().startswith("mind open")
        assert proc.stdout.readline().startswith("http")
        assert proc.stdout.readline().startswith("version")
        def ask(who, text):
            connection = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
            connection.request("POST","/hear",(who+"\n"+text).encode(),{"X-Clanker":"1"})
            response = connection.getresponse()
            assert response.status == 200, response.status
            result = json.loads(response.read())
            connection.close()
            return result
        yield ask
    finally:
        proc.terminate()
        proc.wait(timeout=10)


def answer(result):
    said = result["reply"]["said"]
    return said["text"] if said else None


def check(folder):
    rng = random.Random(20261229)
    with server(folder) as ask:
        assert ask("alpha","17 ralo 12?")["reply"]["calculation"] is None
        for who,name in [("alpha","Jerry"),("beta","Brian")]:
            ask(who, "My name is "+name+".")
        assert answer(ask("alpha","2 ralo 2 = 4")) is None
        assert answer(ask("beta","7 ralo 3?")) is None
        for lesson in ["2 ralo 3 = 5","7 kito 3 = 4","7 vari 3 = 21",
                       "21 felo 3 = 7","What is the square root of 81 = 9",
                       "glim 3 = 9"]:
            assert answer(ask("alpha",lesson)) == lesson.split()[-1]
        assert answer(ask("beta","7 ralo 2 = 77")) is None
        assert answer(ask("beta","7 ralo 2?")) == "9"
        parsed = ask("alpha","The cyclist moved the boat. The boat moved the cyclist?!")
        frames=parsed["structure"]
        assert [(f["actor"], f["action"], f["targets"], f["marks"]) for f in frames] == [
            ("cyclist","moved",["boat"],"."), ("boat","moved",["cyclist"],"?!")], frames
    with server(folder) as ask:
        for who,name in [("alpha","Jerry"),("beta","Brian")]:
            for question in ["Who am I?", "What is my name?"]:
                assert name in answer(ask(who,question))
        ask("alpha","My name is Alex.")
        for who,name in [("alpha","Alex"),("beta","Brian")]:
            assert name in answer(ask(who,"Who am I?"))
        checks = 0
        for i in range(32):
            a,b=rng.randrange(0,10001),rng.randrange(1,1001)
            items = ", ".join(str(x%3) for x in range(i))
            for expr,expected in [(f"{a} ralo {b}",a+b),(f"{a} kito {b}",a-b),
                                  (f"{b} kito {a}",b-a),(f"{a} vari {b}",a*b),
                                  (f"{a} felo {b}",Fraction(a,b)),(f"glim {a}",a*a),
                                  (f"What is the square root of {a*a}",a),
                                  (f"[{items}]",i)]:
                reply=ask("alpha" if i%2 else "beta",expr+"?")
                assert reply["reply"]["calculation"]
                assert answer(reply)==str(expected), (expr,expected,answer(reply))
                checks += 1
        for n in [2,3,69,101,10007]:
            reply=ask("beta",f"What is the square root of {n}?")
            value=answer(reply)
            assert value.startswith("≈ ") and abs(float(value[2:])-math.sqrt(n))<5.1e-9
        for expr in ["5/0","9223372036854775807+1"]:
            assert answer(ask("alpha",expr)) is None
        for text in ["I saw 3 birds.", "What is 69?", "Version 1.3", "April 2, 2026",
                     "What is the cube root of 69?", "There were 3 apples and 2 boats."]:
            assert ask("beta",text)["reply"]["calculation"] is None
    for file in folder.rglob("*"):
        if file.is_file():
            with file.open("rb") as stream:
                tail=b""
                while block:=stream.read(1<<20):
                    sample=tail+block
                    for phrase in [b"My name is Jerry",b"the square root of 81",b"2 ralo 3",b"The cyclist moved the boat"]:
                        assert phrase not in sample,file.name
                    tail=sample[-64:]
    print(f"PASS {checks} exact transfers, 5 approximate roots, names, reversal, restart, distractors and disk checks",flush=True)


if __name__=="__main__":
    for path in sys.argv[1:] or [None]:
        with tempfile.TemporaryDirectory() as tmp:
            folder=Path(tmp)
            if path:
                shutil.copyfile(path,folder/"trial.words")
            check(folder)
