#!/usr/bin/env python3
"""Check actual workflow command/scope coverage and fail-closed receipt logic."""
import copy
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest
from ci_scope import broad, result
from ci_web_smoke import TESTS, SHARDS, expected, record, verify, json_unique, PREFIX

ROOT=Path(__file__).resolve().parents[1]
class Smoke(unittest.TestCase):
    def setUp(self):
        self.plan=broad('full')
        self.ident={'checkout':'a'*40,'tree':'b'*40,'run':'123','attempt':'1','wasm_sha256':'c'*64}
    def receipts(self,plan=None,reuse=False):
        p=plan or self.plan
        return {s:record(p,reuse,s,{i:{'outcome':v,'conclusion':v} for i,v in expected(p,reuse,s).items()},self.ident) for s in SHARDS}
    def test_all_existing_commands_and_scope_conditions(self):
        text=(ROOT/'.github/workflows/rust-runtime-preview.yml').read_text().split('  web-smoke-shard:\n')[1].split('  web-smoke:\n')[0]
        found={}
        for sec in text.split('      - if:')[1:]:
            if not (m:=re.search(r'(?m)^        id: (t\d+)$',sec)):
                continue
            i=m.group(1)
            self.assertNotIn(i,found)
            cmd=re.search(r'(?m)^        run: (.*)$',sec).group(1)
            cond=sec.splitlines()[0]
            shard=re.search(r"matrix.shard == '([a-d])'",cond).group(1)
            scopes=','.join(s for s in ('render','economy') if f"outputs.{s} == 'true'" in cond)
            short="reuse != 'true'" not in cond
            self.assertIn("outputs.comprehensive == 'true'",cond)
            found[i]=(shard,scopes,short,cmd)
        self.assertEqual(found,{i:(s,scope,short,cmd) for i,s,scope,short,cmd in TESTS})
        self.assertEqual(len(TESTS),33)
        self.assertEqual(len({cmd for _,_,_,_,cmd in TESTS}),33)
        self.assertIn('name: Drag-Engine-Race-Smoke-${{ matrix.shard }}',text)
        self.assertIn('if-no-files-found: error',text)
        self.assertIn('name: Drag-Engine-Race-Smoke\n',(ROOT/'.github/workflows/rust-runtime-preview.yml').read_text())
    def test_full_targeted_and_valid_reuse(self):
        cases=[(self.plan,False,33),(result('render','targeted',render=True),False,18),(result('economy','targeted',economy=True),False,24),(broad('release',release=True),True,1)]
        for p,reuse,count in cases:
            r=self.receipts(p,reuse)
            out=verify(r,p,reuse,self.ident,'success')
            # independently compare exact render/economy membership against original scope flags
            want=[i for i,_,scope,short,_ in TESTS if (short or not reuse) and (p['comprehensive'] or any(p[k] for k in scope.split(',')))]
            self.assertEqual(out['passed'],sorted(want))
            self.assertGreater(len(out['passed']),0)
            self.assertEqual(len(out['passed']),count)
        self.assertEqual(verify(self.receipts(broad('release',release=True),True),broad('release',release=True),True,self.ident,'success')['passed'],['t00'])
    def test_missing_failed_duplicate_wrong_tree_attempt_wasm_and_plan(self):
        for mutate in (lambda r:r.pop('a'),lambda r:r.update(extra=r['a']),lambda r:r['a'].update(shard='b'),lambda r:r['a']['outcomes'].update(t15='failure'),lambda r:r['a']['outcomes'].update(t15='skipped'),lambda r:r['a']['outcomes'].update(t00='success'),lambda r:r['a']['outcomes'].pop('t15'),lambda r:r['a']['identity'].update(tree='0'*40),lambda r:r['a']['identity'].update(attempt='2'),lambda r:r['a']['identity'].update(wasm_sha256='0'*64),lambda r:r['a']['plan'].update(healthy=False),lambda r:r['a'].update(reuse=True)):
            r=copy.deepcopy(self.receipts());mutate(r)
            with self.assertRaises(ValueError):verify(r,self.plan,False,self.ident,'success')
        for status in ('failure','cancelled','skipped'):
            with self.assertRaises(ValueError):verify(self.receipts(),self.plan,False,self.ident,status)
        with self.assertRaises(ValueError):record(self.plan,False,'a',{'t15':{'outcome':'failure','conclusion':'success'}},self.ident)
        with self.assertRaises(ValueError):expected(self.plan,True,'a')
    def test_real_receipt_cli_roundtrip_and_failed_step(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            subprocess.run(['git','init','-q',str(root)],check=True)
            subprocess.run(['git','-C',str(root),'-c','user.name=Test','-c','user.email=test@example.invalid','commit','--allow-empty','-qm','test'],check=True)
            sha=subprocess.check_output(['git','-C',str(root),'rev-parse','HEAD'],text=True).strip()
            bundle=root/'bundle';bundle.mkdir()
            (bundle/'Drag-Engine-Rust-Offline.html').write_text('synthetic fixture only')
            inp=root/'smoke-shards';inp.mkdir()
            env=dict(os.environ,GITHUB_SHA=sha,GITHUB_RUN_ID='123',GITHUB_RUN_ATTEMPT='1',SCOPE_RESULT='success',PLAN_JSON=json.dumps(self.plan),REUSE_FLAG='false',MATRIX_RESULT='success')
            base=[sys.executable,str(ROOT/'scripts/ci_web_smoke.py')]
            for shard in SHARDS:
                folder=inp/(PREFIX+shard);folder.mkdir()
                steps={i:{'outcome':v,'conclusion':v} for i,v in expected(self.plan,False,shard).items()}
                out=folder/'smoke-receipt.json'
                subprocess.run(base+['record','--bundle',str(bundle),'--output',str(out)],cwd=root,env=dict(env,SHARD=shard,STEPS_JSON=json.dumps(steps)),check=True)
                self.assertEqual(json_unique(out)['shard'],shard)
            cmd=base+['verify','--bundle',str(bundle),'--input',str(inp),'--output',str(root/'summary.json')]
            subprocess.run(cmd,cwd=root,env=env,check=True)
            self.assertEqual(len(json_unique(root/'summary.json')['passed']),33)
            (bundle/'Drag-Engine-Rust-Offline.html').write_text('different fixture')
            bad=subprocess.run(cmd,cwd=root,env=env,capture_output=True)
            self.assertNotEqual(bad.returncode,0)
            steps['t23']={'outcome':'failure','conclusion':'failure'}
            bad=subprocess.run(base+['record','--bundle',str(bundle),'--output',str(out)],cwd=root,env=dict(env,SHARD=shard,STEPS_JSON=json.dumps(steps)),capture_output=True)
            self.assertNotEqual(bad.returncode,0)
    def test_duplicate_json_keys(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'r.json';p.write_text('{"shard":"a","shard":"b"}')
            with self.assertRaises(ValueError):json_unique(p)
if __name__=='__main__':unittest.main(verbosity=2)
