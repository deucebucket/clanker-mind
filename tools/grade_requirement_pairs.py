"""Grade pairs on literal answers. This does not grade natural language intent."""
import ast
from collections import Counter
from pathlib import Path
import re
import sys

from check_choice_requirements import cases

def grade(path):
    rows=list(cases())
    lines=[s for s in Path(path).read_text().splitlines() if not s.startswith('summary ')]
    observations={}
    for (kind,turns,options,target),line in zip(rows,lines,strict=True):
        prefix=f'{kind} {options} {target} '
        assert line.startswith(prefix)
        event=re.fullmatch(r"(\(.*?\)) (\w*) (\d+) (\[.*?\]) (.+)",line[len(prefix):])
        assert event
        choice,word,source,support,spoken=event.groups()
        said=ast.literal_eval(spoken)
        if word:
            where={'revision':4,'follow':3}.get(kind,2)
            assert ast.literal_eval(choice)==(*options,int(source))
            assert ast.literal_eval(support)==[1,where,1,where]
        assert (kind,options) not in observations
        observations[kind,options]=(said.casefold(),target)
    def exact(key):
        said,target=observations[key]
        return said==target
    counts=Counter()
    for (kind,pair),(said,target) in observations.items():
        if target:
            if pair[0]<pair[1]:
                counts['order_pairs']+=1
                counts['both_orders']+=exact((kind,pair)) and exact((kind,pair[::-1]))
            if kind=='direct':
                counts['switch_pairs']+=1
                counts['both_supplies']+=exact((kind,pair)) and exact(('opposite',pair))
                counts['before_and_corrected']+=exact((kind,pair)) and exact(('revision',pair))
            counts['opposite_only']+=set(re.findall('[a-z]+',said)).intersection(pair)==set(pair)-{target}
    return dict(counts)
if __name__=='__main__':
    for path in sys.argv[1:]:
        print(Path(path).name,grade(path))
