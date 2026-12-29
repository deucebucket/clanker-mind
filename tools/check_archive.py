"""Exercise private saved-chat archive access, votes, restart and UI.

Run on the build host after compiling the release server and pass a frozen
development full.words file. This script copies only that weights file, writes
fixture logs in a temporary directory, and contacts a private loopback server.
"""
from contextlib import contextmanager
from datetime import datetime, timedelta, timezone
import json
import time
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
from urllib.error import HTTPError
from urllib.request import Request, urlopen

from playwright.sync_api import sync_playwright, expect

from check_thoughts import ROOT, digest


@contextmanager
def launch(weights, log_folder, rate_folder):
    with subprocess.Popen(
        [ROOT / "target/release/clanker-mind", weights, "--port", "0",
         "--repo", ROOT / "clanker", "--log", log_folder, "--rate", rate_folder],
        stdout=subprocess.PIPE, text=True,
    ) as server:
        try:
            assert server.stdout.readline().startswith("mind open")
            url = server.stdout.readline().strip().rstrip("/")
            assert url.startswith("http://127.0.0.1:")
            assert server.stdout.readline().startswith("version ")
            with urlopen(url + "/state", timeout=10) as response:
                assert response.status == 200
            yield url
        finally:
            server.terminate()
            server.wait(timeout=15)


def exchange(url, path, body="", owner=None, key=None):
    headers = {"X-Clanker": "1", "Content-Type": "text/plain"}
    if owner is not None:
        headers["X-Clanker-Owner"] = owner
    if key is not None:
        headers["X-Clanker-Key"] = key
    request = Request(url + path, data=body.encode(), headers=headers, method="POST")
    try:
        with urlopen(request, timeout=20) as response:
            return response.status, response.read().decode()
    except HTTPError as error:
        return error.code, error.read().decode()


def archive(url, owner, cursor=""):
    status, body = exchange(url, "/archive", cursor, owner)
    assert status == 200, (status, body)
    result = json.loads(body)
    assert set(result) == {"rows", "before"}, result
    assert len(result["rows"]) <= 40
    assert all(isinstance(row.get("key"), str) and row["key"] for row in result["rows"])
    assert all(isinstance(row.get("line"), str) for row in result["rows"])
    assert all(row.get("vote") in {None, "good", "bad", "none"}
               or isinstance(row.get("vote"), str) and row["vote"].startswith("prefer ")
               for row in result["rows"])
    return result


def make_row(at, name, visitor, said, drafts, chosen, salt):
    return {
        "at": at,
        "name": name,
        "visitor": visitor,
        "heard": f"Fixture {salt} asked about yesterday.",
        "said": said,
        "drafts": drafts,
        "chosen": chosen,
        "version": "legacy-v1",
        "taught": 17 + salt,
        "reading": [101 + salt, 111, 121, 131, 141, 151, 161],
    }


def write_legacy(log_folder):
    now = datetime.now(timezone.utc).replace(microsecond=0)
    path = log_folder / f"chats-{now.date().isoformat()}.jsonl"
    full_drafts = [
        {"text": "A gentle draft", "worth": 0.7, "answers": 0.6,
         "predicted": [125] * 7, "reading": [115] * 7,
         "contributions": {"answers": 0.6, "holds": 0.1}},
        {"text": "Another considered draft", "worth": 0.4, "answers": 0.3,
         "predicted": [135] * 7, "reading": [125] * 7,
         "contributions": {"answers": 0.3, "holds": 0.1}},
        {"text": "Literal <script>archivePwned=1</script>", "worth": 0.2,
         "answers": 0.1, "predicted": [145] * 7, "reading": [135] * 7,
         "contributions": {"answers": 0.1, "holds": 0.1}},
    ]
    legacy = make_row(
        (now - timedelta(minutes=3)).isoformat().replace("+00:00", "Z"),
        "Old participant", "legacy-visitor", "A gentle draft", ["A gentle draft", "Another draft"], 0, 1,
    )
    # Leave out `id` on purpose and preserve the legacy strings for said/drafts.
    xss = make_row(
        (now - timedelta(minutes=2)).isoformat().replace("+00:00", "Z"),
        '<img src=x onerror="window.archivePwned=1">', "xss-visitor",
        full_drafts[0], full_drafts, 0, 2,
    )
    metadata = make_row(
        (now - timedelta(minutes=1)).isoformat().replace("+00:00", "Z"),
        "Metadata only", "metadata-visitor", None, [], None, 3,
    )
    numeric = {"at": (now - timedelta(minutes=4)).isoformat().replace("+00:00", "Z"),
               "input_words": 8, "draft_count": 5}
    rows = []
    for i in range(40):
        at = (now - timedelta(seconds=240 - i)).isoformat().replace("+00:00", "Z")
        draft = f"Saved legacy reply {i}"
        rows.append(make_row(at, f"Legacy {i}", f"visitor-{i}", draft, [draft], 0, i + 4))
    with path.open("w", encoding="utf-8") as output:
        output.write("not json at all\n")
        output.write("{\"unfinished\": [}\n")
        output.write("123456789\n")
        for row in rows + [legacy, xss, metadata, numeric]:
            output.write(json.dumps(row, ensure_ascii=False) + "\n")
    return path, legacy, xss, metadata, numeric, full_drafts


def test_viewport(browser, url, owner, width, height, errors):
    page = browser.new_page(viewport={"width": width, "height": height})
    page.set_default_timeout(10000)
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.add_init_script("localStorage.setItem('clanker-owner', " + json.dumps(owner) + ")")
    page.goto(url + "/review")
    page.wait_for_selector("#review-entries .review-row")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), width
    assert page.locator(".review-row[data-key]").count() > 0
    assert page.locator("#review-status").is_visible()
    assert page.locator("#review-person").count() > 0
    assert not page.evaluate("localStorage.getItem('review-archive')")
    return page


def main():
    source = Path(sys.argv[1])
    assert source.is_file()
    errors = []
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        folder = Path(tmp)
        weights = folder / "full.words"
        shutil.copyfile(source, weights)  # no sidecars are copied
        before = digest(weights)
        log_folder, rate_folder = folder / "logs", folder / "rate"
        log_folder.mkdir()
        rate_folder.mkdir()
        fixture_path, legacy_fixture, xss_fixture, metadata_fixture, numeric_fixture, full_drafts = write_legacy(log_folder)

        browser = pw.chromium.launch()
        with launch(weights, log_folder, rate_folder) as url:
            owner = (rate_folder / "owner.key").read_text().strip()
            assert owner

            # Archive routes deny requests without the private owner credential.
            assert exchange(url, "/archive")[0] == 403
            assert exchange(url, "/archive", owner="wrong-owner")[0] == 403

            # Make an actual chat and a new-conversation event. Neither request
            # leaves this disposable loopback server.
            key = "archive-test-key-012345"
            status, raw = exchange(url, "/hear", "ArchiveVisitor\nTell me about a quiet garden.", key=key)
            assert status == 200, (status, raw)
            actual_reply = json.loads(raw)["reply"]
            status, second_raw = exchange(url, "/hear", "ArchiveVisitor\nI feel very worried about this.",key=key)
            assert status==200
            second_reply=json.loads(second_raw)["reply"]
            deadline=time.monotonic()+12
            while time.monotonic()<deadline:
                linked=next((r for r in archive(url,owner)["rows"] if r.get("review")),None)
                if linked:break
                time.sleep(.3)
            assert linked
            link_at,alt,count,miss,shift,margin=json.loads(linked["review"])
            assert linked["key"] not in urlopen(url+"/thoughts").read().decode()
            original=actual_reply["said"]
            assert actual_reply["drafts"][alt]["predicted"] != original["predicted"]
            assert abs(original["worth"]-actual_reply["drafts"][alt]["worth"]-margin)<.0001
            assert abs((sum((x-y)**2 for x,y in zip(original["predicted"],second_reply["speaker"]))/7)**.5-miss)<.001
            status, result = exchange(url, "/new", "ArchiveVisitor", key=key)
            assert status == 200 and json.loads(result) is True

            first = archive(url, owner)
            assert first["before"] is not None, first
            first_decoded = [json.loads(row["line"]) for row in first["rows"]]
            objects = [row for row in first_decoded if isinstance(row, dict)]
            assert any(row.get("name") == "ArchiveVisitor" for row in objects)
            actual = next(row for row in objects if row.get("heard")=="Tell me about a quiet garden.")
            assert set(("at", "name", "visitor", "heard", "said", "drafts", "chosen",
                        "version", "taught", "reading")).issubset(actual), actual
            assert any(t.get("began") and t.get("name")=="ArchiveVisitor" for t in objects)
            assert actual["said"] == actual_reply.get("said")
            assert actual["drafts"] == actual_reply["drafts"]
            assert actual["visitor"] != key and key not in str(first) and owner not in str(first)
            assert exchange(url, "/review-vote", "fake good")[0] == 403
            assert exchange(url, "/archive", "../", owner)[0] == 400
            assert exchange(url, "/rate", str(actual["id"])+" good", owner)[0] == 200
            assert any(r["vote"]=="good" and json.loads(r["line"]).get("id")==actual["id"]
                       for r in archive(url,owner)["rows"])
            for attr in ("recalled","filled","minded","speaker","wanted","own","landed"):
                assert actual[attr]==actual_reply[attr]
            assert actual["heard"] == "Tell me about a quiet garden."
            assert isinstance(actual["visitor"], str) and actual["visitor"] != "ArchiveVisitor"
            assert isinstance(actual["reading"], list)
            assert actual["chosen"] == next(i for i, draft in enumerate(actual["drafts"])
                                            if draft.get("text") == actual["said"]["text"])

            # An opaque cursor gets the next 40-row page without overlap.
            second = archive(url, owner, first["before"])
            assert len(first["rows"]) == 40 and second["rows"]
            first_keys = {row["key"] for row in first["rows"]}
            second_keys = {row["key"] for row in second["rows"]}
            assert first_keys.isdisjoint(second_keys)
            assert second["before"] is None
            all_decoded = first_decoded + [json.loads(row["line"]) for row in second["rows"] if "unfinished" not in row["line"]]
            assert any(row == legacy_fixture for row in all_decoded)
            assert any(row == xss_fixture for row in all_decoded)
            assert any(row == metadata_fixture for row in all_decoded)
            assert any(row == numeric_fixture for row in all_decoded)
            assert not any(row["line"] == "123456789" for row in first["rows"] + second["rows"])

            legacy_entry = next(row for row in first["rows"] + second["rows"]
                                if json.loads(row["line"]).get("name") == "Old participant")
            legacy_raw = json.loads(legacy_entry["line"])
            assert "id" not in legacy_raw and isinstance(legacy_raw["said"], str)
            assert all(isinstance(draft, str) for draft in legacy_raw["drafts"])

            # Good/bad/none clear and reapply ordinary feedback. Preference
            # refers to original zero-based draft index 2.
            key_to_vote = next(row for row in first["rows"]
                               if json.loads(row["line"]).get("name") == "Old participant")["key"]
            for vote in ("good", "bad", "none"):
                status, result = exchange(url, "/review-vote", f"{key_to_vote} {vote}", owner)
                assert status == 200 and json.loads(result) is True, (status, result)
                refreshed = archive(url, owner)
                saved = next(row for row in refreshed["rows"] if row["key"] == key_to_vote)
                assert saved["vote"] == vote
            prefer_key = next(row["key"] for row in first["rows"]
                              if json.loads(row["line"]).get("name") == xss_fixture["name"])
            status, result = exchange(url, "/review-vote", f"{prefer_key} prefer 2", owner)
            assert status == 200 and json.loads(result) is True, (status, result)
            saved_preference = next(row for row in archive(url, owner)["rows"]
                                    if row["key"] == prefer_key)
            assert saved_preference["vote"] == "prefer 2"
            status, result = exchange(url, "/review-vote", f"{prefer_key} prefer 99", owner)
            assert status != 200 or json.loads(result) is not True
            status, result = exchange(url, "/review-vote", "stale-key good", owner)
            assert status != 200 or json.loads(result) is not True

            # Vote persistence is checked against a restarted server below.
            chosen_owner = owner

        with launch(weights, log_folder, rate_folder) as url:
            persisted = archive(url, chosen_owner)
            saved = next(row for row in persisted["rows"] if row["key"] == prefer_key)
            assert saved["vote"] == "prefer 2"
            page = test_viewport(browser, url, chosen_owner, 1280, 800, errors)
            expect(page.locator("#review-entries")).to_contain_text("Old participant")
            decision=page.locator(".review-row").filter(has_text="Tell me about a quiet garden.")
            decision.locator(".flow summary").click()
            expect(decision.locator(".flow")).to_contain_text("Later review")
            expect(decision.locator(".flow")).to_contain_text("Runner-up")
            expect(decision.locator(".flow")).to_contain_text(actual_reply["drafts"][alt]["text"])
            assert page.evaluate("window.archivePwned !== 1")
            assert page.locator("#review-entries img, #review-entries script").count() == 0
            assert "<img src=x onerror=\"window.archivePwned=1\">" in page.locator("#review-entries").inner_text()
            assert "no recoverable chat text" in page.locator("#gaps").inner_text()
            xss_row = page.locator(".review-row").filter(has_text="Literal <script>archivePwned=1</script>")
            assert xss_row.count() == 1
            xss_row.locator("details.drafts summary").click()
            assert xss_row.locator(".draft-review").count() == 3
            xss_row.locator(".prefer-draft[data-index='2']").click()
            expect(xss_row.locator(".review-vote")).to_contain_text("Preferred draft")
            xss_row.locator("[data-vote=good]").click()
            expect(xss_row.locator(".review-vote")).to_contain_text("good")
            page.locator("#load-older").click()
            expect(page.locator("#review-entries")).to_contain_text("Legacy 0")
            page.goto(url + "/")
            page.locator("button[data-view=thoughts]").click()
            card=page.locator(".thought[data-phase=review]").first
            card.click()
            link=card.locator("a")
            expect(link).to_have_attribute("href","/review#decision="+str(link_at))
            with page.expect_popup() as opened:
                link.click()
            private=opened.value
            expect(private.locator(".linked .flow[open]")).to_contain_text(actual_reply["drafts"][alt]["text"])
            expect(private.locator(".linked .visitor-text")).to_have_text("Tell me about a quiet garden.")
            private.close()
            page.close()

            phone = test_viewport(browser, url, chosen_owner, 390, 844, errors)
            assert phone.locator("#review-entries").is_visible()
            assert phone.evaluate("document.documentElement.scrollWidth <= innerWidth")
            phone.close()
            assert not errors, errors

        assert fixture_path.is_file()
        assert digest(weights) == before
        browser.close()
    print("PASS private owner archive, raw-field compatibility, cursor pages, safe rendering, votes and restart persistence")


if __name__ == "__main__":
    main()
