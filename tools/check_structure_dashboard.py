"""Check the public development evidence and the citation at a range of widths."""
from pathlib import Path
import os
import tempfile

from playwright.sync_api import sync_playwright
from check_thoughts import launch

def check(url):
    doi = 'https://doi.org/10.1080/00029890.1958.11989160'
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        for width in [320, 360, 390, 580, 768, 1024, 1280, 1920]:
            page = browser.new_page(viewport={'width':width, 'height':850})
            errors = []
            page.on('pageerror', lambda exc: errors.append(str(exc)))
            for target in ['/tests#structure', '/changes#lab']:
                page.goto(url + target)
                if target.startswith('/tests'):
                    page.locator('#structure').wait_for()
                    for anchor, figures in (("role-school", ("12 of 12", "0 of 12", "2 sightings")),
                                            ("role-swaps", ("832 of 1,152", "896 of 1,152", "36 of 48"))):
                        page.locator(f'a[href="#{anchor}"]').first.click()
                        panel = page.locator(f"#{anchor} + p + .checks")
                        assert all(value in panel.inner_text() for value in figures)
                        detail = page.locator(f"#{anchor} + p + .checks + details")
                        detail.locator("summary").click()
                        assert detail.locator("p").first.is_visible()
                        assert detail.locator("a").count() == 1
                        detail.locator("summary").click()
                    page.get_by_text('Did Clanker use the new reading?').click()
                    assert '18 of 36' in page.locator('#tests').inner_text()
                    assert "shared 59 routes" in page.locator("#idle-sample ~ details").first.text_content()
                    assert "3 of 42" in page.locator("#tests").inner_text()
                    evidence = page.locator('#perspective + p + .checks').inner_text()
                    assert all(s in evidence for s in ['103 → 164','41 of 44','328 of 328','0 of 72'])
                    page.locator('#perspective').evaluate('el=>el.scrollIntoView()')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.screenshot(path=f'perspective{width}.png')
                    page.get_by_text('What counted as a match?').click()
                    page.get_by_text("Why did the other answers fail?").click()
                    page.get_by_text("What happened with unfamiliar wording?").click()
                    assert "0 → 24" in page.locator("#speaker-source + p + .checks").inner_text()
                    assert "falsely attributed 40" in page.locator("#tests").inner_text()
                    assert '32 recorded starts' in page.locator('#tests').inner_text()
                    page.get_by_text('Why are two labels disputed?').click()
                    for section, label, count in [
                        ('idle-sample', 'Does variety mean better writing?', '911 → 982'),
                        ('idle-length', 'How did unrelated routes compare?', '447 of 658'),
                        ('idle-exposure', 'Do opening words count?', '368 and 435'),
                        ('journal-trial', 'What stayed private in this test?', '318 of 318'),
                        ('route-isolation', 'How did we separate search from wording?', '9,599'),
                        ('ordinary-reports', 'Why can a good lookup still give a bad reply?', '132 histories'),
                        ('event-return', 'How do we know the memory survived?', '12 reports'),
                        ('source-status', 'What counted as a disputed report?', '56 questions'),
                        ('action-forms', 'How did one spelling help another?', '39 of 120'),
                        ('participants', 'Where can the right person get lost?', '16 events'),
                        ('event-transfer', 'Why count all three together?', '0 → 7 of 24'),
                        ('name-transfer', 'Does it know who did what?', '0 → 7 of 24'),
                        ('score-replay', 'How did we replay the decision?', '22 of 24'),
                        ('new-meanings', 'Where did the meaning get lost?', '0 of 954'),
                        ('operand-order', 'How new were those combinations?', '0 of 128'),
                        ('topic-carry', 'Did the right answer ever reach the scorer?', '25 of 88'),
                        ('answered', 'Does tracking an answer stop repetition?', 'How are you?'),
                        ('question-search', 'Why did the questions sound alike?', '16 of 16'),
                        ('packing', 'Did Clanker ask about the missing information?', '32 → 0'),
                        ('choice-needs', 'Why did the right option lose?', '64 requests'),
                        ('choice-votes', 'Why did a question beat an answer?', '6 → 5'),
                        ('question-scope', 'Did Clanker need to learn the name first?', '4 → 49'),
                        ('name-articles', 'Which words did we check?', '147 → 0'),
                        ('lesson-restart', 'What was left in the school file?', '24 of 30'),
                        ('attribute-scope', 'Which detail did the visitor correct?', '9 → 12'),
                        ('attribute-school', 'What happened when the wording changed?', '0 → 36'),
                        ('word-roles', 'How did the earlier turn help?', '1 of 180'),
                        ('search-depth', 'Where did the longer replies go?', '1 of 48'),
                        ('self-source', 'What replaced the blocked claims?', '7 of 24'),
                        ('profile-recall', 'What happened to the speaker’s name?', '1,728'),
                        ('choice-review', 'What did the three reviews teach?', '0 of 64'),
                        ('choice-recall', 'Does a mention count as a choice?', '0 of 3,219'),
                        ('predicate-transfer', 'What changed when we tested the words separately?', '80 of 168'),
                        ('event-permission', 'Why did the earlier tests look better?', '22 of 24'),
                        ('event-recall', 'What if we ignore the event?', '1 of 24'),
                        ('pending-inquiry', 'How did the tracker handle later turns?', '6 → 2'),
                        ('voice-boundaries', 'Why count the actual replies?', '5 → 4'),
                        ('withdrawals', 'What went wrong on new conversations?', '9 of 23'),
                        ('question-forms', 'What did the lessons change?', '0 → 12'),
                        ('recall-gaps', 'Where did those replies come from?', '39 of 39'),
                        ('recall-transfer', 'Which results were new?', '10 → 11'),
                        ('source-swaps', 'Where did the reader go wrong?', '60 of 120'),
                    ]:
                        page.get_by_text(label).click()
                        assert count in page.locator(f'#{section} + p + .checks').inner_text()
                        page.locator(f'#{section}').evaluate('el=>el.scrollIntoView()')
                        if width in [390,1280] and os.environ.get('CAPTURE'):
                            page.screenshot(path=f'{section}{width}.png')
                    for idx,expected in enumerate([("Open","Unasked"),("Open","Open"),("Open","Answered"),("Answered","Answered")]):
                        page.select_option("#answered-step",index=idx)
                        assert page.locator("#answered-parts small").all_text_contents()==[["Greeting","Check-in"],["Greeting","Reciprocal question"],["State","Contrast","Reminder"],["State","Acknowledgment"]][idx]
                        assert tuple(page.inner_text("#answered-"+k) for k in ("mind","user"))==expected
                        assert page.locator('#answered-lab').evaluate('el=>[el,...el.querySelectorAll("div,p,label")].every(e=>e.scrollWidth<=e.clientWidth+1)')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.select_option('#answered-step',index=2)
                        page.locator('#answered-lab').screenshot(path=f'answeredlab{width}.png')
                    for bank,rows in enumerate([[['New supplies', 16, 2, 16], ['Missing supplies', 16, 4, 16], ['Missing requirements', 16, 2, 16], ['Conflicting reports', 16, 0, 16], ['Container concern', 12, 4, 10], ['Concern and request', 12, 4, 10]], [['New supplies', 16, 4, 16], ['Missing supplies', 16, 4, 16], ['Missing requirements', 16, 2, 16], ['Conflicting reports', 16, 0, 16], ['Container concern', 12, 4, 10], ['Concern and request', 12, 4, 10]]]):
                        page.select_option('#ask-bank',index=bank)
                        for idx,(name,total,old,current) in enumerate(rows):
                            page.select_option('#ask-test',index=idx)
                            assert page.inner_text('#ask-first')==f'{old} of {total}'
                            assert page.inner_text('#ask-next')==f'{current} of {total}'
                            assert page.locator('#ask-lab').evaluate('el=>[el,...el.querySelectorAll("div,p,label")].every(e=>e.scrollWidth<=e.clientWidth+1)')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.select_option('#ask-test',index=0)
                        page.locator('#ask-lab').screenshot(path=f'asklab{width}.png')
                    for bank,rows in enumerate([[[8, 0, 0, 0, 0], [8, 8, 8, 8, 8], [8, 8, 8, 8, 8], [8, 0, 0, 0, 0], [8, 8, 8, 8, 8], [8, 0, 0, 0, 0], [8, 0, 0, 0, 0], [8, 0, 0, 0, 0], [8, 0, 0, 0, 0], [8, 0, 0, 0, 0]], [[8, 0, 0, 0, 0], [8, 8, 8, 6, 6], [8, 8, 8, 8, 8], [8, 0, 0, 0, 0], [8, 8, 8, 4, 4], [8, 0, 0, 0, 0], [8, 0, 0, 0, 0], [8, 0, 0, 0, 0], [8, 0, 0, 0, 0], [8, 0, 0, 0, 0]]]):
                        page.select_option('#packing-bank',index=bank)
                        for idx,(total,proof,pool,win,named) in enumerate(rows):
                            page.select_option('#packing-step',index=idx)
                            for name,num in [('proof',proof),('pool',pool),('win',win)]:
                                assert page.inner_text('#packing-'+name)==f'{num} of {total}'
                            if not proof:
                                assert f'{named} of {total} replies' in page.inner_text('#packing-note')
                            assert page.locator('#packing-lab').evaluate('el=>[el,...el.querySelectorAll("div,p,label")].every(e=>e.scrollWidth<=e.clientWidth+1)')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.select_option('#packing-step',index=1)
                        page.locator('#packing-lab').screenshot(path=f'packinglab{width}.png')
                    for j,(total,pair,proof,said,controls,wrong,mentions) in enumerate([(64, 32, 0, 0, 128, 0, 0), (64, 64, 64, 50, 128, 0, 0), (13, 11, 6, 6, 11, 3, 3), (13, 11, 7, 7, 11, 0, 0), (13, 11, 9, 8, 11, 0, 0), (8, 8, 0, 0, 8, 0, 0), (8, 8, 8, 7, 8, 0, 0), (64, 0, 0, 0, 96, 0, 0), (64, 64, 64, 60, 96, 0, 0), (15, 6, 6, 6, 9, 0, 0), (15, 15, 15, 15, 9, 0, 0), (12, 12, 12, 10, 12, 0, 0), (64, 32, 0, 0, 128, 0, 30), (64, 64, 64, 54, 128, 0, 30), (13, 11, 6, 6, 11, 3, 6), (13, 11, 7, 7, 11, 0, 4), (13, 11, 9, 9, 11, 0, 4), (8, 8, 0, 0, 8, 0, 0), (8, 8, 8, 6, 8, 0, 0), (64, 0, 0, 0, 96, 0, 0), (64, 64, 64, 58, 96, 0, 0), (15, 6, 6, 6, 9, 0, 0), (15, 15, 15, 15, 9, 0, 0), (12, 12, 12, 9, 12, 0, 0)]):
                        page.select_option('#needs-bank',index=j//12)
                        page.select_option('#needs-run',index=j%12)
                        for key,num in [('pair',pair),('proof',proof),('said',said)]:
                            assert page.inner_text('#needs-'+key)==f"{num} of {total}"
                        assert sum(int(s.split()[0]) for s in page.locator('#needs-rows td').all_text_contents())==said
                        note=page.inner_text('#needs-controls')
                        assert f"Across {controls} controls" in note and f"unsupported option {wrong} times" in note and f"mentioned an option {mentions} times" in note
                        assert page.locator('#needs-lab').evaluate('el=>[el,...el.querySelectorAll("div,p,th")].every(e=>e.scrollWidth<=e.clientWidth+1)')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.evaluate('location.hash="art-projects"')
                        page.wait_for_function('document.querySelector("#needs-run").selectedIndex===8')
                        page.locator('#needs-lab').screenshot(path=f'needs{width}.png')
                    for stage in [0,1]:
                        for step in [0,1,2]:
                            page.select_option('#ordinary-set',index=12+step*2+stage)
                            assert ('144','108','96')[step] in page.inner_text('#ordinary-explain')
                    page.select_option('#ordinary-set',index=18)
                    assert '24 new histories' in page.inner_text('#ordinary-explain')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.locator('#ordinary-lab').screenshot(path=f'chapel{width}.png')
                    for j,(total,found,said,controls,wrong) in enumerate([(72, 72, 70, 60, 0), (22, 6, 6, 8, 0), (60, 60, 60, 48, 0), (22, 11, 11, 8, 0), (24, 21, 21, 18, 0), (12, 8, 8, 12, 4), (12, 11, 11, 12, 0), (36, 24, 24, 24, 12), (36, 36, 36, 24, 0), (36, 0, 0, 84, 0), (36, 36, 35, 84, 0), (18, 12, 12, 6, 0), (60, 0, 0, 84, 0), (60, 60, 60, 84, 0), (36, 0, 0, 72, 0), (36, 36, 36, 72, 0), (24, 0, 0, 72, 0), (24, 20, 20, 72, 0), (15, 9, 9, 9, 0), (72, 72, 69, 60, 0), (22, 6, 6, 8, 0), (60, 60, 56, 48, 0), (22, 11, 11, 8, 0), (24, 21, 20, 18, 0), (12, 8, 7, 12, 4), (12, 11, 10, 12, 0), (36, 24, 24, 24, 12), (36, 36, 36, 24, 0), (36, 0, 0, 84, 0), (36, 36, 35, 84, 0), (18, 12, 12, 6, 0), (60, 0, 0, 84, 0), (60, 60, 60, 84, 0), (36, 0, 0, 72, 0), (36, 36, 36, 72, 0), (24, 0, 0, 72, 0), (24, 20, 20, 72, 0), (15, 9, 9, 9, 0)]):
                        page.select_option('#ordinary-bank',index=j//19)
                        page.select_option('#ordinary-set',index=j%19)
                        assert page.inner_text('#ordinary-source')==f"{found} of {total}"
                        assert page.inner_text('#ordinary-said')==f"{said} of {total}"
                        assert f"On {controls} separate" in page.inner_text('#ordinary-control')
                        assert f"person {wrong} times" in page.inner_text('#ordinary-control')
                        assert sum(int(s.split()[0]) for s in page.locator('#ordinary-rows td').all_text_contents())==said
                        assert page.locator('#ordinary-lab').evaluate('el=>[el,...el.querySelectorAll("div,p,th")].every(e=>e.scrollWidth<=e.clientWidth+1)')
                    for i,counts in enumerate([(12, 12, 12), (0, 11, 11), (12, 10, 12), (12, 12, 12)]):
                        page.select_option('#return-path',index=i)
                        assert page.locator('#return-lab b').all_text_contents()==[f"{v} of 12" for v in counts]
                        assert page.locator('.return-row').evaluate_all("rows=>rows.map(r=>r.querySelectorAll('.met').length)")==list(counts)
                        assert page.locator('#return-lab').evaluate('el=>[el,...el.querySelectorAll("div,p")].every(e=>e.scrollWidth<=e.clientWidth+1)')
                    page.select_option('#return-path',index=1)
                    assert page.locator("#action-revisions b").all_text_contents() == ['33 → 48', '39 → 48', '0 of 16', '0 of 16']
                    for i,(old,new,blocked,retain,shifted) in enumerate([[12, 0, 12, 8, 4], [4, 0, 12, 7, 0], [12, 2, 10, 8, 4], [3, 0, 10, 6, 0]]):
                        page.select_option('#status-set',index=i//2)
                        page.select_option('#status-route',index=i%2)
                        assert page.inner_text('#status-mistakes')==f"{old} → {new} of 12"
                        assert page.inner_text('#status-held')==f"{blocked} of 12"
                        assert page.inner_text('#status-retain')==f"{retain} of 8"
                        assert f"{shifted} of 4 replies" in page.inner_text('#status-shift')
                        for key,value in [('old',old),('now',new)]:
                            width_pct=page.locator('#status-'+key).evaluate('el=>parseFloat(el.style.width)')
                            assert abs(width_pct-100*value/12)<0.001
                        assert page.locator('#status-lab').evaluate('el=>[el,...el.querySelectorAll("div,select,strong,p")].every(e=>e.scrollWidth<=e.clientWidth+1)')
                    page.select_option('#status-route',index=0)
                    action_rows = page.evaluate("""() => {
                        const el = id => document.getElementById("action-" + id);
                        const results = [];
                        function choose(key,i) {
                            el(key).selectedIndex=i;
                            el(key).dispatchEvent(new Event("change"));
                        }
                        for (let copy=0;copy<2;copy++){
                            choose("copy",copy);
                            for (let v=0;v<5;v++){
                                choose("verb",v);
                                const values = [...el("path").children].map(row => {
                                    const number = Number(row.lastElementChild.textContent);
                                    const width = parseFloat(row.querySelector("i").style.width);
                                    if(Math.abs(number-width*0.1)>.0051)throw Error("bar scale");
                                    return number;
                                });
                                if (values.length!==4)throw Error("missing forms");
                                if (el("path").children[1].firstElementChild.textContent!==el("verb").value)throw Error("wrong verb");
                                results.push([values[1],el("origin").textContent,parseInt(el("old").textContent),parseInt(el("new").textContent)]);
                                for (const node of el("lab").querySelectorAll("div,select,strong,p,span")){
                                    if(node.scrollWidth>node.clientWidth+1) throw Error("verb overflow");
                                }
                            }
                        }
                        choose("copy",0);
                        choose("verb",0);
                        return results;
                    }""")
                    assert action_rows == [[0.0, 'Combined evidence from 2 related forms gave “greeted” a score of 5.50.', 26, 39], [0.0, 'Combined evidence from 1 related form gave “praised” a score of 4.71.', 26, 39], [0.0, 'Combined evidence from 2 related forms gave “escorted” a score of 4.11.', 26, 39], [0.0, 'Combined evidence from 3 related forms gave “comforted” a score of 6.43.', 26, 39], [0.0, 'Combined evidence from 2 related forms gave “reassured” a score of 5.75.', 26, 39], [0.0, 'Combined evidence from 2 related forms gave “greeted” a score of 5.97.', 30, 39], [9.86, 'Kept the original score of 9.86.', 30, 39], [0.0, 'Combined evidence from 2 related forms gave “escorted” a score of 5.12.', 30, 39], [6.4, 'Kept the original score of 6.40.', 30, 39], [0.0, 'Combined evidence from 3 related forms gave “reassured” a score of 6.36.', 30, 39]], action_rows
                    participant_rows = page.evaluate("""() => {
                        const get = id => document.getElementById("participant-" + id);
                        const visits = [];
                        function choose(field,index) {
                            get(field).selectedIndex=index;
                            get(field).dispatchEvent(new Event("change"));
                        }
                        for (let i=0; i<2; i++) {
                            choose("bank",i);
                            for (let j=0; j<3; j++) {
                                choose("mode",j);
                                const blocks = get("stages").querySelectorAll("strong");
                                if (blocks.length!==6) throw Error("missing participant stage");
                                const counts = [...blocks].map(el=>parseInt(el.textContent));
                                for (let k=0;k<6;k++) {
                                    const bar = blocks[k].previousElementSibling.firstElementChild;
                                    if(parseFloat(bar.style.width)!==counts[k]*100/16) throw Error("bar scale");
                                }
                                visits.push([parseInt(get("pass").textContent),parseInt(get("wrong").textContent),...counts]);
                                for(const el of get("lab").querySelectorAll("div,select,strong,p")) {
                                    if(el.scrollWidth>el.clientWidth+1) throw Error("role overflow");
                                }
                            }
                        }
                        choose("mode",2);
                        choose("bank",0);
                        return visits;
                    }""")
                    assert participant_rows == [[0, 0, 0, 0, 0, 0, 0, 0], [0, 0, 5, 4, 5, 4, 0, 0], [1, 0, 5, 4, 5, 4, 2, 2], [0, 0, 0, 0, 0, 0, 0, 0], [0, 0, 5, 4, 5, 4, 0, 0], [2, 0, 5, 4, 5, 4, 2, 2]], participant_rows
                    event_results = page.evaluate("""() => {
                        const field = id => document.getElementById("event-" + id);
                        const totals = [[0,0,0],[0,0,0]];
                        const questions = new Set(), lessons = new Set();
                        const select = (key, i) => {
                            field(key).selectedIndex=i;
                            field(key).dispatchEvent(new Event("change"));
                        };
                        for (let n=0; n<field("name").length; n++) {
                            select("name", n);
                            lessons.add(field("example").textContent);
                            for (let k=0; k<3; k++) {
                                select("kind", k);
                                const q=field("query").textContent;
                                if (!q.endsWith("?")) throw Error("incomplete event question");
                                questions.add(q);
                                ["before","after"].forEach((key,j)=>{
                                    const outcome=field(key).textContent;
                                    if(outcome===field("name").value) totals[j][k]++;
                                    else if(outcome!=="Absent") throw Error("unexpected label");
                                });
                                for (const el of field("lab").querySelectorAll("div,p,select,b")) {
                                    if(el.scrollWidth>el.clientWidth+1) throw Error("event overflow");
                                }
                            }
                        }
                        select("name",0);
                        select("kind",1);
                        return [lessons.size,questions.size,totals];
                    }""")
                    assert event_results == [24,72,[[7,7,5],[7,0,0]]], event_results
                    matrix = page.evaluate("""() => {
                        const a = document.querySelector('#drop-first');
                        const b = document.querySelector('#drop-second');
                        const results = {};
                        const set = (el, value) => {
                            el.value = value;
                            el.dispatchEvent(new Event('change'));
                        };
                        for (const x of a.options) {
                            set(a, x.value);
                            for (const y of b.options) {
                                if (y.disabled !== (x.value===y.value)) throw Error('duplicate');
                                if (y.disabled) continue;
                                set(b, y.value);
                                const key = [x.value,y.value].filter(Boolean).sort().join('+');
                                const group = document.querySelector('#replay-counts');
                                const text = group.innerText;
                                if (results[key] && text!==results[key]) throw Error('order');
                                if (group.scrollWidth>group.clientWidth+1) throw Error('overflow');
                                const cells = [...group.querySelectorAll('strong')];
                                if (cells.length!==2) throw Error('missing copy');
                                for (const cell of cells) {
                                    const [changed, recovered] = cell.innerText.match(/[0-9]+/g).map(Number);
                                    if (!(changed<=72 && recovered<=changed)) throw Error('counts');
                                }
                                results[key] = text;
                            }
                        }
                        set(a,'holds');
                        set(b,'agrees');
                        return results;
                    }""")
                    assert len(matrix)==105
                    assert '62 changed · 9 recovered' in matrix['agrees+holds']
                    assert '51 changed · 2 recovered' in matrix['agrees+holds']
                    assert '33 changed · 1 recovered' in matrix['holds']
                    page.get_by_text('Did longer prompts or repeated words change the result?').click()
                    assert '256 invented corrections' in page.locator('#tests').inner_text()
                    page.locator('#speaker-source').evaluate('el=>el.scrollIntoView()')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.screenshot(path=f'source{width}.png')
                    audit = page.locator('#reports + p + .checks').inner_text()
                    assert '4 → 28 of 96' in audit and '1 → 14 of 48' in audit
                    assert audit.count('34 of 96') == 2
                    assert '192 unrelated' in page.locator('#tests').inner_text()
                    page.locator('#reports').evaluate('el=>el.scrollIntoView()')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.screenshot(path=f'reports{width}.png')
                    page.get_by_text("Does lowering the recall threshold help?").click()
                    assert "2,647 probes" in page.locator("#tests").inner_text()
                    assert "223 links" in page.locator("#book-gates + p + .checks").inner_text()
                    assert "2,272" in page.locator("#inquiry-search + p + .checks").inner_text()
                    page.get_by_text("Did the steadier search improve the wording?").click()
                    assert "7,127" in page.locator("#idle-sampling + p + .checks").inner_text()
                    assert "6,635" in page.locator("#idle-sampling + p + .checks").inner_text()
                    assert "66 of 2,656" in page.locator("#tests").inner_text()
                    page.locator('#idle-sampling').evaluate('el=>el.scrollIntoView()')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.screenshot(path=f'sampling{width}.png')
                    focus = page.locator("#idle-focus + p + .checks").inner_text()
                    assert "1,730 of 1,744" in focus and "1 of 1,744" in focus
                    page.get_by_text('Can a thought reinforce itself?').click()
                    assert '8,599 of 9,508' in page.locator('#idle-restart + p + .checks').inner_text()
                    page.get_by_text('Can Clanker pick up the same train of thought?').click()
                    assert 'all 9,600 steps matched' in page.locator('#tests').inner_text()
                    assert '348-case' in page.locator('#tests').inner_text()
                    page.get_by_text('What changes when someone chats?').click()
                    words = page.locator('#word-audit + p + .checks').inner_text()
                    assert all(n in words for n in ['1,051','16,668','40,780','11,318'])
                    page.get_by_text('Why did repetition matter?').click()
                    school = page.locator('#school + p + .checks').inner_text()
                    assert '80 of 96' in school and school.count('28 of 96') == 3
                    assert '2,688 constructed histories' in page.locator('#tests').inner_text()
                    page.locator('#school').evaluate('el=>el.scrollIntoView()')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.screenshot(path=f'school{width}.png')
                    page.get_by_text('Why test the answers separately?').click()
                    assert '72 of 112' in page.locator('#tests').inner_text()
                    evidence = page.locator('#uncertainty + .checks').inner_text()
                    assert all(s in evidence for s in ['84 of 96','42 of 48 pairs','12 misses','0 of 36'])
                    page.locator('#uncertainty').evaluate('el=>el.scrollIntoView()')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.screenshot(path=f'uncertainty{width}.png')
                    page.get_by_text('How a sentence becomes an equation').click()
                    assert 'Joachim Lambek' in page.locator('#tests').inner_text()
                    assert '120,444' in page.locator('#book-screen + p').inner_text()
                    assert '0 of 228' in page.locator('#context-lab + .checks').inner_text()
                    page.get_by_text('Why did the right person lose?').click()
                    assert '3.30 points' in page.locator('#tests').inner_text()
                    assert '330' in page.locator('#overlap + .checks').inner_text()
                    page.locator('#structure').evaluate('el=>el.scrollIntoView()')
                    if width in [390,1280] and os.environ.get('CAPTURE'):
                        page.screenshot(path=f'structure{width}.png')
                else:
                    for section in ('topic-carry', 'answered', 'question-search', 'packing', 'art-projects', 'choice-needs', 'chapel-questions', 'short-questions', 'which-pilot', 'ordinary-reports', 'event-return', 'source-status', 'action-forms', 'participants', 'event-transfer', 'name-transfer', 'score-replay', 'new-meanings', 'operand-order', 'choice-votes', 'question-scope', 'idle-sample', 'idle-length', 'idle-exposure', 'journal-trial', 'route-isolation', 'lesson-restart', 'attribute-scope', 'attribute-school', 'word-roles', 'search-depth', 'self-source', 'profile-recall', 'choice-review', 'choice-recall', 'predicate-transfer', 'event-permission', 'event-recall', 'pending-inquiry', 'voice-boundaries', 'withdrawals', 'question-forms', 'recall-gaps', 'recall-transfer', 'source-swaps'):
                        assert page.locator(f'#lab a[href="/tests#{section}"]').count() == 1
                    assert page.locator('#lab a[href="/tests#school"]').count() == 1
                    assert page.locator('#lab a[href="/tests#reports"]').count() == 1
                    assert page.locator('#lab a[href="/tests#perspective"]').count() == 1
                    assert page.locator('#lab a[href="/tests#uncertainty"]').count() == 1
                    assert page.locator('#lab a[href="/tests#structure"]').count() == 1
                    assert '__MIND_BUILD__' not in page.inner_text('#running-version')
                citations = page.locator(f'a[href="{doi}"]').all()
                assert len(citations) == (2 if target.startswith('/tests') else 1)
                assert all(link.is_visible() for link in citations)
                assert page.evaluate('document.documentElement.scrollWidth <= innerWidth'), width
                assert not page.evaluate("""() => [...document.querySelectorAll('.checks div,.entry,.bar,main,summary')].some(el=>el.scrollWidth>el.clientWidth+1)"""), width
                assert not errors, errors
            page.close()
        browser.close()
        print('16 views passed with links, mobile widths, citation and evidence')

if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp, launch(Path(tmp)/'blank.words') as url:
        check(url)
