"""Check paired comparisons on generated output-only journal records."""
from idle_windows import compare


def row(t, path, missing, origin="thread", extra=0):
    fields = [str(t), "1", "1", f"a b {path}", "d e f" + " g"*extra, origin]
    return "\t".join(fields + ["0"]*7 + [str(int(not missing)) + " 2"*extra])


def check():
    for n in (1, 2, 3, 7, 31, 500):
        rows = []
        for i in range(n):
            rows += [row(i, i, i % 2), row(i+n, i, not i % 2, extra=i % 3)]
        rows += [row(0, 0, True, "review"), row(2*n, 0, True), "bad", row(1, 0, False)[:-1]]
        result = compare(reversed(rows), 2*n-1, n)
        assert result["all"]["rows"] == n*2
        assert result["changes"] == dict(routes=n, gained_gap=(n+1)//2, lost_gap=n//2, both_gap=0)
        assert result["same_length_origin"]["routes"] == (n+2)//3
    # A repeated route counts once, using its earliest output in each window.
    result = compare([row(0, 1, True), row(1, 1, False), row(2, 1, True, "recent"),
                      row(3, 1, False)], 3, 2)
    assert result["changes"] == dict(routes=1, gained_gap=0, lost_gap=0, both_gap=1)
    assert result["same_length_origin"]["routes"] == 0
    for size in (0, 1, 2):
        try:
            compare([row(0, 1, True)], 0, size)
        except ValueError:
            continue
        raise AssertionError("invalid window")


if __name__ == "__main__":
    check()
