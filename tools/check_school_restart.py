"""Process-boundary review, retraction, recovery and fresh visitor recall."""
import ast
from pathlib import Path
import os
import subprocess
import sys
import tempfile

from check_attribute_transfer import cases
from check_dialogue_search import read, run, tokens


def reviews(teacher, file, batch, accepted=True):
    result = subprocess.run([teacher, file], input="\n".join(batch) + "\n",
                            text=True, capture_output=True)
    if accepted:
        assert result.returncode == 0, result.stderr
    else:
        assert result.returncode != 0
    return result.stdout.strip()


def main(teacher, binary, bank, engine, prefix):
    assert "CLANKER_ATTRIBUTE_LESSONS" not in os.environ
    raw = Path(__file__).with_name("attribute_aliases.tsv").read_text().splitlines()
    ids = [701, 902, 1104, 1306]
    lessons = [f"{i}\t1\t{line}" for i, line in zip(ids, raw, strict=True)]
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp) / "reviewed"
        os.environ["CLANKER_ATTRIBUTE_SCHOOL"] = str(path)
        os.environ["CLANKER_SEARCH_STAGES"] = "1"
        def teach(*batch):
            return reviews(teacher, path, batch)
        def probe(stage):
            before = path.read_bytes()
            capture = prefix + stage
            run(binary, bank, engine, "0", capture, "--visitor-subject", scenarios=cases)
            assert before == path.read_bytes()
            outcomes = {}
            raws = iter(Path(capture + ".out").read_text().splitlines())
            histories = list(cases())
            for i, _, (mode, expected), end, _, said, _ in read(capture, 0, cases):
                filled = ast.literal_eval(next(raws).split("\t")[0])
                if end:
                    target = histories[i][2][0]
                    outcomes[i] = (mode, expected, filled, tokens(said) == [target], bool(said))
            assert len(outcomes) == len(histories) == 72
            print(stage, "resolved", sum(v[2] for v in outcomes.values()),
                  "correct", sum(v[1] and v[3] for v in outcomes.values()),
                  "unsupported", sum(not v[1] and v[4] for v in outcomes.values()), flush=True)
            return outcomes

        assert "changed=4" in teach(*lessons)
        original = path.read_bytes()
        assert all(s.encode() not in original for s in raw)
        for s in raw:
            assert s.split(".")[0].split()[-1].lower().encode() not in original.lower()
        other = path.with_suffix(".permuted")
        reviews(teacher, other, reversed(lessons))
        assert original == other.read_bytes()
        reviews(teacher, path, ["701\t2\twithdraw", "902\t2\tbroken"], False)
        assert original == path.read_bytes()
        base = probe("base")
        assert all((filled and exact) if expected else not spoken
                   for _, expected, filled, exact, spoken in base.values())
        assert "changed=1" in teach("1104\t2\twithdraw")
        retired = path.read_bytes()
        assert "changed=0" in teach(*reversed(lessons))
        assert retired == path.read_bytes()
        reviews(teacher, path, [f"1104\t2\t{raw[2]}"], False)
        assert retired == path.read_bytes()
        lost = probe("retired")
        for i, result in lost.items():
            if result[0] == "alias":
                assert not result[2] and not result[4]
            else:
                assert result == base[i]
        assert "changed=1" in teach(f"1104\t3\t{raw[2]}")
        assert probe("restored") == base
        assert Path(prefix + "base.out").read_bytes() == Path(prefix + "restored.out").read_bytes()
        print("PASS restored every draft, score, winner and lookup flag")


if __name__ == "__main__":
    main(*sys.argv[1:])
