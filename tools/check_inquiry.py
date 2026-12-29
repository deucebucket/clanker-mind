"""Exercise clipped inputs, contextual replies and genuine question drafts.

Uses only a loopback service and a disposable development weights copy.
"""
from collections import Counter
from pathlib import Path
import shutil
import sys
import tempfile

from playwright.sync_api import sync_playwright, expect
from check_reviews import exchange
from check_thoughts import launch, digest


def main():
    source = Path(sys.argv[1])
    counts = Counter()
    with tempfile.TemporaryDirectory() as tmp:
        weights = Path(tmp) / "test.words"
        shutil.copyfile(source, weights)
        before = digest(weights)
        with launch(weights) as url:
            for n, topic in enumerate(("garden", "boat", "car", "house", "job", "school",
                                        "friend", "dog", "home", "bike", "trip", "family")):
                first = True
                who = f"isolated{n}"
                for line, gap in [
                    ("It?", "reference"), (f"My {topic} is", "value"),
                    (f"My {topic} is nice.", "closed"),
                    (f"I was looking for the {topic} because", "clause"),
                    (f"The {topic} was near the.", "noun"),
                    (f"The {topic} was close to", "object"),
                    (f"The {topic} was close to town.", "closed"),
                    (f"My {topic} was…", "cut"),
                    (f"I like my {topic}", "open"),
                    ("What is the square root of?", "operand"),
                    (f"What is the square root of {n+1}?", "closed"),
                    ("Yes!", "closed")
                ]:
                    data = exchange(url, "/hear", who+"\n"+line)
                    info = data["input"]
                    assert info["boundary"] == gap and info["prior"] != first, (line, info)
                    assert info["voice_training"] is False
                    first = False
                    drafts = data["reply"]["drafts"]
                    counts["turns"] += 1
                    if gap not in ("closed", "open"):
                        counts["gaps"] += 1
                    else:
                        assert not info["questions"]
                    if info["questions"]:
                        counts["with_questions"] += 1
                    for index in info["questions"]:
                        assert 0 <= index < len(drafts) and drafts[index]["text"].endswith("?")
                        counts["questions"] += 1
                    if drafts:
                        best = max(d["worth"] for d in drafts)
                        assert abs(best-data["reply"]["said"]["worth"]) < .0002
                        counts["winners"] += 1
                exchange(url, "/new", who)
                assert not exchange(url, "/hear", who+"\nIt?")["input"]["prior"]
            print("PASS matched controls", dict(counts), flush=True)
            with sync_playwright() as pw:
                browser = pw.chromium.launch()
                for width, height in [(390,844), (1280,800)]:
                    page = browser.new_page(viewport={"width":width,"height":height})
                    page.goto(url)
                    page.locator("#who").fill("Case")
                    page.locator("#text").fill("What is the square root of?")
                    page.locator("#send").click()
                    trace = page.locator(".inquiry").last
                    expect(trace.locator("summary")).to_contain_text("operand")
                    trace.locator("summary").click()
                    expect(trace).to_contain_text("does not teach sentence order")
                    expect(trace).to_contain_text("Questions in the drafts")
                    assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
                    page.close()
                browser.close()
            assert before == digest(weights)
            print("PASS reset, desktop and mobile inquiry trace, original weights unchanged")


if __name__ == "__main__":
    main()
