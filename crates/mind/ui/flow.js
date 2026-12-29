// Render only observations from this turn and the existing public worker.
// Neither the editor nor a rendered trace can call the learner.
const Factory=(()=>{
  const pad=$("f-pad"), plane=$("f-plane"), pipes=$("f-pipes"), nodes=$("f-nodes"), host=$("factory");
  const key="clanker-circuit-1", W=178,H=84;
  const repo="https://github.com/deucebucket/clanker-mind/";
  const blocks=[
    ["read",0,0,"Read turn","blue","M4 4h24v17H14l-7 6v-6H4z M9 10h14M9 15h9",
      "The engine reads the full message. The server also tags roles and checks the sentence boundary before this trace begins.","Retain each sentence’s roles and punctuation alongside the combined reading.",56],
    ["state",1,0,"State","lilac","M2 16h6l4-11 6 22 4-11h8",
      "Estimate the speaker’s state, learn from a witnessed previous reply when possible, and read how this message lands on Clanker. Resting mood and outlook influence its response.","Distinguish a person’s state from Clanker’s own feeling about them.",79],
    ["topic",2,0,"Context","blue","M3 8l13-6 13 6-13 6z M3 15l13 6 13-6 M3 22l13 6 13-6",
      "Update the fading subject and shared topic links. The last eight readings and the conversation mean are available for inspection. The mean tints the web display.","Check whether a late request survives an unrelated opening and a topic change.",65],
    ["recall",2,1,"Word web","teal","M6 6l20 4-10 17z M6 6l10 9 10-5 M16 15v12 M3 3h6v6H3z M23 7h6v6h-6z M13 24h6v6h-6z",
      "Search personal and shared links. Each tie competes on strength, grammatical role, person and predicted emotional effect. The strongest path per word survives. Up to 12 words go forward.","Check which words reach the drafts. The strongest single link can hide converging evidence.",57],
    ["facts",1,1,"Fact lookup","gold","M6 4h20v24H6z M11 10h10 M11 16h6 M14 22l3 3 6-8",
      "Solve for a desired reading and look for an answer in known facts or actions. A direct match bypasses the learned voice. The dashed pipe is this shortcut.","Resolve ambiguity in who did what, and ask about missing evidence.",68],
    ["draft",0,1,"Compose","teal","M4 7h14M4 14h9M4 21h5 M11 27l3-8L26 7l4 4-12 12z",
      "Learned word transitions, associations and the previous reply guide a search for up to 24 candidate replies. Each candidate is read and weighed as a whole here.","A recalled word can disappear before a single usable answer is drafted. Compare coverage on Tests.",62],
    ["score",0,2,"Choose","gold","M4 27h24M7 23V13h4v10M14 23V5h4v18M21 23v-7h4v7",
      "Apply recent repetition and choose the highest total over 14 contributions. When a fact fills the answer, there is only one candidate. Build lets you compare another choice locally.","Check whether a relevant answer loses to filler, or was missing altogether.",29],
    ["learn",1,2,"Memory","teal","M4 8C4 1 28 1 28 8S4 15 4 8V24C4 31 28 31 28 24V8 M4 16c0 7 24 7 24 0",
      "After selection the incoming turn updates word weights, associations and person-specific evidence. The server excludes chat from sentence-order training. Changes go to .fresh and .mind.","Test whether corrections change future choices across a restart.",26],
    ["reply",2,2,"Reply","blue","M3 15L29 3l-9 26-6-10z M14 19L29 3",
      "Return the selected reply, alternatives and measurements. The owner archive is separate from learned weights. This panel uses the current browser’s response only.","A reply may be grammatical yet miss the question. Track both independently.",1],
    ["idle",0,3,"Idle paths","lilac","M26 22A13 13 0 0 1 10 3 13 13 0 1 0 26 22z M22 5v10M17 10h10",
      "When chat is quiet, explore two-link paths in settled topic weights. A dream changes the search. People interrupt idle work.","Test whether complete thoughts and later corrections improve decisions. No dream weights are live.",76],
    ["journal",1,3,"Thoughts","lilac","M6 4h21v24H6z M3 10h6M3 16h6M3 22h6 M13 11h10 M13 16h8 M13 21h9",
      "The public journal can display generated fragments and numerical decision reviews. It is output only. No pipe from it enters training.","Measure fragment quality, separate evidence from inference and control log growth.",66],
    ["review",2,3,"Review","gold","M4 12A12 12 0 1 1 5 22 M4 4v8h8 M16 8v9l6 3",
      "After a later observation, the background worker can compare the original prediction and alternatives. It cannot know how an unsent reply would have landed.","Test independently confirmed corrections before changing any weights. Owner votes are stored separately.",4]
  ];
  const live=blocks.map(([id,c,r,title,tone,icon,detail,gap,issue])=>({id,x:20+c*224,y:18+r*118,title,tone,icon,detail,gap,issue}));
  const routes=[["read","state"],["state","topic"],["topic","recall"],["recall","facts"],["facts","draft"],["draft","score"],["facts","score"],["score","learn"],["learn","reply"],["idle","journal"],["review","journal"]];
  const data=id=>live.find(n=>n.id===id);
  const byId=id=>nodes.querySelector('[data-node="'+id+'"]');
  const make=(tag,cls,text)=>el(tag,cls,text);
  let graph=Circuit.initial(),undo=[], editing=false, large=false, selection="read",selected="",pending="",last=null,sample=null,watch=null,phase="",failed=false;
  let z=1,ox=0,oy=0, layoutAuto=true,drag=null,swallow=false, result=null;
  let unavailable=false;
  try{const saved=localStorage.getItem(key);if(saved)graph=Circuit.validate(JSON.parse(saved))}catch{unavailable=true}
  const notice=msg=>$("f-notice").textContent=msg;
  const visible=()=>!host.hidden;
  const list=()=>editing?graph.nodes:live;
  const clamp=(x,a,b)=>Math.min(b,Math.max(a,x));
  function position(){
    plane.style.transform="translate("+ox+"px,"+oy+"px) scale("+z+")";
    pad.style.backgroundPosition=ox+"px "+oy+"px";
    $("f-fit").title="Fit to view · "+Math.round(z*100)+"%";
  }
  function fit(){
    if(!visible() || !pad.clientWidth)return;
    const items=list(), xs=items.map(n=>n.x),ys=items.map(n=>n.y);
    const x=items.length?Math.min(...xs):0,y=items.length?Math.min(...ys):0;
    const w=Math.max(0,...xs)+W-x,h=Math.max(0,...ys)+H-y;
    z=Math.min(large?1.75:1.25,pad.clientWidth/(w+44),pad.clientHeight/(h+36));
    z=Math.max(.04,z); ox=(pad.clientWidth-w*z)/2-x*z;oy=(pad.clientHeight-h*z)/2-y*z;
    layoutAuto=true; position();
  }
  function zoom(factor,x=pad.clientWidth/2,y=pad.clientHeight/2){
    const next=clamp(z*factor,.04,3);
    ox=x-(x-ox)*next/z;oy=y-(y-oy)*next/z;z=next;layoutAuto=false;position();
  }
  function pipe(a,b,branch=false){
    const dx=b.x-a.x,dy=b.y-a.y;
    let x=a.x+W,y=a.y+H/2,u=b.x,v=b.y+H/2,angle=0,d;
    if(!editing && (dx===0||branch)){
      x=a.x+W/2;y=a.y+H;u=b.x+W/2;v=b.y;angle=90;
      d=branch?'M'+x+' '+y+' v8 q0 9 -9 9 H'+(u+9)+' q-9 0 -9 9 V'+v:'M'+x+' '+y+' V'+v;
    }else{
      if(!editing&&dx<0){x=a.x;u=b.x+W;angle=180}
      const bend=editing?Math.max(45,Math.abs(dx-W)*.5):0;
      d='M'+x+' '+y+' C'+(x+bend)+' '+y+' '+(u-bend)+' '+v+' '+u+' '+v;
    }
    const g=svg("g",{"data-from":a.id,"data-to":b.id});
    for(const cls of ["conduit","bore","wire"+(branch?" branch":"")])g.append(svg("path",{class:cls,d}));
    if(!editing)g.append(svg("path",{d:"M-14 -5L-5 0 -14 5Z",fill:"#abc4c3",transform:"translate("+u+" "+v+") rotate("+angle+")"}));
    pipes.append(g);
  }
  function drawPipes(){
    pipes.replaceChildren();
    if(editing)for(const e of graph.edges)pipe(find(e.from),find(e.to));
    else for(const [a,b] of routes)pipe(data(a),data(b),a==="facts"&&b==="score");
  }
  function find(id){return graph.nodes.find(n=>n.id===id)}
  function module(n){
    const def=editing?Circuit.catalog[n.type]:n;
    const title=def.title,kind=def.kind;
    const box=make("div","module"+(editing?" editable":""));
    box.dataset.node=n.id;box.tabIndex=0;box.setAttribute("role","group");
    box.dataset.tone=editing?({source:"blue",mix:"lilac",winner:"gold"})[kind]:n.tone;
    box.style.left=n.x+"px";box.style.top=n.y+"px";
    const icon=svg("svg",{viewBox:"0 0 32 32",fill:"none",stroke:"currentColor","stroke-width":"2","stroke-linejoin":"round","stroke-linecap":"round","aria-hidden":"true"});
    icon.append(svg("path",{d:editing?data(({source:"state",mix:"topic",winner:"score"})[kind]).icon:n.icon}));
    box.append(icon,make("strong",null,title),make("small",null,editing?n.id+" · ×"+n.weight:"—"));
    box.setAttribute("aria-label",title);
    if(!editing)box.setAttribute("role","button");
    box.addEventListener("click",e=>{if(!swallow&&!e.target.closest(".socket"))pick(n.id)});
    box.addEventListener("keydown",e=>{
      if(e.target!==box)return;
      if(e.key==="Enter"||e.key===" "){e.preventDefault();pick(n.id)}
      if(editing&&e.key.startsWith("Arrow")){
        e.preventDefault();e.stopPropagation();
        const dx=Number(e.key==="ArrowRight")-Number(e.key==="ArrowLeft");
        const dy=Number(e.key==="ArrowDown")-Number(e.key==="ArrowUp");
        move(n.id,n.x+dx*10,n.y+dy*10);byId(n.id)?.focus({preventScroll:true});
      }
    });
    if(editing)for(const side of ["in","out"]){
      if(side==="in"&&kind==="source"||side==="out"&&kind==="winner")continue;
      const port=make("button","socket "+side);
      port.title=(side==="in"?"Connect to ":"Start wire from ")+n.id+" "+title;
      port.setAttribute("aria-label",port.title);
      port.onclick=e=>{e.stopPropagation();if(side==="out")arm(n.id);else wireTo(n.id)};
      box.append(port);
    }
    nodes.append(box);
  }
  function highlight(ids,edges){
    if(!visible()||editing)return;
    for(const id of ids){
      const node=byId(id);
      if(node&&!still)node.animate([{background:"#38665c",boxShadow:"0 0 0 3px #b8ffe7, 0 0 30px #65faca88",color:"#fff"},{background:"#112e34",boxShadow:"0 0 0 0 transparent"}],{duration:1200,easing:"ease-out"});
    }
    if(still)return;
    for(const line of pipes.children)if(edges.some(([a,b])=>line.dataset.from===a&&line.dataset.to===b)){
      line.querySelector(".wire").animate([{stroke:"#ecffee",strokeWidth:6},{stroke:"#75efc5",strokeWidth:3,offset:.48},{stroke:"#729093",strokeWidth:2.4}],{duration:1200});
    }
  }
  const scoreText=n=>Number.isFinite(n)?n.toFixed(3):"—";
  const metric=(v,unit)=>v==null?"—":v+" "+unit;
  const terms=text=>new Set((text||"").toLowerCase().match(/[\p{L}\p{N}’']+/gu)||[]);
  function trace(){
    const r=last?.reply, rows=last?.input?.flow||[], a=sample, d=r?.drafts||[];
    const recalled=r?.recalled||[], wordSet=new Set(d.flatMap(row=>[...terms(row.text)]));
    const hits=recalled.filter(row=>wordSet.has(row.word));
    const answer=terms(r?.said?.text),kept=hits.filter(row=>answer.has(row.word));
    const names=items=>items.map(w=>w.word).join(", ")||"none";
    const marks=coords=>coords?.join(" · ")||"—";
    const s=last?.state;
    const info={
      read:[last?metric(last.parts?.length,"tokens"):"Input","Role tags "+(last?.roles?.length??"—")+" · Boundary "+(last?.input?.boundary||"—")+" · VADUGWI "+marks(r?.heard)],
      state:[r?moodReading(r.own).label:"VADUGWI",r?moodReading(r.own).explanation+" Speaker estimate "+marks(r.speaker)+". Previous reply measured "+(last.measured?"yes":"no")+".":""],
      topic:[last?metric(last.input?.prior_turns,"prior"):"Topic links","Visible subject words · "+names(r?.minded||[])],
      recall:[r?recalled.length+" recalled":"Associations","Recalled · "+names(recalled)+". Found in at least one draft · "+names(hits)+". Found in the winner · "+names(kept)+". These are exact word matches, not evidence of correctness."],
      facts:[r?(r.filled?"Matched":"No match"):"Known facts",r?.filled?"Matched field · "+r.filled:"The learned voice was requested."],
      draft:[r?.filled?"Skipped":r?d.length+" drafts":"Word order",r?.filled?"The fact path supplied the answer.":hits.length+" of "+recalled.length+" recalled words occurred in the draft pool. "+kept.length+" reached the winner."],
      score:[r?.said?scoreText(r.said.worth):r?"No winner":"14 terms",d.length+" candidates · Selected score "+scoreText(r?.said?.worth)],
      learn:[last?"+"+last.ties_added+" links":"Weights",last?.ties_added+" new topic ties. "+s?.words?.toLocaleString()+" words in the shared store. Changes in link counts do not establish improved answers."],
      reply:[r?(r.said?"Delivered":"Silence"):"To chat",r?.said?.text||"No reply selected."],
      idle:[a&&!a.review?(a.phase==="dream"?"Dream":a.checked+" paths"):"Settled web",a&&!a.review?a.checked+" paths · "+a.inferred+" candidate links · "+(a.path||[]).join(" → "):"No recent association sample."],
      review:[a?.review?"Δ "+a.review.miss.toFixed(2):"Forecasts",a?.review?a.review.alternatives+" alternatives · prediction error "+a.review.miss.toFixed(2):"No recent review sample."],
      journal:[a?"Tick "+a.tick:"Output only",a?.review?"Numerical comparison":a?.fragment?.join(" ")||"No recent fragment."]
    };
    const route=rows.map(x=>x[0]);
    if(last)route.push("reply");
    return {info,route,rows};
  }
  function readings(){
    if(!visible()||editing)return;
    const {info,route}=trace();
    for(const n of live){
      const box=byId(n.id);if(!box)continue;
      const value=info[n.id][0];
      box.querySelector("small").textContent=value;
      box.setAttribute("aria-label",n.title+" · "+value);
      box.classList.toggle("worked",!watch&&route.includes(n.id));
      box.classList.toggle("working",n.id===phase);
      box.classList.toggle("bypassed",!watch&&n.id==="draft"&&!!last?.reply?.filled);
    }
    $("f-indicator").textContent=watch?(data(phase)?.title||"Sending…"):failed?"Turn failed":last?"Last turn":sample?.review?"Review":sample?.phase==="dream"?"Dream":"Between turns";
    if(large)details();
  }
  function details(){
    if(!large)return;
    const info=$("f-info"), title=$("f-title");
    info.replaceChildren();
    if(editing){
      title.textContent="Build a brain";
      info.append(make("p",null,"Local draft scoring · Connect an output to an input. Recalculate the last turn without changing chat or training."));
      properties();evaluate();return;
    }
    const n=data(selection);
    title.textContent=n.title;
    const t=trace(), span=t.rows.find(row=>row[0]===n.id);
    const latest=n.y>300;
    info.append(make("p",null,n.detail));
    const status=latest?"Background sample":watch?"Previous turn":failed?"Last successful turn":"Last turn";
    info.append(make("h4",null,status+(span?" · "+(span[1]/1000).toFixed(2)+" ms":"")));
    info.append(make("div","reading",latest||last?t.info[n.id][1]:"Send a message to inspect its measurements."));
    if(span)info.append(make("p",null,"Elapsed time to the next recorded stage, including any work between them."));
    info.append(make("h4",null,"Where to improve"),make("p",null,n.gap));
    const link=make("a",null,"Issue #"+n.issue);link.href=repo+"issues/"+n.issue;link.target="_blank";link.rel="noopener";
    const map=make("a",null,"Memory map");map.href=repo+"blob/main/docs/memory-map.md";map.target="_blank";map.rel="noopener";
    info.append(link," · ",map);
    if(n.id==="score"){
      const edit=make("button",null,"Compare another choice");edit.onclick=()=>mode(true);const row=make("div","f-controls");row.append(edit);info.append(row);
    }
  }
  function pick(id){
    if(editing)selected=id;else selection=id;
    if(!large)expand(true);
    for(const item of nodes.children)item.classList.toggle("picked",item.dataset.node===id);
    details();$("f-detail").scrollTop=0;
  }
  function render(){
    if(!visible())return;
    nodes.replaceChildren();for(const n of list())module(n);
    drawPipes();
    $("f-editor").hidden=!editing;
    $("f-live").setAttribute("aria-pressed",String(!editing));
    $("f-edit").setAttribute("aria-pressed",String(editing));
    if(editing){
      $("f-indicator").textContent="Local sandbox";
      byId(selected)?.classList.add("picked");details();
    }else{if(large)byId(selection)?.classList.add("picked");readings()}
    if(layoutAuto)fit();
  }
  function expand(on){
    large=on;
    $("scan").classList.toggle("f-large",large);
    $("f-expand").setAttribute("aria-pressed",String(large));
    $("f-expand").textContent=large?"Close":"Expand";
    $("f-detail").hidden=!large;
    if(!large){editing=false;pending=""}
    layoutAuto=true;render();
  }
  function mode(on){editing=on;pending="";expand(on||large);if(on&&unavailable)notice("Local storage unavailable or damaged. Export to keep edits.")}
  function hide(){
    if(!visible())return;
    drag=null;host.hidden=true;$("scan").classList.remove("flowing");$("flow").setAttribute("aria-pressed","false");expand(false);
  }
  $("flow").onclick=()=>{
    if(visible()){viewWeb(false);return}
    viewWeb(false);$("anatomy").setAttribute("aria-pressed","false");$("flow").setAttribute("aria-pressed","true");
    $("scan").classList.add("flowing");host.hidden=false;expand(false);
  };
  $("f-expand").onclick=()=>expand(!large);
  $("f-live").onclick=()=>mode(false);$("f-edit").onclick=()=>mode(true);
  $("f-fit").onclick=fit;$("f-in").onclick=()=>zoom(1.25);$("f-out").onclick=()=>zoom(.8);
  new ResizeObserver(()=>{if(visible()&&layoutAuto)fit()}).observe(pad);
  pad.onwheel=e=>{e.preventDefault();const r=pad.getBoundingClientRect();zoom(e.deltaY<0?1.12:1/1.12,e.clientX-r.left,e.clientY-r.top)};
  pad.addEventListener("wheel",e=>e.preventDefault(),{passive:false});
  document.addEventListener("keydown",e=>{
    if(!visible())return;
    if(e.key==="Escape"){
      if(pending){arm("");return}
      if(large){expand(false);$("f-expand").focus()}else viewWeb(false);
    }
    if(!pad.contains(e.target))return;
    if(e.key==="+"||e.key==="=")zoom(1.25);
    if(e.key==="-")zoom(.8);
    if(e.key.startsWith("Arrow")){
      e.preventDefault();layoutAuto=false;
      ox+=32*((e.key==="ArrowLeft")-(e.key==="ArrowRight"));
      oy+=32*((e.key==="ArrowUp")-(e.key==="ArrowDown"));position();
    }
  });
  function move(id,x,y){
    const copy=Circuit.validate(graph), m=copy.nodes.find(n=>n.id===id);
    m.x=clamp(Math.round(x),0,4096);m.y=clamp(Math.round(y),0,4096);
    layoutAuto=false;commit(copy,id);
  }
  pad.addEventListener("pointerdown",e=>{
    if(e.button!==0||e.target.closest(".socket")||drag)return;
    swallow=false;
    const id=e.target.closest(".module")?.dataset.node;
    drag={pointer:e.pointerId,x:e.clientX,y:e.clientY,ox,oy,node:editing&&id?find(id):null,dx:0,dy:0};
  });
  pad.addEventListener("pointermove",e=>{
    if(!drag||drag.pointer!==e.pointerId)return;
    const dx=e.clientX-drag.x,dy=e.clientY-drag.y;
    if(!swallow&&Math.hypot(dx,dy)<4)return;
    swallow=true;pad.setPointerCapture(e.pointerId);layoutAuto=false;
    if(!drag.node){ox=drag.ox+dx;oy=drag.oy+dy;position();return}
    const n=drag.node;drag.dx=dx/z;drag.dy=dy/z;
    const a=n.x,b=n.y;n.x=clamp(a+drag.dx,0,4096);n.y=clamp(b+drag.dy,0,4096);
    byId(n.id).style.left=n.x+"px";byId(n.id).style.top=n.y+"px";drawPipes();n.x=a;n.y=b;
  });
  const release=e=>{
    if(!drag||drag.pointer!==e.pointerId)return;
    const d=drag;drag=null;
    if(swallow&&d.node)move(d.node.id,d.node.x+d.dx,d.node.y+d.dy);
    setTimeout(()=>{swallow=false},0);
  };
  window.addEventListener("pointerup",release);window.addEventListener("pointercancel",release);
  // The graph schema permits only numeric layout, weights and known module IDs.
  function commit(next,id="",refit=false,record=true){
    try{
      const safe=Circuit.validate(next);
      if(record){undo.push(graph);if(undo.length>64)undo.shift()}
      graph=safe;pending="";selected=id;
      try{localStorage.setItem(key,JSON.stringify(graph));unavailable=false}catch{unavailable=true}
      notice(unavailable?"Storage unavailable. Export to keep edits.":"Saved in this browser.");
      if(refit)layoutAuto=true;
      render();
    }catch(e){notice(e.message)}
  }
  function arm(id){
    pending=pending===id?"":id;
    for(const port of nodes.querySelectorAll(".out"))port.classList.toggle("armed",pending===port.parentElement.dataset.node);
    notice(pending?"Wire from "+pending+" · choose an input socket. Escape cancels.":"");
  }
  function wireTo(id){
    if(!pending){notice("Choose the filled output socket first.");return}
    try{commit(Circuit.connect(graph,pending,id),id)}catch(e){notice(e.message)}
  }
  const button=(label,action)=>{const b=make("button",null,label);b.onclick=action;return b};
  function controls(...items){const row=make("div","f-controls");row.append(...items);return row}
  function properties(){
    const box=$("f-properties"),n=find(selected);
    box.replaceChildren();$("f-undo").disabled=!undo.length;
    if(!n){box.append(make("p",null,"Select a module to adjust its weight or remove wires. Drag modules to move them."));return}
    const def=Circuit.catalog[n.type];
    box.append(make("h4",null,n.id+" · "+def.title),make("p",null,def.description));
    const field=make("input");field.id="f-weight";field.type="number";field.step="any";field.min="-100";field.max="100";field.value=n.weight;
    const label=make("label",null,"Weight");label.htmlFor=field.id;
    function apply(){
      if(!Number.isFinite(field.valueAsNumber)||Math.abs(field.valueAsNumber)>100){notice("Choose a weight from −100 to 100.");return}
      const copy=Circuit.validate(graph);copy.nodes.find(x=>x.id===n.id).weight=field.valueAsNumber;commit(copy,n.id);
    }
    field.onkeydown=e=>{if(e.key==="Enter")apply()};
    box.append(controls(label,field,button("Apply",apply)));
    for(const edge of graph.edges.filter(e=>[e.from,e.to].includes(n.id))){
      box.append(controls(make("span",null,edge.from+" → "+edge.to),button("Unlink",()=>commit({nodes:graph.nodes,edges:graph.edges.filter(e=>e!==edge)},n.id))));
    }
    box.append(controls(button("Remove module",()=>commit({nodes:graph.nodes.filter(x=>x!==n),edges:graph.edges.filter(e=>e.from!==n.id&&e.to!==n.id)}))));
  }
  function evaluate(){
    const panel=$("f-result"),drafts=last?.reply.drafts||[];
    panel.replaceChildren();result=null;
    if(!drafts.length){panel.append(make("p",null,"Send a chat message to compare the real drafts here."));return}
    try{result=Circuit.evaluate(graph,drafts)}catch(e){panel.append(make("p",null,"Cannot run · "+e.message));return}
    const {index,values,scores}=result,r=last.reply;
    panel.append(make("h4",null,"Sandbox winner · "+scoreText(scores[index])),make("b",null,drafts[index].text),
      make("h4",null,"Live choice · "+scoreText(r.said?.worth)),make("span",null,r.said?.text||"Silence"));
    const real=drafts.findLastIndex(d=>d.text===r.said?.text&&d.worth===r.said?.worth);
    panel.append(make("p",null,r.filled?"Direct fact · no alternate drafts.":real===index?"Same choice on this turn.":"The local choice differs from chat."));
    const rows=make("div","scores");
    const col=n=>scores[n].toFixed(3);
    const ranking=drafts.map((_,i)=>i).sort((a,b)=>scores[b]-scores[a]||b-a);
    for(const i of ranking){
      rows.append(make("span",null,drafts[i].text),make("span",null,col(i)));
    }
    const table=make("details");table.append(make("summary",null,drafts.length+" sandbox scores"),rows);panel.append(table);
    for(const n of graph.nodes){
      const v=scoreText(values[n.id][index]);
      byId(n.id).querySelector("small").textContent=n.id+" ×"+n.weight+" · "+v;
      if(n.id===selected){
        const line=make("p","reading","Module output for the sandbox winner "+v+(real>=0?" · for the live choice "+scoreText(values[n.id][real]):""));
        panel.prepend(line);
      }
    }
  }
  for(const [type,item] of Object.entries(Circuit.catalog))$("f-type").add(new Option(item.title,type));
  $("f-add").onclick=()=>{
    let k=1;while(find("n"+k))k++;
    const id="n"+k,type=$("f-type").value;
    const start={source:24,mix:302,winner:570}[Circuit.catalog[type].kind];
    let x=start,y=24;
    while(graph.nodes.some(n=>Math.abs(n.x-x)<W+10&&Math.abs(n.y-y)<H+12)){
      y+=118;if(y>4050){x+=220;y=24}
    }
    commit({nodes:[...graph.nodes,{id,type,x,y,weight:1}],edges:graph.edges},id,true);
  };
  $("f-new").onclick=()=>commit({nodes:[],edges:[]},"",true);
  $("f-default").onclick=()=>commit(Circuit.initial(),"",true);
  $("f-undo").onclick=()=>{if(undo.length)commit(undo.pop(),"",true,false)};
  $("f-save").onclick=()=>{
    const a=make("a");a.download="clanker-brain.json";
    a.href=URL.createObjectURL(new Blob([JSON.stringify(graph,null,2)],{type:"application/json"}));
    a.click();setTimeout(()=>URL.revokeObjectURL(a.href),2000);
  };
  $("f-load").onclick=()=>$("f-file").click();
  $("f-file").onchange=async e=>{
    const file=e.target.files[0];e.target.value="";if(!file)return;
    if(file.size>65536){notice("Graph exceeds 64 KiB.");return}
    try{commit(JSON.parse(await file.text()),"",true)}catch{notice("Cannot read this graph file.")}
  };
  function clear(){
    last=null;phase="";failed=false;watch=null;
    $("f-info").replaceChildren();$("f-result").replaceChildren();
    if(visible())render();
  }
  function sampleWorker(a){
    const prior=sample?.tick;
    sample=a.tick&&Number.isFinite(a.age_ms)&&a.age_ms<=8500&&(a.review||a.checked)?a:null;
    if(!visible()||editing||watch||sample?.tick===prior)return;
    readings();
    if(sample){
      const id=sample.review?"review":"idle";
      highlight([id,"journal"],[[id,"journal"]]);
    }
  }
  function progress(stage){
    if(!data(stage)||phase===stage)return;
    const prior=phase;phase=stage;
    if(visible()&&!editing){
      readings();
      // A poll can skip very short stages. Only show the incoming wire
      // when the control flow has one possible source, or it was observed.
      const incoming=routes.filter(([,to])=>to===stage);
      highlight([stage],incoming.length===1?incoming:[[prior,stage]]);
    }else if(!still&&!$("scan").classList.contains("web")){
      const site=SITES[({read:"hear",state:"feel",topic:"memory",recall:"web",facts:"aim",draft:"voice",score:"judge",learn:"learn"})[stage]];
      site?.light.animate([{opacity:1},{opacity:0}],{duration:800});
    }
  }
  function start(){
    const token=Array.from(crypto.getRandomValues(new Uint8Array(16)),b=>b.toString(16).padStart(2,"0")).join("");
    const ticket={"X-Clanker-Flow":token};
    watch=ticket;phase="";sample=null;failed=false;readings();
    async function poll(){
      if(watch!==ticket||document.hidden)return;
      if(!$("scan").classList.contains("web")&&!editing){
        try{
          const r=await fetch("/flow",{headers:ticket,cache:"no-store"});
          const step=r.ok?await r.text():"";
          if(watch===ticket&&step)progress(step);
        }catch{/* The completed response contains the authoritative trace. */}
      }
      if(watch===ticket)setTimeout(poll,130);
    }
    setTimeout(poll,70);return ticket;
  }
  function finish(out,ticket){
    if(watch!==ticket)return;
    watch=null;phase="";last=out;failed=false;
    if(!visible())return;
    if(editing){evaluate();return}
    readings();
    const {route}=trace();
    highlight(route,route.slice(1).map((id,i)=>[route[i],id]));
  }
  function fail(){watch=null;phase="";failed=true;readings()}
  return {hide,clear,sample:sampleWorker,start,finish,fail};
})();
