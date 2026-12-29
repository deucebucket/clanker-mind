"""No private data, no sentences. Exercise 256 feature combinations."""
from copy import deepcopy
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from choice_feedback import Feedback, winner


VERSION="0"*64


def event(idx):
    bits=[(idx>>i)&1 for i in range(8)]
    vectors=[bits,[1-b for b in bits],list(reversed(bits))]
    drafts=[dict(score=0.,parts=[0.]*14,features=v) for v in vectors]
    return dict(id=idx,active=True,learn=True,drafts=drafts)


class FeedbackTests(unittest.TestCase):
    def test_all_shapes_exact_replacement_and_tie_order(self):
        for idx in range(256):
            r=event(idx)
            self.assertEqual(winner(r),2)
            model=Feedback(VERSION)
            for preferred in (0,1,1,2,None,0,None):
                model.review(VERSION,r,preferred)
                direct=Feedback(VERSION)
                direct.review(VERSION,r,preferred)
                self.assertEqual(model.events,direct.events)
                self.assertEqual(model.weights(),direct.weights())
                for d in r["drafts"]:
                    self.assertEqual(model.bonus(False,d["features"]),0.)
                    self.assertLess(abs(model.bonus(True,d["features"])),1.)
            self.assertEqual(winner(r,model),2)
            self.assertEqual(model.weights(),[0.]*8)

    def test_bad_versions_and_mutations_leave_no_partial_change(self):
        model=Feedback(VERSION)
        r=event(41)
        model.review(VERSION,r,1)
        initial=deepcopy(model.events)
        for vote in (-1,3,True,"0",1.2):
            with self.assertRaises(ValueError):
                model.review(VERSION,r,vote)
        for name,value in (("active",False),("learn",False),("drafts",[]),("id",-1)):
            with self.assertRaises(ValueError):
                model.review(VERSION,dict(r,**{name:value}),None)
        with self.assertRaises(ValueError):
            model.review("1"*64,r,0)
        for key,value in (("features",[1]*8),("features",[False]*8),
                          ("score",0.1),("parts",[0.]*13),("score",float("nan"))):
            other=deepcopy(r)
            other["drafts"][0][key]=value
            with self.assertRaises(ValueError):
                model.review(VERSION,other,0)
        self.assertEqual(model.events,initial)
        model.review(VERSION,r,None)
        with self.assertRaises(ValueError):
            model.review(VERSION,dict(event(42),id=41),1)

    def test_contrast_reversal_and_shared_features(self):
        for idx in range(256):
            row=event(idx)
            a=Feedback(VERSION)
            a.review(VERSION,row,0,1)
            w=a.weights()
            a.review(VERSION,row,1,0)
            self.assertEqual(a.weights(),[-x for x in w])
            for bad in (3,-1,False,0.5):
                with self.assertRaises(ValueError):
                    a.review(VERSION,row,0,bad)
            self.assertEqual(a.weights(),[-x for x in w])
            a.review(VERSION,row,0,0)
            self.assertEqual(a.weights(),[0.]*8)

    def test_restart_and_mixed_order(self):
        rows={i:event(i) for i in range(256)}
        a,b=Feedback(VERSION),Feedback(VERSION)
        for idx in rows:
            a.review(VERSION,rows[idx],idx%3)
        for idx in reversed(rows):
            b.review(VERSION,rows[idx],idx%3)
        self.assertEqual(a.weights(),b.weights())
        with TemporaryDirectory() as tmp:
            p=Path(tmp)/"votes"
            a.save(p)
            restarted=Feedback.read(p,VERSION,rows)
            for idx in range(0,256,2):
                restarted.review(VERSION,rows[idx],1)
                b.review(VERSION,rows[idx],1)
            self.assertEqual(restarted.events,b.events)
            restarted.save(p)
            for version,dev in (("f"*64,rows),(VERSION,{})):
                with self.assertRaises(ValueError):
                    Feedback.read(p,version,dev)
            saved=json.loads(p.read_text())
            self.assertEqual(set(saved),{"version","events","schema"})
            saved["events"]["0"][3][0]+=1
            p.write_text(json.dumps(saved))
            with self.assertRaises(ValueError):
                Feedback.read(p,VERSION,rows)


if __name__=="__main__":
    unittest.main()
