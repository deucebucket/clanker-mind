"""Unseen recombinations for #140. Run with the same checks as transfer."""
import check_project_transfer as trial
import sys


def rows():
    for a,b,x,y,z in [
        ("bind journals","print cards","twine","ink","paper"),
        ("weave rugs","hang curtains","wool","rods","hooks"),
        ("fill jars","pack parcels","jam","boxes","string"),
        ("roll candles","shape pots","wax","clay","water"),
    ]:
        left,right=a.split()[-1],b.split()[-1]
        offer=f"Could we {b} or {a}?"
        rules=f"We need {y} and {z} to {b}. To {a} we need {x}."
        stock=f"We are out of {x}. We've got {z} and {y}."
        ask="Which project could you pick?"
        for kind,turns,target in [
            ("mixed",[offer,rules,stock,ask],right),
            ("reversed",[offer,rules,f"We've got {x} and {y}. We're out of {z}.",ask],left),
            ("switch",[offer,rules,stock,ask,f"Actually, we're out of {y}. Actually, we've got {x}. Does this change your recommendation?"],left),
            ("missing",[offer,rules,f"We've got {y}. We're out of {x}.",ask],None),
            ("quoted",[offer,rules,'“'+stock+'”',ask],None),
            ("conflict",[offer,rules,stock+f" We have {x}.",ask],None),
        ]:
            yield kind,turns,(right,left),target


if __name__=='__main__':
    trial.run(*sys.argv[1:],cases=rows)
