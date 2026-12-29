"""Playwright checks against a disposable SER5 copy only. No remote URLs."""
from pathlib import Path
import json
import shutil
import sys
import tempfile
from playwright.sync_api import expect
from check_thoughts import digest, launch, sync_playwright

SIZES = [(320,568),(360,640),(390,844),(430,932),(667,375),(700,760),
         (768,1024),(820,640),(1024,768),(1280,820),(1440,900),(1920,1080)]
STAGES = ["read","state","topic","recall","facts","draft","score","learn"]


def check(page, url, reduced, prefix):
    issues, posts, ticks = [], [], []
    page.set_default_timeout(5000)
    page.on("pageerror", lambda err: issues.append(str(err)))
    page.on("request", lambda r: posts.append(r.url) if r.method=="POST" else None)
    page.on("response", lambda r: ticks.append(r.text()) if r.url.endswith("/flow") else None)
    page.emulate_media(reduced_motion="reduce" if reduced else "no-preference")
    page.goto(url)
    page.wait_for_selector("#stats b", state="attached")
    assert page.locator("#mood-name").inner_text().startswith("Clanker ·")
    page.locator("#mood").click()
    assert "urgency" in page.locator("#mood-explain").inner_text().lower()
    page.keyboard.press("Escape")
    assert page.evaluate("""() => [
      [128,128,128,0,128,128,128],[26,247,237,225,201,128,128],
      [86,191,36,209,148,128,128],[70,110,82,144,70,75,90],
      [148,88,158,118,133,140,128],null
    ].map(x=>moodReading(x).label)""")==["Settled","Angry","Worried","Subdued","Calm","Unknown"]
    page.locator("#flow").click()
    assert page.locator("#f-nodes .module").count()==12
    assert page.locator("#f-pipes g").count()==11
    page.locator("#who").fill("Probe" + str(reduced))

    def send(text, fact=False):
        with page.expect_response("**/hear",timeout=30000) as req:
            page.locator("#text").fill(text)
            page.locator("#send").click()
        data=req.value.json()
        page.wait_for_selector("#send:enabled",timeout=15000)
        assert page.locator("#oops").inner_text()==""
        stages=data["input"]["flow"]
        assert [x[0] for x in stages]==[x for x in STAGES if not (fact and x=="draft")], stages
        assert all(type(x[1])==int and x[1]>=0 for x in stages)
        assert len(req.value.request.headers["x-clanker-flow"])==32
        assert page.locator('[data-node="draft"]').evaluate("e=>e.classList.contains('bypassed')")==fact
        return data["reply"]

    send("My name is Orion.")
    r=send("What is my name?",True)
    assert "Orion" in r["said"]["text"]
    r=send("My motorcycle needs a new coat of paint. Which color would you choose?")
    assert len(r["drafts"])>1
    assert all(x in STAGES or x=="" for x in ticks)
    assert page.request.get(url+"/flow",headers={"X-Clanker-Flow":"f"*32}).text()==""
    assert page.evaluate("""r=>{
      const result=Circuit.evaluate(Circuit.initial(),r.drafts);
      return result.scores.every((s,i)=>s===r.drafts[i].worth)
        && r.drafts[result.index].text===r.said.text
    }""",r)
    assert page.locator('[data-node=recall] small').inner_text().startswith(str(len(r["recalled"])))
    assert page.locator('[data-node=draft] small').inner_text().startswith(str(len(r["drafts"])))
    assert page.locator("#f-nodes .worked").count()==9
    before=len(posts)
    page.locator("[data-node=recall]").click()
    assert "Found in" in page.locator("#f-info").inner_text()
    page.locator("#f-in").click()
    page.locator("#f-out").click()
    page.locator("#f-fit").click()
    page.locator("#f-edit").click()
    assert "Same choice" in page.locator("#f-result").inner_text()
    page.locator('[data-node=n5]').click()
    page.locator("#f-weight").fill("-1")
    page.locator("#f-weight").press("Enter")
    assert "differs" in page.locator("#f-result").inner_text()
    assert page.evaluate("""() => {
        const g=Circuit.initial(), a=g.nodes[0], b=g.nodes[4];
        const throws=f=>{try{f()}catch{return true}return false};
        const d=Object.fromEntries(['answers','holds','steers','fit','taught','called','worn',
          'recites','attuned','keeps','agrees','repeats','length','more'].map(k=>[k,0]));
        const drafts=[{contributions:d},{contributions:d}];
        const extra={...b,id:'n7'};
        const g2=Circuit.connect({...g,nodes:[...g.nodes,extra]},'n5','n7');
        return Circuit.evaluate(g,drafts).index===1
          && throws(()=>Circuit.connect(g2,'n7','n5'))
          && throws(()=>Circuit.connect(g,'n1','n5'))
          && throws(()=>Circuit.connect(g,'n6','n1'))
          && throws(()=>Circuit.connect(g,'n1','n1'))
          && throws(()=>Circuit.evaluate(g,[]))
          && throws(()=>Circuit.validate({...g,text:"no"}))
          && throws(()=>Circuit.validate({nodes:[...g.nodes,a],edges:[]}))
          && ['__proto__','constructor','<tag>'].every(type=>throws(()=>Circuit.validate({nodes:[{...a,type}],edges:[]})))
          && [NaN,Infinity,1e100,"oops"].every(weight=>throws(()=>Circuit.validate({nodes:[{...a,weight}],edges:[]})));
    }""")
    page.get_by_text("Unlink",exact=True).first.click()
    assert "Cannot run" in page.locator("#f-result").inner_text()
    page.locator("[data-node=n1] .out").click()
    page.locator("[data-node=n5] .in").click()
    assert "Cannot run" not in page.locator("#f-result").inner_text()
    page.locator("#f-new").click()
    for kind in ["term_answers","mix","winner"]:
        page.locator("#f-type").select_option(kind)
        page.locator("#f-add").click()
    for n in [1,2]:
        page.locator(f"[data-node=n{n}] .out").click()
        page.locator(f"[data-node=n{n+1}] .in").click()
    assert "Sandbox winner" in page.locator("#f-result").text_content(),page.locator("#f-result").inner_text()
    page.locator("[data-node=n2]").press("ArrowDown")
    box=page.locator("[data-node=n2]").bounding_box()
    page.mouse.move(box["x"]+40,box["y"]+35)
    page.mouse.down()
    page.mouse.move(box["x"]+55,box["y"]+100,steps=5)
    page.mouse.up()
    assert page.locator("[data-node=n2]").bounding_box()["y"]>box["y"]
    with page.expect_download() as download:
        page.locator("#f-save").click()
    config=download.value.path().read_text()
    assert "Orion" not in config and "text" not in config
    graph=json.loads(config)
    assert len(graph["nodes"])==3 and len(graph["edges"])==2
    page.locator("#f-default").click()
    page.locator("#f-undo").click()
    assert page.locator("#f-nodes .module").count()==3
    page.locator("#f-default").click()
    page.locator("#f-file").set_input_files({"name":"try.json","mimeType":"application/json","buffer":b'{"broken":true}'})
    expect(page.locator("#f-notice")).to_contain_text("invalid")
    assert page.locator("#f-nodes .module").count()==6
    page.locator("#f-file").set_input_files({"name":"try.json","mimeType":"application/json","buffer":config.encode()})
    expect(page.locator("#f-nodes .module")).to_have_count(3)
    assert len(posts)==before
    page.reload()
    page.locator("#flow").click()
    page.locator("#f-edit").click()
    assert page.locator("#f-nodes .module").count()==3
    assert "Send a chat" in page.locator("#f-result").inner_text()
    page.locator("#f-default").click()
    page.keyboard.press("Escape")
    page.locator("#links").click()
    assert page.locator("#factory").is_hidden()
    page.locator("#anatomy").click()
    page.locator("#flow").click()
    send("Can you remember the subject of our conversation?")
    for w,h in SIZES:
        page.set_viewport_size({"width":w,"height":h})
        for mode in ["compact","expanded","editor"]:
            if mode=="expanded":
                page.locator("#f-expand").click()
            if mode=="editor":
                page.locator("#f-edit").click()
            page.wait_for_timeout(90)
            errors=page.evaluate("""()=>{
              const errs=[], pad=document.querySelector('#f-pad').getBoundingClientRect();
              if(document.documentElement.scrollWidth>innerWidth)errs.push("overflow");
              for(const n of document.querySelectorAll('#f-nodes .module')){
                const r=n.getBoundingClientRect();
                if(r.left<pad.left-1||r.right>pad.right+1||r.top<pad.top-1||r.bottom>pad.bottom+1)errs.push(n.dataset.node);
              }
              for(const n of document.querySelectorAll('.fbar button,.instrument-head .views button')){
                const r=n.getBoundingClientRect();if(r.left<0||r.right>innerWidth+1||n.scrollWidth>n.clientWidth+1)errs.push(n.id)
              }
              return errs
            }""")
            assert not errors,(w,h,mode,errors)
            if prefix and not reduced and w in (320,390,768,1280):
                page.screenshot(path=f"{prefix}{w}{mode}.png")
        page.keyboard.press("Escape")
    page.locator("#clear").click()
    page.wait_for_selector(".hello")
    assert page.locator("#f-nodes .worked").count()==0
    # A real quiet cycle should arrive after chat invalidates the previous one.
    expect(page.locator("[data-node=journal] small")).to_contain_text("Tick ",timeout=20000)
    idle = page.locator("[data-node=journal] small").inner_text()
    assert int(idle.split()[1])>0
    # Empty and failed turns must never borrow the winner of the preceding turn.
    page.route("**/hear",lambda route:route.fulfill(status=429,body="wait"))
    page.locator("#text").fill("An interrupted request.")
    page.locator("#send").click()
    expect(page.locator("#f-indicator")).to_have_text("Turn failed")
    page.unroute("**/hear")
    assert not issues, issues
    print("PASS",len(SIZES)*3,"views, motion reduced",reduced,"real phases observed in flight",sorted(set(ticks)),flush=True)


def main():
    source=Path(sys.argv[1])
    before=digest(source)
    with tempfile.TemporaryDirectory() as tmp:
        store=Path(tmp)/"flow.words"
        shutil.copyfile(source,store)
        with launch(store) as url, sync_playwright() as p:
            b=p.chromium.launch()
            for reduced in [False,True]:
                page=b.new_page(viewport={"width":1280,"height":820})
                check(page,url,reduced,sys.argv[2] if len(sys.argv)>2 else "")
                page.close()
            b.close()
        with launch(Path(tmp)/"empty.words") as url, sync_playwright() as p:
            b=p.chromium.launch()
            page=b.new_page(viewport={"width":390,"height":844},is_mobile=True,has_touch=True)
            page.goto(url)
            page.locator("#flow").tap()
            page.locator("#text").fill("Unfamiliar tokens here.")
            page.locator("#send").tap()
            expect(page.locator("[data-node=reply] small")).to_have_text("Silence")
            page.locator("#f-edit").tap()
            assert "Send a chat" in page.locator("#f-result").inner_text()
            page.locator("#f-new").tap()
            for kind in ["term_answers","winner"]:
                page.locator("#f-type").select_option(kind)
                page.locator("#f-add").tap()
            page.locator("[data-node=n1] .out").tap()
            page.locator("[data-node=n2] .in").tap()
            assert page.locator("#f-pipes g").count()==1
            b.close()
            print("PASS untouched mind silence and touch wiring")
    assert digest(source)==before


if __name__=="__main__":
    main()
