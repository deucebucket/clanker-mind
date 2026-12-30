"""Complete sentences can compete on their own. Preserve all other clauses."""
import ast
import subprocess
import sys
from collections import Counter
from pathlib import Path
from check_scope_bridge import snapshot


def run(binary,bank,engine):
    prompts=[]
    for user in ["I feel happy.","I'm good, but you missed the question.","Good, thanks.","I'm doing fine."]:
        for state in ["I am fine.","I'm doing alright, thanks.","I'm happy!","I feel good.","I am doing well."]:
            for ask in ["How are you?","How about you?","What about you?","And you?"]:
                for kind,draft,expected in [
                    ('settled',state+' '+ask,state),
                    ('different',state+' How are you feeling about work?',''),
                    ('open',state[:-1]+', '+ask,''),
                    ('unfinished',state[:-1]+'... '+ask,''),
                    ('unrelated','I love music. '+ask,''),
                    ('extra',state+' '+ask+' Have a nice day!',''),
                    ('condition','If you want, '+state+' '+ask,''),
                    ('quoted','“'+state+'” '+ask,''),
                    ('request',state+' '+ask,''),
                ]:
                    turns=[('user','Hello, how are you?'),('mind','Hi! How about you?'),
                           ('user',user),('mind','Thanks.'),('user','Please ask me again.' if kind=='request' else 'How are you?'),
                           ('part',draft)]
                    prompts.append((kind,turns,expected))
    unique={tuple(turns):(kind,expected) for kind,turns,expected in prompts}
    before=snapshot(Path(bank))
    result=subprocess.run([binary,bank,engine,'roles','act-probe','--read-only'],
        input='\n\n'.join('\n'.join(a+'\t'+b for a,b in group) for group in unique)+'\n',
        text=True,capture_output=True,check=True,timeout=240)
    assert before==snapshot(Path(bank))
    lines=iter(result.stdout.splitlines())
    counts=Counter()
    for turns,(kind,expected) in unique.items():
        for side,line in turns:
            result=next(lines)
        assert ast.literal_eval(result)==expected,(kind,turns,result)
        counts[kind]+=1
    assert next(lines,None) is None
    print(len(unique),dict(counts))


if __name__=='__main__':
    run(*sys.argv[1:])
