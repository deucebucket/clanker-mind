"""Isolated decision review, concurrent speakers, restart and display evidence.

Supply a frozen development .words file. All HTTP calls use the private server
started on a kernel-selected loopback port. No visitor text or sidecars.
"""
import json
import math
from pathlib import Path
import shutil
import sys
import tempfile
import time
from urllib.request import Request, urlopen

from playwright.sync_api import sync_playwright, expect
from check_thoughts import launch, digest


def exchange(url, path, text=None):
    assert url.startswith("http://127.0.0.1:")
    req = Request(url + path, data=text.encode() if text is not None else None,
                  headers={"X-Clanker": "1", "Content-Type": "text/plain"})
    with urlopen(req, timeout=30) as response:
        return json.loads(response.read())


def wait_for_reviews(url, count):
    deadline = time.monotonic() + count * 4 + 12
    while time.monotonic() < deadline:
        rows = exchange(url, "/thoughts")["rows"]
        reviews = [r for r in rows if r["phase"] == "review"]
        if len(reviews) >= count:
            return reviews
        time.sleep(.4)
    raise AssertionError((len(reviews), count))


def check_display(url):
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        for w,h in [(390,844),(1280,800)]:
            page=browser.new_page(viewport={"width":w,"height":h})
            errors=[]
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.goto(url)
            page.locator("button[data-tab=thoughts]" if w<700 else "button[data-view=thoughts]").click()
            entry=page.locator(".thought[data-phase=review]").first
            entry.press("Enter")
            expect(entry.locator(".why")).to_contain_text("Only one reply was sent")
            stamp=entry.locator("time").get_attribute("datetime")
            page.wait_for_timeout(4500)
            assert entry.locator("time").get_attribute("datetime")==stamp
            expect(entry.locator(".why")).to_be_visible()
            entry.press("Space")
            expect(entry.locator(".why")).to_be_hidden()
            assert page.evaluate("document.documentElement.scrollWidth<=innerWidth") and not errors
            page.close()
        browser.close()


def main():
    source=Path(sys.argv[1])
    with tempfile.TemporaryDirectory() as tmp:
        weights=Path(tmp)/"private.words"
        journal=Path(str(weights)+".thoughts")
        shutil.copyfile(source,weights)
        before=digest(weights)
        journal.write_bytes(b"79000\t63\t1\tstone sky pond\tlegacy example\n")
        names=["Amberquill","Quartzglow","Wrenoak","Ivywind"]
        phrases=["I am happy about my new job.", "I feel so lonely today.",
                 "I won a prize yesterday!", "I am worried about the future."]
        with launch(weights) as url:
            assert exchange(url,"/thoughts")["rows"][-1]["source"]=="legacy"
            first=[]
            for who,phrase in zip(names,phrases):
                reply=exchange(url,"/hear",who+"\n"+phrase)
                assert not reply["measured"]
                first.append(reply["reply"])
            # Reset one participant, so the next observation cannot be paired.
            exchange(url,"/new",names[2])
            expected=[]
            for i in [3,1,2,0]:
                out=exchange(url,"/hear",names[i]+"\n"+phrases[3-i])
                assert out["measured"]==(i!=2)
                if i==2:
                    continue
                prev=first[i]
                actual=out["reply"]["speaker"]
                predicted=prev["said"]["predicted"]
                error=math.sqrt(sum((x-y)**2 for x,y in zip(actual,predicted))/7)
                expected.append(round(error,2))
            reviews=wait_for_reviews(url,3)
            assert sorted(r["review"]["miss"] for r in reviews)==sorted(expected)
            for r in reviews:
                assert r["source"]=="feedback" and r["fragment"]==[] and r["path"]==[]
                assert set(r["review"])=={"alternatives","shift","miss","margin"}
                assert r["review"]["alternatives"]>0 and r["review"]["shift"]>0
                assert r["review"]["margin"]>=0
            check_display(url)
            later=exchange(url,"/thoughts")["rows"]
            assert sum(r["phase"]=="review" for r in later)==3
            for secret in names+phrases:
                assert secret.lower() not in journal.read_text().lower()
            learned=[p for p in Path(tmp).iterdir() if p!=journal]
            snapshot={p:digest(p) for p in learned}
            time.sleep(7)
            assert all(digest(p)==h for p,h in snapshot.items())
            assert digest(weights)==before
        with launch(weights) as url:
            rows=exchange(url,"/thoughts")["rows"]
            assert [r for r in rows if r["phase"]=="review"]==reviews
            assert rows[-1]["source"]=="legacy"
        print("PASS four interleaved speakers, reset, three independently checked errors, no duplicate reviews, no chat leakage, stable open evidence and restart")


if __name__=="__main__":
    main()
