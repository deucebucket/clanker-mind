"""Exercise the embedded UI in Chromium against a disposable loopback server.

Run after cargo build --release --bin clanker-mind. Requires Python Playwright
and its Chromium browser on the test host only. Uses no live visitor data.
"""
import json
import socket
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright, expect

ROOT = Path(__file__).resolve().parents[1]
SIZES = [(320, 568), (390, 844), (430, 932), (699, 780), (700, 750),
         (768, 1024), (844, 390), (1024, 768), (1280, 720), (1440, 900)]


def verify(page, url, folder):
    errors = []
    real_replies = []
    events = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    def inspect_real_reply(response):
        if response.ok and response.url.endswith("/hear") and response.request.method == "POST":
            payload = response.json()
            if "reply" in payload:
                real_replies.append(payload["reply"])
    page.on("response", inspect_real_reply)
    page.set_default_timeout(8000)
    brain_keys = ("hear", "you", "feel", "web", "memory", "aim", "judge", "voice", "learn")
    brain_snapshots = []

    def level(key):
        value = page.locator(f'#sites .site[data-key="{key}"]').get_attribute("data-level")
        assert value is not None, f"missing data-level for {key}"
        value = float(value)
        assert 0 <= value <= 1, (key, value)
        return value

    def check_brain_idle():
        assert page.locator("#brain image").get_attribute("href") == "/mechanism-v1.webp"
        assert page.locator("#brain image").evaluate("""async el => {
          const image = new Image(); image.src = el.href.baseVal;
          await image.decode(); return image.naturalWidth > 0;
        }""")
        assert page.locator("#sites .site").count() == len(brain_keys)
        assert {page.locator("#sites .site").nth(i).get_attribute("data-key")
                for i in range(len(brain_keys))} == set(brain_keys)
        assert all(level(key) == 0 for key in brain_keys)

    def check_brain_reply(heard, recalled, draft_count, chosen):
        levels = {key: level(key) for key in brain_keys}
        measured, ties_added = events[-1]
        assert type(measured) is bool
        assert type(ties_added) is int and ties_added >= 0
        assert (levels["hear"] > 0) == heard
        assert (levels["web"] > 0) == bool(recalled)
        assert (levels["voice"] > 0) == bool(draft_count)
        assert (levels["judge"] > 0) == bool(chosen and draft_count > 1)
        assert (levels["learn"] > 0) == bool(measured or ties_added > 0)
        brain_snapshots.append(levels)

    page.goto(url + "/#owner=" + (folder / "owner.key").read_text())
    page.wait_for_selector("#stats b",state="attached")
    state = page.request.get(url+'/state').json()
    for n in [0,1,2,46,1000000]:
        label = page.evaluate("""s=>{showState(s);return document.querySelector('[data-of="chat profiles"]').parentElement.textContent}""",dict(state,known=n))
        assert label.endswith(' chat profile' if n==1 else ' chat profiles')
    page.evaluate("s=>showState(s)",state)

    original=page.locator("#mind-version").get_attribute("data-loaded")
    assert original==page.request.get(url+"/state").json()["version"]
    expect(page.locator("#mind-version")).to_have_text(original)
    expect(page.locator("#updated")).to_be_hidden()
    expect(page.locator("#owner-review")).to_be_visible()
    check_brain_idle()
    page.locator("#who").fill("Example")
    page.locator("#text").fill("My name is Orion.")
    page.locator("#send").click()
    page.wait_for_selector("#send:enabled")
    page.locator("#text").fill("What is my name?")
    page.locator("#text").press("Enter")
    page.wait_for_selector(".own .rate")
    assert "Orion" in page.locator(".own .words").last.inner_text()
    assert real_replies, "real /hear response was not observed"
    roles = page.locator(".categories").last
    roles.locator("summary").click()
    assert "what · asker" in roles.inner_text().lower()
    assert "my · speaker" in roles.inner_text().lower()
    assert "null" not in roles.inner_text().lower()
    roles.locator("summary").click()
    for draft in real_replies[-1]["drafts"]:
        parts = draft.get("contributions")
        assert isinstance(parts, dict) and parts, draft
        assert abs(sum(parts.values()) - draft["worth"]) < .001, (parts, draft["worth"])
    page.locator(".rate .no").last.click()
    page.get_by_text("Saved", exact=True).last.wait_for()
    assert not page.evaluate("localStorage.getItem('clanker-chat')")
    page.locator("#clear").click()
    page.wait_for_selector(".hello")
    records = [json.loads(line) for f in folder.rglob("*.jsonl")
               for line in f.read_text().splitlines()]
    assert len(records) == 4, len(records)
    turns = [r for r in records if "heard" in r]
    assert len(turns) == 2 and turns[0]["heard"] == "My name is Orion."
    assert turns[1]["said"]["text"] == real_replies[-1]["said"]["text"]
    assert turns[1]["drafts"] == real_replies[-1]["drafts"]
    rating = next(r for r in records if r.get("good") is False)
    assert "Orion" not in json.dumps(rating) and rating["id"] == turns[1]["id"]
    assert (folder / "owner.key").read_text() not in json.dumps(records)
    assert not page.locator(".draft").count()
    page.locator("#shelfbtn").click()
    page.locator("#book").fill("A river runs through the forest.")
    assert page.request.post(url+"/read", data="A full sentence.", headers={"X-Clanker":"1"}).status==400
    page.locator("#reviewed").check()
    page.locator("#book").fill("A river runs through the forest again.")
    assert not page.locator("#reviewed").is_checked()
    page.locator("#reviewed").check()
    page.locator("#readit").click()
    expect(page.locator("#readnote")).to_contain_text("sentences")
    page.locator("#shelfbtn").click()
    page.locator("a[href='/about']").first.click()
    page.wait_for_selector("#sizes tr")
    assert page.locator("#logging").is_visible()
    assert not page.locator("#tests").count()
    page.locator("a[href='/tests']").click()
    page.wait_for_selector("#comparison strong")
    expect(page.locator("#training + .checks")).to_contain_text("621,108")
    expect(page.locator("#inquiry + .checks")).to_contain_text("24 / 84")
    expect(page.locator("#ranking")).to_contain_text("rejected change")
    expect(page.locator("#lanes + .checks")).to_contain_text("21.60 s")
    data=json.loads((ROOT/"crates/mind/ui/web.json").read_text())
    n=0
    for size in ["full", "small"]:
        page.select_option("#scale-choice",size)
        for group,metrics in data[size].items():
            page.select_option("#subset",group)
            for rank in ["hit","top"]:
                page.select_option("#rank",rank)
                m=metrics[rank]
                captions=page.locator("#comparison strong").all_inner_texts()
                assert len(captions)==2
                for key,label in zip(["before","after"],captions):
                    assert label.startswith(f"{m[key]:,} / {metrics['cases']:,} "), label
                assert m["after"]-m["before"]==m["gains"]-m["losses"]
                n+=1
    for width,height in SIZES:
        page.set_viewport_size(dict(width=width,height=height))
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"),width
    page.locator('a[href="/changes"]').first.click()
    expect(page.locator("body")).to_contain_text(original)
    expect(page.locator("body")).not_to_contain_text("__MIND_BUILD__")
    assert page.locator("#lab").count() == 1
    for width,height in SIZES:
        page.set_viewport_size(dict(width=width,height=height))
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"),width
    page.locator('a[href="/"]').first.click()
    expect(page.locator("#mind-version")).to_have_text(original)
    page.locator(".changelog").press("Enter")
    expect(page).to_have_url(url + "/changes")
    page.locator('a[href="/tests"]').first.click()
    page.wait_for_selector("#comparison strong")
    page.route("**/test-results.json",lambda r:r.fulfill(status=503))
    page.reload()
    expect(page.locator("#comparison")).to_contain_text("could not be loaded")
    assert page.locator("#rank").is_disabled()
    page.unroute("**/test-results.json")
    print(f"PASS {n} dashboard comparisons, widths and missing data")
    print("PASS loopback chat, ratings, metadata, reset, book, about")
    state = dict(own=[140]*7, version="test", outlook=.5, words=80000,
                 known=100, turns=20, understood=3000, public=True)
    page.route("**/state", lambda r: r.fulfill(json=state))
    used = dict(processor=.13, cores=8, took=.18, memory=500000000,
                all_memory=8000000000, graphics=False)
    calls = []

    def answer(route):
        calls.append(route.request.post_data)
        if "fail-request" in calls[-1]:
            route.fulfill(status=429, body="try later")
            return
        drafts = [dict(text=f"Sample {i} " + "detail " * 32, worth=i/10,
                       answers=.2, steers=.1, predicted=[125]*7, reading=[110]*7,
                       contributions={"answers": i/10, "holds": (23-i)/100,
                                      "steers": -.02 if i % 2 else 0,
                                      "fit": .01 if i % 2 else 0, "taught": 0,
                                      "called": 0, "worn": 0, "recites": 0,
                                      "attuned": 0, "keeps": 0, "agrees": 0,
                                      "repeats": 0, "length": 0,
                                      "more": -(23-i)/100 + (.01 if i % 2 else 0)})
                  for i in range(24)]
        if "single" in calls[-1]:
            drafts = [dict(text="One draft only", worth=.25, contributions=None,
                           answers=.2, steers=.1, predicted=[125]*7, reading=[110]*7)]
        elif "partial" in calls[-1]:
            drafts[0]["contributions"] = {"answers": .0}
        links = [dict(word=f"branch{i}", via=f"origin{i%3}", strength=.35/(i+1))
                 for i in range(12)]
        reply = dict(said=drafts[-1], drafts=drafts, recalled=links, minded=[],
                     heard=[126]*7, own=[130]*7, wanted=[166]*7, speaker=[144]*7)
        measured = "unmeasured" not in calls[-1]
        ties_added = 0 if "no-ties-added" in calls[-1] else (7 if "many-ties" in calls[-1] else 2)
        # Use distinct signals per fixture; the visualization must reflect the
        # returned event magnitudes instead of painting every site identically.
        shift = (sum(calls[-1].encode("utf-8")) % 25) - 12
        reply.update(heard=[126 + shift, 110, 90, 125, 135, 145, 155],
                     own=[130 - shift, 115, 95, 130, 140, 150, 160],
                     wanted=[166 + shift, 120, 100, 135, 145, 155, 165],
                     speaker=[144 - shift, 130, 110, 145, 155, 165, 175])
        if "unicode" in calls[-1]:
            drafts[-1]["text"] = "É漢字🧠" * 128
        if "silence" in calls[-1]:
            reply.update(said=None, drafts=[], recalled=[], wanted=None)
            measured, ties_added = False, 0
        if "no-recall" in calls[-1]:
            reply["recalled"] = []
        route.fulfill(json=dict(reply=reply, used=used, state=state, parts=[], id=None,
                                measured=measured, ties_added=ties_added))
        events.append((measured, ties_added))

    page.route("**/hear", answer)
    for reduced in [False, True]:
        page.emulate_media(reduced_motion="reduce" if reduced else "no-preference")
        page.goto(url)
        page.wait_for_selector("#stats b",state="attached")
        mechanism = page.request.get(url + "/mechanism-v1.webp")
        assert mechanism.ok and "image/webp" in mechanism.headers.get("content-type", "")
        expect(page.locator("#mind-version")).to_have_text("test")
        expect(page.locator("#updated")).to_be_visible()
        state["version"]=original
        page.evaluate("refresh()")
        expect(page.locator("#updated")).to_be_hidden()
        page.reload()
        expect(page.locator("#updated")).to_be_hidden()
        expect(page.locator("#mind-version")).to_have_text(original)
        state["version"]="test"
        page.evaluate("refresh()")
        expect(page.locator("#updated")).to_be_visible()
        check_brain_idle()
        assert not page.locator("#shelfbtn").is_visible()
        for width,height in SIZES:
            page.set_viewport_size(dict(width=width, height=height))
            assert page.evaluate("""() => document.documentElement.scrollWidth <= innerWidth
              && document.querySelector('#send').getBoundingClientRect().bottom <= innerHeight + 1"""), (width,height)
            assert page.locator("#text").bounding_box()["width"] >= 90, width
            assert page.locator("#mind-version").is_visible()
            assert page.locator("#log").bounding_box()["height"] > 40, (width,height)
        page.set_viewport_size(dict(width=1280, height=800))
        for width, height in SIZES:
            page.set_viewport_size(dict(width=width, height=height))
            attr = "data-tab" if width < 700 else "data-view"
            page.locator(f"button[{attr}=thoughts]").click()
            expect(page.locator("#journalstatus")).to_have_text("No idle thoughts recorded yet.")
            assert not page.locator("#say").is_visible()
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
            page.locator(f"button[{attr}=chat]").click()
            assert page.locator("#say").is_visible()
        page.set_viewport_size(dict(width=1280, height=800))
        # Freeze the illustration timers. A complete reply must be available
        # even if the first animation never finishes.
        page.evaluate("""() => { window.setTimeout = () => 1; }""")
        for i in range(2):
            page.locator("#text").fill(f"turn {i}")
            page.locator("#text").press("Enter")
            page.wait_for_selector("#send:enabled")
            check_brain_reply(True, True, 24, True)
            assert page.locator(".own").count() == i+1
            assert page.locator(".own .words").last.text_content() == "Sample 23 " + "detail "*32
            assert page.locator(".draft").count() == 24
            assert page.locator(".draft.win").count() == 1
            assert page.locator("#score-compare").is_visible()
            assert "runner-up" in page.locator("#score-compare").inner_text()
            page.locator(".draft").nth(22).focus()
            page.locator(".draft").nth(22).press("Enter")
            assert "Answer fit -2.200" in page.locator("#score-compare").inner_text()
            assert page.locator("#score-compare li").count() == 3
            assert page.locator(".draft").nth(22).get_attribute("aria-pressed") == "true"
            page.locator(".draft").first.focus()
            page.locator(".draft").first.press("Enter")
            assert page.locator("#score-compare details").is_visible()
            page.locator("#score-compare summary").click()
            assert page.locator("#score-compare tbody tr").count() == 14
            assert page.locator("#score-compare tbody tr").first.locator("td").all_inner_texts() == ["+2.300", "+2.200", "+0.100"]
            page.locator("#score-compare summary").click()
        page.locator("#sites .site").nth(3).press("Enter")
        assert "12 words" in page.locator("#now").inner_text()
        page.locator("#links").click()
        assert page.locator("#network path").count() == 12
        assert page.locator("#network .origin").count() == 3
        page.set_viewport_size(dict(width=390,height=844))
        for tab in ["signals","drafts","chat"]:
            page.locator(f"button[data-tab={tab}]").click()
            assert page.locator({"signals":"#signals","drafts":"#draftsblock","chat":"#say"}[tab]).is_visible()
            if tab == "drafts":
                assert page.locator("#score-compare").is_visible()
        page.locator("#anatomy").click()
        page.locator("#text").fill("fail-request")
        page.locator("#send").click()
        page.wait_for_selector("#send:enabled")
        assert page.locator("#text").input_value() == "fail-request"
        assert "try later" in page.locator("#oops").inner_text()
        page.locator("#text").fill("silence")
        page.locator("#send").click()
        page.wait_for_selector(".quiet")
        check_brain_reply(True, False, 0, False)
        page.set_viewport_size(dict(width=1280, height=800))
        assert not page.locator("#network path").count()
        assert not page.locator(".draft").count()
        assert not page.locator("#score-compare").is_visible()
        page.locator("#text").fill("single")
        page.locator("#send").click()
        page.wait_for_selector(".draft")
        check_brain_reply(True, True, 1, True)
        assert "One draft" in page.locator("#score-compare").inner_text()
        assert "no other draft" in page.locator("#score-compare").inner_text()
        page.locator("#text").fill("partial")
        page.locator("#send").click()
        page.wait_for_selector("#send:enabled")
        page.locator(".draft").last.press("Enter")
        assert "Some score terms were missing" in page.locator("#score-compare").inner_text()
        page.locator("#text").fill("unmeasured")
        page.locator("#text").press("Enter")
        page.wait_for_selector("#send:enabled")
        check_brain_reply(True, True, 24, True)
        assert brain_snapshots[0]["voice"] != brain_snapshots[3]["voice"], brain_snapshots
        assert any(brain_snapshots[0][key] != brain_snapshots[1][key]
                   for key in ("you", "feel", "aim")), brain_snapshots
        print("PASS 10 sizes, stalled timers, rapid turns, score, links, tabs, error, silence", reduced)
        # A fresh document restores real timers. A later response and reset
        # must survive callbacks left over from the first long reply.
        page.goto(url)
        page.wait_for_selector("#stats b",state="attached")
        for turn in ("first", "unicode"):
            page.locator("#text").fill(turn)
            page.locator("#text").press("Enter")
            page.wait_for_selector("#send:enabled")
        page.wait_for_timeout(1500)
        assert page.locator(".own .words").last.text_content() == "É漢字🧠" * 128
        assert page.locator(".draft.win em").inner_text() == "2.30"
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.locator("#text").fill("interrupt")
        page.locator("#text").press("Enter")
        page.wait_for_selector("#send:enabled")
        page.locator("#clear").click()
        page.wait_for_selector(".hello")
        page.wait_for_timeout(1500)
        assert not page.locator(".draft, .site.on, .site.was, #network path, .own").count()
        assert all(level(key) == 0 for key in brain_keys)
        assert page.locator("#clock").inner_text() == "At rest"
        print("PASS active timers, Unicode, winner score and interrupted reset", reduced)
    # A missing illustration must leave the chat path fully usable.
    page.route("**/mechanism-v1.webp", lambda r: r.fulfill(status=503, body="missing"))
    page.goto(url)
    page.wait_for_selector("#stats b",state="attached")
    page.locator("#text").fill("asset-failed")
    page.locator("#text").press("Enter")
    page.wait_for_selector(".own .words")
    assert "Sample 23" in page.locator(".own .words").last.inner_text()
    page.unroute("**/mechanism-v1.webp")
    assert len(calls)==21
    assert not errors, errors


def main():
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        folder = Path(tmp)
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            port = sock.getsockname()[1]
        proc = subprocess.Popen([ROOT/"target/release/clanker-mind", folder/"test.words",
                                 "--port", str(port), "--repo", ROOT/"clanker",
                                 "--rate", folder, "--log", folder/"log"],
                                stdout=subprocess.PIPE, text=True)
        try:
            browser = pw.chromium.launch()
            assert proc.stdout.readline().startswith("mind open")
            verify(browser.new_page(), f"http://127.0.0.1:{port}", folder)
            browser.close()
        finally:
            proc.terminate()
            proc.wait(timeout=10)


if __name__ == "__main__":
    main()
