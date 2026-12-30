"""Private referent and topic pairs, suspended conflicts and reset behavior (#210)."""
from pathlib import Path
import shlex
import subprocess
import sys
from check_scope_bridge import snapshot


def histories():
    for head in ('book','film','lecture','conversation','article','podcast'):
        article = 'an' if head=='article' else 'a'
        action = {'book':'read','film':'watched','lecture':'heard','conversation':'heard',
                  'article':'read','podcast':'heard'}[head]
        ask=f'What was the {head} about?'
        for v in ('music','rain','dogs','chess','bread','coffee','travel','gardening'):
            report=f'I {action} {article} {head} about {v}.'
            # A second mention of the same head is ambiguous without correction.
            other=f'The {head} was about rivers.'
            for prefix in [f'I {action}',f'I just {action}','I’m looking at','Hey, I have']:
                yield [f'{prefix} {article} {head} about {v}.', 'I watched a video about birds.', ask], (v,1)
            yield [report] + ['What is the weather like?']*18 + [ask], (v,1)
            yield [report, other, ask], ('',0)
            yield [report, other, f'Actually, the {head} was about {v}.', ask], (v,3)
            yield [report, f'What was that {head} I mentioned about?'], (v,1)
            for withdrawal in ['I was joking.', 'I take that back.', 'Forget that.', 'That was a quote.',
                               f'The {head} was not about {v}.', f'My {head} wasn’t about {v}.']:
                yield [report,withdrawal,ask], ('',0)
            yield [report, f'The {head} was not about rivers.',ask], (v,1)
            yield [report,'I watched a video about clouds.', 'I take that back.',ask],(v,1)
            yield [f'Here is an example. {report}',ask], ('',0)
            yield [f'{report} I made that up.',ask], ('',0)
            yield [report,'I was not joking.',ask], (v,1)
            stop=f"Don't ask me about the {head}."
            yield [report,stop,ask], ('',0)
            yield [stop,report,ask], ('',0)
            yield [report, f"I don't want to discuss {v}.",ask], ('',0)
            yield [report, "I don't want to discuss that.",ask], ('',0)
            yield [report,stop,f'I want to discuss the {head}.',ask], (v,1)
            yield [report,"I don't want to discuss the video.",ask], (v,1)
            for change in ['How are you?', 'What was the video about?', 'What was your book about?',
                           f'Was the {head} about {v}?', f'What if the {head} was about something else?']:
                yield [report,change], ('',0)
            for wrong in [f'If I {action} {article} {head} about {v}, I might learn.',
                          f'I may have {action} {article} {head} about {v}.',f'I never {action} {article} {head} about {v}.',
                          f'She {action} {article} {head} about {v}.',f'“{report}”', report[:-1],
                          f'I {action} {article} {head} about {v} and something else.',
                          f'I {action} {article} {head} about {v}?', f'I wish I had {article} {head} about {v}.']:
                yield [wrong,ask], ('',0)


def run(binary,bank,engine):
    cases=list(histories())
    assert len(cases)==len({tuple(t) for t,_ in cases})==1872
    before=snapshot(Path(bank))
    batch=''.join('\n'.join(t)+'\n\n' for t,_ in cases)
    p=subprocess.run([binary,bank,engine,'roles','answer-trial','--topic-binding','--read-only'],
                     input=batch,capture_output=True,text=True,timeout=600,check=True)
    assert before==snapshot(Path(bank))
    trace=iter(shlex.split(line)[1:] for line in p.stderr.splitlines() if line.startswith('binding '))
    failures=[]
    for turns,expected in cases:
        for _ in turns:
            term,turn=next(trace)
        if (term,int(turn))!=expected:
            failures.append((turns,expected,term,turn))
    assert next(trace,None) is None
    print('cases',len(cases),'errors',len(failures),failures[:2])
    assert not failures


if __name__=='__main__':
    run(*sys.argv[1:])
