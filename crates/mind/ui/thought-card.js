// Compare the actual words only. A shared word cannot prove a relationship.
function thoughtFocus(row) {
  if(!row.evidence || row.path?.length!==3 || !row.fragment?.length || row.review) return "";
  const [start,via,end]=row.path;
  const kept=row.path.filter(w=>row.fragment.includes(w));
  const skipped=row.path.filter(w=>!row.fragment.includes(w));
  const names=words=>words.map(w=>"“"+w+"”").join(" and ");
  if(!kept.length) return "No path word appears in the line.";
  if(!skipped.length) return "All three path words appear. Their presence alone cannot confirm a connection.";
  if(kept.length===1 && kept[0]===end)
    return "Only “"+end+"” carried into the line. The wording leaves out “"+start+"” and “"+via+"”.";
  return "The line uses "+names(kept)+" and leaves out "+names(skipped)+".";
}

// Export public display data only. No DOM capture, chat access or network calls.
function thoughtCard(row) {
  const canvas=document.createElement("canvas"), c=canvas.getContext("2d");
  if(!c || !row.fragment.length || row.review) throw Error("No thought");
  const W=1200, ink="#f8f1db", gold="#ffbd72", mint="#82e5d0";
  const mono='"Liberation Mono", Menlo, monospace', serif='Georgia, "Liberation Serif", serif';
  const quote=row.fragment.join(" "), path=row.path.join("  →  ");
  const lines=(text,font,maxWidth=1040)=>{
    c.font=font;
    const rows=[];
    let line="";
    for(const word of text.split(" ")){
      const next=line?line+" "+word:word;
      if(c.measureText(next).width<=maxWidth){line=next;continue;}
      if(line) rows.push(line.trimEnd());
      line="";
      for(const letter of word){
        if(c.measureText(line+letter).width>maxWidth){rows.push(line);line="";}
        line+=letter;
      }
    }
    if(line) rows.push(line);
    return rows;
  };
  let size=86, words;
  do { words=lines(quote,size+"px "+serif); if(words.length<=2 || size<=48) break; size-=2; } while(true);
  const route=lines(path,"30px "+mono), spacing=Math.ceil(size*1.16);
  const rule=448+Math.max(170,words.length*spacing+58);
  const evidence=row.evidence, n=row.fragment.length;
  const recorded=(arr,length)=>Array.isArray(arr) && arr.length===length &&
    arr.every(x=>Number.isSafeInteger(x) && x>=0);
  const triples=n>=3 && recorded(evidence?.triples,n-2);
  const pairs=n>=2 && recorded(evidence?.orders,n-1);
  const counts=triples?evidence.triples:pairs?evidence.orders:[];
  const span=triples?3:2;
  const body="30px "+serif, detail="25px "+mono;
  const [start,via,last]=row.path;
  const cue={thread:"The previous path ended at “"+start+"”.",revisit:"Clanker revisited “"+start+"” from an earlier path.",
    recent:"“"+start+"” had come up repeatedly.",explore:"Clanker explored its word associations."}[row.source];
  const intro=[];
  if(cue && start) intro.push(cue);
  if(last && recorded(evidence?.links,2)){
    const [a,b]=evidence.links;
    intro.push("“"+via+"” shared a topic with “"+start+"” "+a+(a===1?" time":" times")+" and with “"+last+"” "+b+(b===1?" time.":" times."));
  }
  if(row.inferred===0 && evidence) intro.push("No new link qualified, so Clanker followed an existing path.");
  if(row.path.includes(row.fragment[0])) intro.push("From “"+row.fragment[0]+"” it built the line one word at a time.");
  const focus=thoughtFocus(row);
  if(focus) intro.push(focus);
  const notes=lines(intro.join(" "),body);
  const groups=counts.map((count,i)=>({
    text:lines(row.fragment.slice(i,i+span).join(" "),detail,790),count
  }));
  let meaning="This entry has no word counts to explain how the thought came together.";
  if(counts.length===1) meaning="Clanker had seen these words together. They may have been part of a longer sentence.";
  if(counts.length>1){
    const i=counts.indexOf(Math.min(...counts));
    meaning="The least common piece, “"+row.fragment.slice(i,i+span).join(" ")+"”, appeared "+
      counts[i]+(counts[i]===1?" time. ":" times. ")+"These counts can’t tell us whether the whole line appeared before.";
  }
  if(triples && counts.includes(0)) {
    const i=counts.indexOf(0);
    meaning=pairs && evidence.orders[i] && evidence.orders[i+1]
      ? "Clanker joined “"+row.fragment.slice(i,i+2).join(" ")+"” ("+evidence.orders[i]+"×) and “"+
        row.fragment.slice(i+1,i+3).join(" ")+"” ("+evidence.orders[i+1]+"×). It has no count for those three words together."
      : "At least one three-word group has no recorded examples.";
  }
  const takeaway=lines(meaning,body);
  const H=rule+110+route.length*42+notes.length*38+86+
    groups.reduce((total,g)=>total+g.text.length*34+10,0)+takeaway.length*38+120;
  if(H>8000) throw Error("Image exceeds device limits");
  canvas.width=W;canvas.height=H;
  const bg=c.createRadialGradient(600,260,20,600,300,800);
  bg.addColorStop(0,"#164349");bg.addColorStop(.52,"#09262e");bg.addColorStop(1,"#05151e");
  c.fillStyle=bg;c.fillRect(0,0,W,H);
  const label=(s,x,y,font,color,align="center")=>{
    c.font=font;c.fillStyle=color;c.textAlign=align;c.textBaseline="middle";c.fillText(s,x,y);
  };
  const stroke=(color,x,y,u,v)=>{
    c.beginPath();c.moveTo(x,y);c.lineTo(u,v);c.strokeStyle=color;c.stroke();
  };
  c.strokeStyle="#376065";c.strokeRect(25.5,25.5,W-51,H-51);
  for(const x of [26,1174]) for(const y of [26,H-26]){
    stroke(gold,x-6,y,x+6,y);stroke(gold,x,y-6,x,y+6);
  }
  label("C L A N K E R   /   M I N D",70,78,"bold 21px "+mono,ink,"left");
  label(row.phase==="dream"?"DREAM":"IDLE THOUGHT",1130,78,"22px "+mono,mint,"right");
  // Decorative rosette varies with the wording. The actual route is printed below.
  let seed=0;
  for(const ch of quote) seed=(seed*31+ch.codePointAt(0))>>>0;
  c.save();c.translate(600,258);
  const tau=2*Math.PI;
  for(let i=0;i<144;i++){
    const a=i*tau/144, r=i%12?171:162;
    stroke(i%12?"#397174":gold,r*Math.cos(a),r*Math.sin(a),176*Math.cos(a),176*Math.sin(a));
  }
  for(const side of [-1,1]){
    for(let j=0;j<24;j++){
      c.beginPath();c.moveTo(side*143,0);
      c.bezierCurveTo(side*260,(j-11.5)*16,side*330,(11.5-j)*12,side*508,0);
      c.strokeStyle="rgba(104,209,191,.32)";c.stroke();
    }
    c.fillStyle=gold;c.beginPath();c.arc(side*512,0,5,0,tau);c.fill();
  }
  for(let j=0;j<42;j++){
    c.beginPath();
    for(let k=0;k<=720;k++){
      const a=k*tau/720, r=102+33*Math.cos((5+seed%5)*a+j*.095)+j*.48;
      c.lineTo(r*Math.cos(a),r*Math.sin(a));
    }
    c.strokeStyle=j%7?"rgba(125,236,212,.48)":gold;c.stroke();
  }
  for(const r of [49,57,154]){
    c.beginPath();c.arc(0,0,r,0,tau);c.strokeStyle="#e1aa6c";c.stroke();
  }
  c.shadowColor=gold;c.shadowBlur=28;c.fillStyle=gold;
  c.beginPath();c.arc(0,0,14,0,tau);c.fill();c.restore();
  words.forEach((line,i)=>label(line,600,(448+rule)/2+(i-(words.length-1)/2)*spacing,size+"px "+serif,ink));
  stroke("#376065",72,rule,1128,rule);
  route.forEach((line,i)=>label(line,600,rule+53+i*42,"30px "+mono,mint));
  let y=rule+54+route.length*42;
  for(const line of notes){ label(line,600,y,body,ink); y+=38; }
  y+=40;
  label(triples?"HOW THE WORDS FIT":pairs?"LEARNED PAIRS":"WORD HISTORY",78,y,"bold 22px "+mono,gold,"left");
  if(groups.length) label("TIMES SEEN",1122,y,"22px "+mono,gold,"right");
  y+=47;
  for(const group of groups){
    const shade=group.count?mint:gold;
    label(group.count.toLocaleString("en-US"),1122,y,detail,shade,"right");
    for(const line of group.text){label(line,78,y,detail,shade,"left");y+=34;}
    y+=10;
  }
  y+=17;
  for(const line of takeaway){label(line,78,y,body,ink,"left");y+=38;}
  stroke("#376065",72,H-115,1128,H-115);
  const date=new Date(row.at);
  const stamp=date.toLocaleString("en-US",{month:"short",day:"numeric",year:"numeric",hour:"numeric",minute:"2-digit",second:"2-digit",timeZoneName:"short"});
  label(stamp,70,H-72,"21px "+mono,"#b9d1ce","left");
  label("clanker.deucebucket.com",1130,H-72,"21px "+mono,gold,"right");
  return canvas;
}

function saveThought(row,button){
  const failed=()=>{button.textContent="Retry";button.title="Image could not be saved. Try again.";};
  try {
    thoughtCard(row).toBlob(blob=>{
      if(!blob){failed();return;}
      const link=document.createElement("a");
      link.href=URL.createObjectURL(blob);
      link.download="clanker-"+row.at+".png";
      document.body.append(link);link.click();link.remove();
      setTimeout(()=>URL.revokeObjectURL(link.href),60000);
      button.textContent="Saved";
      setTimeout(()=>{button.textContent="Save";},1600);
    },"image/png");
  }catch{failed();}
}
