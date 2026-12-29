"""Real shared idle output on a disposable copy, two browsers and restart.

Run after building the release server. Supply frozen development weights with a
settled word web. No server addresses, visitor data or sidecars are accepted.
"""
from contextlib import contextmanager
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from playwright.sync_api import sync_playwright, expect

ROOT = Path(__file__).resolve().parents[1]


@contextmanager
def launch(weights):
    with subprocess.Popen([ROOT/"target/release/clanker-mind", weights, "--port", "0",
                           "--repo", ROOT/"clanker"], stdout=subprocess.PIPE, text=True) as server:
        try:
            assert server.stdout.readline().startswith("mind open")
            url = server.stdout.readline().strip().rstrip("/")
            assert url.startswith("http://127.0.0.1:")
            yield url
        finally:
            server.terminate()
            server.wait(timeout=15)


def digest(weights):
    with weights.open("rb") as source:
        return hashlib.file_digest(source, "sha256").digest()


def main():
    source = Path(sys.argv[1])
    assert source.is_file()
    errors = []
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        weights = Path(tmp) / "copy.words"
        shutil.copyfile(source, weights)
        journal = Path(str(weights)+".thoughts")
        before = digest(weights)
        browser = pw.chromium.launch()
        with launch(weights) as url:
            desktop, phone = [browser.new_page(viewport={"width":w,"height":h})
                              for w,h in [(1280,800),(390,844)]]
            for page in [desktop,phone]:
                page.set_default_timeout(15000)
                page.on("pageerror", lambda e: errors.append(str(e)))
                page.goto(url)
            assert desktop.request.get(url+"/thoughts?before=bad").status == 400
            assert desktop.request.get(url+"/thoughts?before=0").json() == {"rows":[],"before":None}
            desktop.locator("#text").fill("Pending unsent text")
            desktop.locator("[data-view=thoughts]").click()
            phone.locator("button[data-tab=thoughts]").click()
            for page in (desktop,phone):
                page.wait_for_selector("#entries article p")
                expect(page.locator("#idea")).not_to_have_text("", timeout=12000)
                assert not page.locator("#say").is_visible()
                assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
                assert not page.evaluate("localStorage.getItem('thoughts')")
            oldest = desktop.request.get(url+"/thoughts").json()["rows"][-1]
            text = " ".join(oldest["fragment"])
            for page in (desktop,phone):
                expect(page.locator("#entries")).to_contain_text(text, timeout=12000)
            desktop.locator("#pause").click()
            paused_idea = desktop.locator("#idea").inner_text()
            frozen = desktop.locator("#reflection").inner_text()
            active = phone.locator("#idea").inner_text()
            phone.wait_for_function("s=>document.getElementById('idea').innerText!==s", arg=active)
            assert desktop.locator("#reflection").inner_text() == frozen
            assert desktop.locator("#idler").get_attribute("transform")
            desktop.locator("#pause").click()
            expect(desktop.locator("#idea")).not_to_have_text(paused_idea, timeout=10000)
            desktop.locator("[data-view=chat]").click()
            assert desktop.locator("#text").input_value() == "Pending unsent text"
            phone.locator("button[data-tab=chat]").click()
            assert phone.locator("#say").is_visible()
            for page in [desktop,phone]:
                page.close()
        assert before == digest(weights)
        prior = journal.read_bytes()
        assert prior and b"Pending unsent text" not in prior
        # Extend with valid copies to exercise multiple pages after restart.
        with journal.open("ab") as out:
            for _ in range(65):
                out.write(prior.splitlines(keepends=True)[0])
        with launch(weights) as url:
            page = browser.new_page()
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.goto(url)
            page.locator("[data-view=thoughts]").click()
            expect(page.locator("#entries article")).to_have_count(30)
            page.locator("#older").click()
            page.locator("#newer").wait_for()
            page.locator("#older").click()
            expect(page.locator("#older")).to_be_hidden()
            expect(page.locator("#entries")).to_contain_text(text)
            page.locator("#latest").click()
            expect(page.locator("#newer")).to_be_hidden()
            expect(page.locator("#entries article")).to_have_count(30)
            assert not errors, errors
        assert digest(weights) == before
        browser.close()
    print("PASS real shared idle output, two visitors, local pause, draft preservation, restart, pagination, identical weights")


if __name__=="__main__":
    main()
