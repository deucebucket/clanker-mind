"""Independent participant slots and speech acts in real frozen banks (#203)."""
import ast
import subprocess
import sys
from collections import Counter
from pathlib import Path
from check_scope_bridge import snapshot

def cases():
    for opening in ['Hey, how are you?', 'Hi! How are you doing?', 'Hello — how are you feeling?',
                    'Hey hows it going?', 'Hi, how’s it going?', 'Good morning. How do you feel?']:
        for answer in ["I'm fine, but you missed the question.", "I’m doing well.", "I'm good, just resting.",
                       "I feel tired.", "I'm not happy.", "Fine, thanks.", "I am really sad.", "Good."]:
            for follow in ["I'm alright, I guess. How about you?", "Not great, actually. How about you? How's school been?", "I'm happy, I suppose. And you?", "I'm doing alright, thanks. How about you?", "I am good, thank you. And you?", "I'm alright. How about you?", "I'm well. What about you?", "How are you doing?", "How's it going?"]:
                yield 'settled',opening,answer,'How are you?',follow,True
            for other in ["How are you getting there?", "How are you feeling about tomorrow?",
                          "How was your day?", "What kind of work?", "How is your friend?",
                          "I like reading. What about you?", "I'm okay.", "What did you say?"]:
                yield 'different',opening,answer,'How are you?',other,False
        for reply in ['My friend is fine.', 'I was good.', 'My work is great.', 'I might feel better.',
                      '“I am fine,” she said.', "If I’m happy, I sing.", "I am fine if it stops.",
                      'Am I okay?', "My friend said, I'm fine.", "I'm fine?", "If it works, I'm happy.",
                      "I’m a teacher.", "I am at work.", "I’m glad you asked.", "I don't know.",
                      'I feel', "I'm not sure.", "I was told: I'm good.", "I am Jerry.", 'The weather is fine.']:
            yield 'unresolved',opening,reply,'How are you?', "I'm okay. How about you?",False
        for new in ["Please ask me again.", "It's a new day. How are you?", "Let's start over.",
                    "Things have changed since then.", "Can you ask how I'm doing again?"]:
            yield 'reopen',opening,"I'm fine.",new,"How are you?",False


def run(binary,bank,engine,*flags):
    rows=list(cases())
    assert len(rows)==len(set(rows))==966
    groups=[[('user',opening),('mind','Hello! How about you?'),('user',answer),
             ('mind','Thanks.'),('user',follow),('draft',candidate)]
            for _,opening,answer,follow,candidate,_ in rows]
    controls = [(opening, report, settled)
                for opening in sorted({r[1] for r in rows})
                for settled, reports in [(False, ["Well, I'm doing.", "Well, what happened?", "Well, maybe.",
                                                 "Well, I was good.", "Well, I feel tired tomorrow."]),
                                         (True, ["Well, I'm doing fine.", "I'm fine today.", "I'm good right now.",
                                                 "I am tired now.", "I'm feeling good today."])]
                for report in reports]
    groups.extend([("user",opening),("mind",report),("user",report)] for opening,report,_ in controls)
    before=snapshot(Path(bank))
    p=subprocess.run([binary,bank,engine,'roles','act-probe','--read-only'],
        input='\n\n'.join('\n'.join(side+'\t'+text for side,text in turns) for turns in groups)+'\n',
        text=True,capture_output=True,check=True,timeout=240)
    assert before==snapshot(Path(bank))
    lines=iter(p.stdout.splitlines())
    stats=Counter()
    failures=Counter()
    for (kind,opening,answer,follow,candidate,expected),turns in zip(rows,groups):
        stats[kind]+=1
        for i,(side,text) in enumerate(turns):
            spans,sources,repeat=map(ast.literal_eval,next(lines).split('\t'))
            if side=='user':
                raw=text.encode()
                cursor=0
                for a,b,role in spans:
                    assert cursor<=a<b<=len(raw)
                    assert raw[a:b].decode().strip()
                    cursor=b
            if i==0:
                assert sources==[1,0,0] and [s[-1] for s in spans]==['Greeting','CheckIn'],(opening,spans,sources)
            if i==2 and answer.endswith("missed the question."):
                assert [s[-1] for s in spans]==["State","Contrast","Reminder"],spans
            if i==1:
                assert sources==[1,1,0]
            if i==2 and kind!='unresolved' and sources!=[1,0,2]:
                failures['binding',answer]+=1
            if i==2 and kind=='unresolved' and sources[2]:
                failures['false binding',answer]+=1
            if i==4:
                prior=sources
            if i==5:
                assert sources==prior
                if (repeat>0)!=expected:
                    failures[kind,follow if kind=='reopen' else answer,candidate]+=1
                if repeat:
                    assert abs(repeat-.85)<1e-9,(answer,repeat)
    for opening,report,settled in controls:
        next(lines)
        _,sources,_=map(ast.literal_eval,next(lines).split('\t'))
        spans=ast.literal_eval(next(lines).split("\t")[0])
        assert (sources[0]==0)==settled,(report,spans,sources)
        if report.startswith("Well,"):
            assert spans[0][-1]=="Qualifier"
    print("opener and time controls",len(controls))
    assert next(lines,None) is None
    print('cases',dict(stats),'fails',sum(failures.values()))
    for error,n in failures.most_common():
        print(n,error)
    if '--verify' in flags:
        assert not failures


if __name__=='__main__':
    run(*sys.argv[1:])
