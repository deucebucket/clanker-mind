"""Responsive visual regression checks. Run with a disposable mind on the test system."""
from pathlib import Path
import sys
import tempfile
import shutil
from playwright.sync_api import sync_playwright
from check_archive import launch

SIZES = [(1280,820),(390,844),(320,568),(699,780),(700,750),(768,1024),
         (844,390),(1024,768),(1099,720),(1100,720),(1366,768),(1440,900),
         (1920,1080),(2560,1440),(360,640),(430,932),(540,720),(600,780)]
CHECK = """() => {
  const box = e=>e.getBoundingClientRect(), errors=[];
  const active=e=>e && box(e).width && box(e).height;
  const visible=sel=>[...document.querySelectorAll(sel)].filter(active);
  function separate(sel){
    const items=visible(sel);
    for (let i=0;i<items.length;i++) for(const item of items.slice(i+1)){
      const a=box(items[i]),b=box(item);
      if(Math.min(a.right,b.right)-Math.max(a.left,b.left)>1 &&
         Math.min(a.bottom,b.bottom)-Math.max(a.top,b.top)>1)
        errors.push([sel,items[i].id||items[i].textContent.slice(0,15),item.id||item.textContent.slice(0,15)]);
    }
  }
  for(const sel of ['.bar>*','.instrument-head>*','.instrument-head,#brain,#now,#reflection,#web-tools,#network',
     '#reflection>*','.meter .use','.chathead,#log,#notice,#say,#updated','#sites text','.tabs button,#keeping',
     '#chatviews,#keeping','#say>*','.legend span','#web-tools>*','.draft em,.draft span'])separate(sel);
  for(const e of visible('.app,.bar,.stage,.scan,.readout,.block,.meter,.use,.chat,#log,.msg,.analysis,.score-compare,#web-tools,#say')){
    if(e.scrollWidth>e.clientWidth+1)errors.push([e.id||e.className,'overflow',e.scrollWidth-e.clientWidth]);
  }
  for(const e of visible('#sites text,#network .node-label')){
    const a=box(e),b=box(e.closest('svg'));
    if(a.left<b.left-1||a.right>b.right+1||a.top<b.top-1||a.bottom>b.bottom+1)errors.push(['outside',e.textContent.slice(0,18)]);
  }
  for(const text of visible('#network .node-label')){
    const circle=text.parentNode.querySelector('circle');
    if(circle && box(text).width>box(circle).width+1)errors.push("web label exceeds its disc");
  }
  for(const label of visible('#sites text')){
    if(label.textContent.includes('K.00') || box(label).height<9)errors.push("bad reading "+label.textContent);
  }
  if(!$('keeping').hidden && !active($('clear')))errors.push('missing reset');
  if(innerWidth>=1100 && box(document.querySelector('.chat')).width<innerWidth*.52)errors.push('conversation width');
  if(innerWidth<700 && active($('brain')) && box($('scan')).height>innerHeight*.315)errors.push('brain height');
  if(document.documentElement.scrollWidth>innerWidth||box($('send')).bottom>innerHeight+1)errors.push('viewport');
  if(box($('log')).height<35)errors.push('chat height '+box($('log')).height);
  return errors;
}"""
STRESS = """() => {
  const token='W'.repeat(90)+'漢字', read=[255,0,200,50,250,12,140];
  const state={own:read,version:$('mind-version').dataset.loaded,public:true,words:999999999,known:1234567,turns:123456789,understood:4000,outlook:.5};
  const used={took:12345.67,processor:567.8,cores:8,memory:12345678901234,all_memory:123456789012340,graphics:false};
  const drafts=Array.from({length:24},(_,i)=>({text:i===0?'A small detail can make a real difference.':token+' '+i,worth:i===0?123456.25:-i*12345.75,reading:read,predicted:read,contributions:{answers:0.03,steers:-.025}}));
  const recalled=Array.from({length:9},(_,i)=>({word:i?'word'+i:token,via:'topic',strength:1/(i+1)}));
  const reply={heard:read,own:read,wanted:read,speaker:read,drafts,said:drafts[0],recalled,minded:[{word:token}]};
  $('log').replaceChildren();
  const mine=bubble('you','Alexandra','What do you think about the color of this new motorcycle?');
  play(mine,reply,state,[],used,null,[],true,123456789);showUsed(used);
  $('idea').textContent='A winding path beneath the trees and '+token;
  $('path').textContent='winding → '+token+' → trees';
  $('idle').textContent='999,999,999 paths · 1,234,567 possible links';
  $('score-compare').querySelector('details').open=true;
  inspect('memory');
}"""
def main():
    problems=[]
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        weights=Path(tmp)/"scratch.words"
        shutil.copyfile(sys.argv[1],weights)
        (Path(tmp)/"rate").mkdir()
        (Path(tmp)/"chats").mkdir()
        with launch(weights,Path(tmp)/"chats",Path(tmp)/"rate") as url:
            browser=pw.chromium.launch()
            page=browser.new_page(viewport=dict(width=1280,height=820))
            page.on("pageerror",lambda e:problems.append(str(e)))
            page.route("**/reflection",lambda r:r.fulfill(json={}))
            page.goto(url)
            page.wait_for_selector("#stats b")
            page.evaluate("refresh=()=>{}; reflection=()=>{}; $('idle').textContent='496 paths · 15 possible links'; $('clock').textContent='Between turns'")
            for mode in ['empty','large','web','expanded']:
                if mode=='large':
                    page.evaluate(STRESS)
                if mode=='web':
                    page.locator('#links').click()
                    page.locator('#network .node[aria-label^="WWWW"]').press("Enter")
                    assert "W"*90 in page.locator("#web-evidence summary").inner_text()
                if mode=='expanded':
                    page.locator('#web-expand').click()
                for w,h in SIZES:
                    page.set_viewport_size(dict(width=w,height=h))
                    page.evaluate("new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done(true))))")
                    issues=page.evaluate(CHECK)
                    if issues:problems.append((mode,w,issues[:5]))
                    if len(sys.argv)>2 and w in (320,390,700,844,1100,1280,1920):
                        page.screenshot(path=f'{sys.argv[2]}{mode}{w}.png')
                print(mode,len(SIZES),len(problems),'issues so far',flush=True)
            page.keyboard.press("Escape")
            page.locator("#anatomy").click()
            page.set_viewport_size(dict(width=320,height=568))
            page.locator("#clear").click()
            page.wait_for_selector(".hello")
            assert not page.locator("#keeping").is_visible()
            browser.close()
    assert not problems,problems
    print("PASS",4*len(SIZES),"layouts")

if __name__=="__main__":
    main()
