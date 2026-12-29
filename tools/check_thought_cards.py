"""Exercise real PNG downloads, without live visitors or persistent browser data."""
from pathlib import Path
import struct
import tempfile
from playwright.sync_api import sync_playwright, expect
from check_thoughts import launch


def download(page, button, at, keyboard=False):
    with page.expect_download(timeout=5000) as result:
        if keyboard:
            button.press("Enter")
        else:
            button.click()
    assert result.value.suggested_filename == f"clanker-{at}.png"
    data = result.value.path().read_bytes()
    assert data.startswith(b"\x89PNG\r\n\x1a\n")
    width, height = struct.unpack(">II", data[16:24])
    assert width == 1200 and 810 <= height <= 8000
    return data


def main():
    now = dict(at=1798554693183, path=["gently", "softly", "slowly"], phase="idle",
               checked=64, inferred=2, fragment=["slowly", "the", "sun", "rose"], source="thread",
               evidence=dict(links=[7, 1], orders=[7, 5, 81], triples=[0, 7], endings=11))
    old = dict(now, at=now["at"]-4000, phase="dream", evidence=None, path=["x"*48]*3, fragment=["wide"*12]*7)
    errors = []
    with tempfile.TemporaryDirectory() as tmp, launch(Path(tmp)/"blank.words") as url, sync_playwright() as pw:
        browser = pw.chromium.launch()
        for width in (320, 360, 390, 580, 768, 1024, 1280, 1920):
            page = browser.new_page(viewport={"width": width, "height": 850})
            page.set_default_timeout(6000)
            page.on("pageerror", lambda exc: errors.append(str(exc)))
            page.route("**/reflection", lambda r: r.fulfill(json=dict(now, tick=1, age_ms=100, strength=1)))
            page.route("**/thoughts", lambda r: r.fulfill(json={"rows":[now], "before":20}))
            page.route("**/thoughts?before=20", lambda r: r.fulfill(json={"rows":[old], "before":None}))
            page.goto(url)
            page.locator("#text").fill("Private draft")
            live = download(page, page.locator("#save-now"), now["at"])
            printed = page.evaluate("""row=>{
              const draw=CanvasRenderingContext2D.prototype.fillText, log=[];
              CanvasRenderingContext2D.prototype.fillText=function(s,...args){log.push(s);draw.call(this,s,...args)};
              try {
                thoughtCard(row);
                const [a,b,c]=row.path;
                const probes=[[a],[b],[c],[a,b],[b,c],[a,c],[a,b,c],["elsewhere"]];
                for(const fragment of probes){
                  const r={...row,fragment};
                  const note=thoughtFocus(r);
                  if(!note || !explainThought(r,1).textContent.includes(note)) throw Error(note);
                  if(fragment.length===3 && !note.includes("All three")) throw Error(note);
                  if(!fragment.some(w=>row.path.includes(w)) && !note.includes("No path")) throw Error(note);
                }
                if(thoughtFocus({...row,evidence:null}) || thoughtFocus({...row,review:{}})) throw Error("fabricated overlap");
                thoughtCard({...row, inferred:0, evidence:{...row.evidence,triples:[3,1]}});
                thoughtCard({...row,evidence:null});
                return log.join(" ");
              } finally {CanvasRenderingContext2D.prototype.fillText=draw}
            }""", now)
            for phrase in ["Only “slowly” carried into the line.", "slowly the sun rose","The previous path ended","shared a topic","5×",
                           "no count", "No new link qualified", "least common piece", "no word counts"]:
                assert phrase in printed, (phrase, printed)
            assert "Private draft" not in printed
            page.locator("#pause").click()
            assert page.locator("#reflection").evaluate("e=>e.scrollWidth<=e.clientWidth")
            page.locator("button[data-tab=thoughts]:visible,button[data-view=thoughts]:visible").first.click()
            save = page.locator(".thought-frame button")
            assert download(page, save, now["at"], True) == live
            expect(page.locator(".thought")).to_have_attribute("aria-expanded", "false")
            page.locator(".thought").press("Enter")
            expect(page.locator(".why")).to_contain_text("Only “slowly” carried into the line.")
            expect(page.locator(".why")).to_be_visible()
            assert download(page, save, now["at"]) == live
            expect(page.locator(".why")).to_be_visible()
            page.locator("#older").click()
            page.locator("[data-phase=dream].thought").wait_for()
            assert download(page, save, old["at"]) != live
            assert page.evaluate("""() => ['#history','.thought-frame','.thoughtmeta'].every(s=>{
              const e=document.querySelector(s);return e.scrollWidth<=e.clientWidth+1
            })""")
            page.locator("#newer").click()
            page.locator("[data-phase=idle].thought").wait_for()
            assert page.locator("#text").input_value() == "Private draft"
            page.close()
        browser.close()
    assert not errors, errors
    print("32 PNG downloads passed on 8 widths, including keyboard, pause, history and long words")


if __name__ == "__main__":
    main()
