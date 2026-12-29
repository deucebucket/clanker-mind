"""Exercise the unattended dream cycle against a disposable real server.

Run on the host after building release, passing a settled development weights
file. The trial waits through the first nap without opening a browser or sending
chat, then wakes only its loopback server with one isolated /hear request.
"""
import json
from pathlib import Path
import shutil
import sys
import tempfile
import time
from urllib.request import Request, urlopen

from playwright.sync_api import sync_playwright

from check_thoughts import digest, launch


def get_json(url, path):
    with urlopen(url + path, timeout=8) as response:
        assert response.status == 200, (path, response.status)
        return json.loads(response.read())


def phase_of(sample):
    return sample.get("phase", sample.get("data-phase"))


def validate_rows(rows):
    assert rows, "unattended worker did not append thought rows"
    sources = {"thread", "recent", "revisit", "explore"}
    phases = set()
    for index, row in enumerate(rows):
        assert row.get("source") in sources, row
        assert isinstance(row.get("grounded"), bool), row
        assert row.get("phase") in {"idle", "dream"}, row
        phases.add(row["phase"])
        path = row.get("path", [])
        fragment = row.get("fragment", [])
        assert len(path) == 3 and all(isinstance(w, str) and w for w in path), row
        assert all(a.casefold() != b.casefold() for a, b in zip(path, path[1:])), row
        assert all(a.casefold() != b.casefold() for a, b in zip(fragment, fragment[1:])), row
        evidence = row["evidence"]
        assert len(evidence["links"]) == 2 and min(evidence["links"]) > 0
        assert 0 <= evidence["endings"] and row["version"]
        assert len(evidence["orders"]) == max(len(fragment)-1,0)
        assert len(evidence["triples"]) == max(len(fragment)-2,0)
        assert all(isinstance(n,int) and n >= 0 for n in evidence["triples"])
        if fragment:
            assert row["grounded"] and min(evidence["orders"]) >= 2
            assert {w.casefold() for w in fragment} & {w.casefold() for w in path}, row
        # /thoughts is newest first. The older neighbour is the prior sample
        # in time, so a thread continuation joins its last word to this start.
        if index + 1 < len(rows):
            older = rows[index + 1]
            continued = row.get("continued")
            assert isinstance(continued, bool), row
            should_continue = (row["source"] == "thread"
                               and path[0] == older["path"][-1])
            assert continued == should_continue, (row, older)
            if row["source"] == "thread":
                assert should_continue and evidence["prior_at"] == older["at"]
    assert phases == {"idle", "dream"}, phases
    return phases


def main():
    source = Path(sys.argv[1])
    assert source.is_file()
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        weights = Path(tmp) / "dream-trial.words"
        shutil.copyfile(source, weights)
        journal = Path(str(weights) + ".thoughts")
        before = digest(weights)
        browser = None
        try:
            with launch(weights) as url:
                # The first 73 seconds are deliberately unattended: no browser,
                # page load, chat, or reflection polling is done in this window.
                started = time.monotonic()
                time.sleep(73)
                initial = get_json(url, "/thoughts")
                phases = validate_rows(initial["rows"])
                observed = time.monotonic() - started
                assert observed >= 73

                # The 73 second wait lands inside the 18 second dream window.
                # Poll only the reflection endpoint to absorb scheduler jitter
                # at the 60 second nap boundary.
                until = time.monotonic() + 10
                dream = None
                reflection_latencies = []
                while time.monotonic() < until:
                    before_request = time.monotonic()
                    current = get_json(url, "/reflection")
                    reflection_latencies.append(time.monotonic() - before_request)
                    if phase_of(current) == "dream":
                        dream = current
                        break
                    time.sleep(.35)
                assert dream is not None, current

                unique = "Zyphorqalmint"
                sent = time.monotonic()
                request = Request(
                    url + "/hear", data=("trial\n" + unique).encode(), method="POST",
                    headers={"X-Clanker": "1", "X-Clanker-Key": "dream-trial-key",
                             "Content-Type": "text/plain"},
                )
                with urlopen(request, timeout=15) as response:
                    private = response.read().decode()
                    assert response.status == 200
                response_latency = time.monotonic() - sent
                assert unique.casefold() in private.casefold()

                # Wake is visible promptly through /reflection. Wait for the
                # first post-message sample, without issuing another chat or
                # blocking for a full nap period.
                wake_deadline = time.monotonic() + 24
                first_new = None
                last = None
                while time.monotonic() < wake_deadline:
                    before_request = time.monotonic()
                    last = get_json(url, "/reflection")
                    reflection_latencies.append(time.monotonic() - before_request)
                    if last.get("tick", 0) > dream.get("tick", 0):
                        first_new = last
                        break
                    time.sleep(.35)
                first_latency = time.monotonic() - sent
                assert first_new is not None, last
                assert phase_of(first_new) == "idle", first_new
                assert first_new.get("source") == "explore", first_new
                # The unique message must never enter the output-only journal.
                # Fetching it again here is the only journal access after wake.
                final = get_json(url, "/thoughts")
                assert unique.casefold() not in json.dumps(final).casefold()
                validate_rows(final["rows"])

                browser = pw.chromium.launch()
                page = browser.new_page(viewport={"width": 1280, "height": 800})
                page.set_default_timeout(8000)
                page.goto(url)
                page.locator("[data-view=thoughts]").click()
                page.wait_for_selector("#entries .thought")
                attrs = page.locator("#entries .thought").evaluate_all("""nodes => nodes.map(n => ({
                  phase:n.dataset.phase, source:n.dataset.source,
                  grounded:n.dataset.grounded, continued:n.dataset.continued
                }))""")
                assert attrs, "thought rows did not render"
                assert all(a["phase"] in {"idle", "dream"} for a in attrs), attrs
                assert all(a["source"] in {"thread", "recent", "revisit", "explore"}
                           for a in attrs), attrs
                assert all(a["grounded"] in {"true", "false"} for a in attrs), attrs
                assert all(a["continued"] in {"true", "false"} for a in attrs), attrs
                first_thought = page.locator("#entries .thought").first
                why = first_thought.locator(".why")
                assert why.is_hidden()
                first_thought.click()
                assert first_thought.get_attribute("aria-expanded") == "true"
                assert why.is_visible()
                assert "learned word pair" in why.inner_text()
                assert "possible link" in why.inner_text()
                assert "last pair" in why.inner_text()
                assert why.evaluate("el => getComputedStyle(el).display !== 'none'")
                first_thought.click()
                assert first_thought.get_attribute("aria-expanded") == "false"
                assert why.is_hidden()
                assert before == digest(weights)
                assert journal.is_file() and journal.stat().st_size > 0
                print("PASS unattended idle-to-dream log, source/continuation contract, ")
                print(f"     expandable evidence and private reply; unattended {observed:.1f}s, /hear {response_latency:.2f}s, first sample {first_latency:.2f}s")
                print(f"     worst /reflection GET {max(reflection_latencies, default=0):.3f}s")
                page.close()
        finally:
            if browser is not None:
                browser.close()


if __name__ == "__main__":
    main()
