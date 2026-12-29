"""Inspect the release About page and simulate updates without contacting visitors."""
import os
from pathlib import Path
import tempfile

from playwright.sync_api import sync_playwright, expect
from check_thoughts import launch


def fits(page):
    bad = page.evaluate("""() => Array.from(document.querySelectorAll(
        'html,main,.hero,.bulletin,section,table,td,th,.bar,p,h1,h2,li,dd,dt'
    )).filter(n=>n.scrollWidth > n.clientWidth+1).map(n=>n.outerHTML.slice(0,80))""")
    assert not bad, bad
    assert not page.evaluate("""() => /NaN|Infinity|undefined|__MIND_BUILD__/.test(document.body.innerText)""")


def check(url):
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        for width in (320, 360, 390, 580, 768, 1024, 1280, 1920):
            page = browser.new_page(viewport={"width": width, "height": 940})
            errors = []
            page.on("pageerror", lambda exc: errors.append(str(exc)))
            page.goto(url + "/about")
            page.locator("#sizes tr").first.wait_for()
            page.locator("#live h2:not(:has-text('Shipped changes'))").wait_for()
            facts = page.request.get(url + "/facts").json()
            assert page.inner_text("#version") == facts["version"]
            assert not page.is_visible("#new-page")
            assert page.inner_text("#training") == facts["taught"]
            assert page.is_visible("#logging") == bool(facts["logged"])
            assert page.locator(".hero img").evaluate("e=>e.naturalWidth>0")
            assert page.locator("a[href='/tests']").count() == 1
            assert "90 days" in page.inner_text(".privacy")
            assert page.locator("#live h2").inner_text() != page.locator("#lab h2").inner_text()
            assert page.evaluate("""async () => {
                const doc = new DOMParser().parseFromString(await (await fetch('/changes')).text(), 'text/html');
                return [['#live','.timeline'],['#lab','#lab']].every(([id,group]) =>
                  ['h2','p'].every(tag=>document.querySelector(id+' '+tag).textContent===
                  doc.querySelector(group+' .entry '+(tag==='h2'?'h3':tag)).textContent.trim()));
            }""")
            fits(page)
            if width in (390, 1280) and os.environ.get("CAPTURE"):
                page.screenshot(path=f"about{width}.png")
            assert "0 occurrences" in page.inner_text("#long-link")
            assert page.inner_text("#chosen") == "for"
            words = ["rustling", "in", "the", "abandoned", "for", "years"]
            assert page.locator("#tokens button").all_text_contents() == words
            assert not page.locator("#tokens #ending").count()
            for i, word in enumerate(words):
                page.locator("#tokens button").nth(i).click()
                assert page.inner_text("#chosen") == word
                assert page.locator("#tokens button[aria-pressed=true]").count() == 1
                fits(page)
            page.locator("#ending").focus()
            page.keyboard.press("Enter")
            assert page.locator("#ending").get_attribute("aria-pressed") == "true"
            assert page.locator("#tokens .context").all_text_contents() == ["for", "years"]
            assert page.locator("#tokens button[aria-pressed=true]").count() == 0
            fits(page)
            assert "364" in page.inner_text("#long-link")
            assert "ends with “years”" in page.inner_text("#trace-note")
            assert page.inner_text("#trace-step") == "Final pair"
            assert page.inner_text("#role") == "Decision"
            assert page.locator("#tokens button").all_text_contents() == words
            assert page.is_disabled("#next")
            page.locator("#prev").click()
            page.locator("#next").click()
            assert page.inner_text("#chosen") == "End of thought"
            example = dict(at=1700000000000, path=["a","b","c"],
                           fragment=["c","d","x"*96], version="fixture",
                           evidence=dict(links=[2,4],orders=[11,98],triples=[4],endings=9))
            page.route("**/thoughts", lambda route: route.fulfill(json={"rows":[
                {"review": True}, {"fragment":["bad"]}, example]}))
            page.locator("#recent").click()
            expect(page.locator("#chosen")).to_have_text("x"*96)
            assert page.locator("#tokens button").all_text_contents() == example["fragment"]
            assert page.locator("#ending").get_attribute("aria-pressed") == "false"
            assert "4 occurrences" in page.inner_text("#long-link")
            fits(page)
            page.unroute("**/thoughts")
            # The literal word "stop" may be part of the generated output.
            # It must stay selectable independently of the boundary control.
            example["fragment"][-1] = "stop"
            example["evidence"]["endings"] = 0
            page.route("**/thoughts", lambda route: route.fulfill(json={"rows":[example]}))
            page.locator("#recent").click()
            expect(page.locator("#chosen")).to_have_text("stop")
            assert page.inner_text("#trace-step") == "Word 3 / 3"
            page.locator("#ending").click()
            assert page.inner_text("#chosen") == "End of thought"
            assert page.locator("#tokens button").all_text_contents() == ["c","d","stop"]
            assert "0 occurrences" in page.inner_text("#long-link")
            page.locator("#prev").click()
            assert page.inner_text("#chosen") == "stop"
            page.unroute("**/thoughts")
            page.route("**/thoughts", lambda route: route.fulfill(status=503))
            page.locator("#recent").click()
            expect(page.locator("#trace-source")).to_contain_text("Keeping")
            page.locator("#original").click()
            assert page.inner_text("#chosen") == "for"
            # New build is running but its changelog has not arrived yet.
            version = "next-" + "8"*80
            facts.update(version=version, taught="z"*90, logged=90, replies=999999999999,
                         words=999999999999, weights=999999999999, up=0, took=0, cores=0)
            page.route("**/facts", lambda route: route.fulfill(json=facts))
            page.evaluate("refresh()")
            assert page.is_visible("#new-page")
            assert page.inner_text("#version") == version
            assert page.is_visible("#logging")
            assert page.inner_text("#live h2") == "Shipped changes"
            fits(page)
            page.route("**/changes", lambda route: route.fulfill(status=503))
            page.evaluate("refresh()")
            assert page.inner_text("#lab h2") == "Offline trials"
            page.unroute("**/changes")
            page.route("**/changes", lambda route: route.fulfill(content_type="text/html", body=f"""
                <h2 id="running-version">{version}</h2>
                <div class="timeline"><div class="entry"><i class="tag shipped"></i>
                <h3>Current</h3><p>{"W"*300}</p></div></div>
                <div id="lab"><div class="entry"><i class="tag lab"></i>
                <h3>Experimental</h3><p>Only offline.</p></div></div>"""))
            page.evaluate("refresh()")
            expect(page.locator("#live h2")).to_have_text("Current")
            assert page.inner_text("#live h2") == "Current"
            assert page.inner_text("#lab h2") == "Experimental"
            fits(page)
            page.unroute("**/changes")
            page.unroute("**/facts")
            page.evaluate("refresh()")
            expect(page.locator("#new-page")).to_be_hidden()
            expect(page.locator("#live h2")).not_to_have_text("Current")
            page.wait_for_selector("#live h2:not(:has-text('Shipped changes'))")
            page.route("**/facts", lambda route: route.fulfill(status=503))
            page.reload()
            expect(page.locator("#bigness")).to_contain_text("did not answer")
            assert page.is_visible(".privacy") and page.is_visible("#version")
            fits(page)
            assert not errors, errors
            page.close()
        browser.close()
        print("8 widths passed with current, mismatched, missing, recovered and offline data")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, launch(Path(tmp)/"blank.words") as url:
        check(url)
