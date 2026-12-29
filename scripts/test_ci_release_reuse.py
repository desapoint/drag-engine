#!/usr/bin/env python3
"""Exercise real git objects, authenticated API contract and fail-closed routing."""
import copy
import datetime as dt
import hashlib
import io
import json
import os
import re
import textwrap
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import zipfile
from unittest.mock import patch

from ci_scope import broad, GROUPS
from ci_release_reuse import (ARTIFACT, RECORD, WORKFLOW, REQUIRED_ARTIFACTS, REQUIRED_JOBS,
                             SKIPPED_JOBS, GitHub, Reject, attest, verify_main, policy_digest)

ROOT=Path(__file__).resolve().parents[1]
NOW=dt.datetime(2026,12,26,12,tzinfo=dt.timezone.utc)
CREATED='2026-12-26T10:00:00Z'; COMPLETE='2026-12-26T11:00:00Z'; MERGED='2026-12-26T11:10:00Z'
REPO={'id':123,'full_name':'owner/game'}
class FixtureAPI:
    def __init__(self, fid): self.f=fid
    def all(self,path,key=None):
        if path.startswith('/commits/'): return self.f['associated']
        if path.startswith('/actions/workflows/'): return self.f['runs']
        if path.endswith('/jobs'): return self.f['jobs']
        if path.endswith('/artifacts'): return self.f['artifacts']
        raise KeyError(path)
    def json(self,path):
        if path.startswith('/pulls/'): return self.f['pr']
        if path.startswith('/actions/workflows/'): return self.f['workflow']
        if path.startswith('/actions/runs/'): return self.f['run']
        if path.startswith('/git/commits/'): return self.f['commit']
        raise KeyError(path)
    def download_record(self,artifact): return self.f['proof']

class Provenance(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.repo=Path(self.tmp.name)
        self.git('init','-q');self.git('config','user.name','CI test');self.git('config','user.email','test@example.invalid')
        (self.repo/'scripts').mkdir();(self.repo/'scripts/ci_scope.py').write_text('trusted policy');(self.repo/'README.md').write_text('base')
        self.git('add','.');self.git('commit','-qm','base');self.base=self.git('rev-parse','HEAD')
        (self.repo/'README.md').write_text('candidate');self.git('add','.');self.git('commit','-qm','feature');self.head=self.git('rev-parse','HEAD');self.tree=self.git('rev-parse','HEAD^{tree}')
        self.tested=self.git('commit-tree',self.tree,'-p',self.base,'-p',self.head,'-m','synthetic PR merge')
        self.merged=self.git('commit-tree',self.tree,'-p',self.base,'-m','squash PR #7')
        self.git('checkout','-q','--detach',self.tested)
        side=lambda ref,s:{'ref':ref,'sha':s,'repo':copy.deepcopy(REPO)}
        self.pr={'id':71,'number':7,'state':'closed','merged':True,'merged_at':MERGED,'merge_commit_sha':self.merged,'head':side('release/candidate',self.head),'base':side('main',self.base)}
        self.pr_env={'GITHUB_EVENT_NAME':'pull_request','GITHUB_REF':'refs/pull/7/merge','GITHUB_REPOSITORY':REPO['full_name'],'GITHUB_RUN_ATTEMPT':'1','GITHUB_SHA':self.tested,'GITHUB_RUN_ID':'99'}
        self.pr_event={'pull_request':self.pr,'repository':REPO}; self.plan=broad('test')
        self.proof=attest(self.pr_event,self.pr_env,self.plan,self.repo)
        self.git('checkout','-q','--detach',self.merged)
        self.event={'repository':REPO,'before':self.base,'after':self.merged,'ref':'refs/heads/main','created':False,'deleted':False,'forced':False}
        self.env={'GITHUB_EVENT_NAME':'push','GITHUB_REF':'refs/heads/main','GITHUB_REPOSITORY':REPO['full_name'],'GITHUB_RUN_ATTEMPT':'1','GITHUB_SHA':self.merged}
        run={'id':99,'workflow_id':44,'path':WORKFLOW,'head_sha':self.head,'event':'pull_request','head_repository':REPO,'repository':REPO,'head_branch':'release/candidate','status':'completed','conclusion':'success','run_attempt':1,'created_at':CREATED,'updated_at':COMPLETE,'pull_requests':[]}
        jobs=[]
        for i,n in enumerate(sorted(REQUIRED_JOBS|SKIPPED_JOBS),100):
            steps=[{'name':name,'status':'completed','conclusion':'success'} for name in ('Record tested PR Git tree','Upload tested PR Git tree')] if n=='Classify CI scope' else []
            jobs.append({'id':i,'name':n,'run_id':99,'run_attempt':1,'head_sha':self.head,'status':'completed','conclusion':'success' if n in REQUIRED_JOBS else 'skipped','completed_at':COMPLETE,'steps':steps})
        artifacts=[]
        for i,n in enumerate(sorted(REQUIRED_ARTIFACTS),300):
            artifacts.append({'id':i,'name':n,'workflow_run':{'id':99,'repository_id':123,'head_repository_id':123,'head_sha':self.head,'head_branch':'release/candidate'},'expired':False,'expires_at':'2027-01-01T00:00:00Z','created_at':CREATED,'size_in_bytes':10,'digest':'sha256:'+'0'*64})
        self.data={'associated':[self.pr],'pr':self.pr,'workflow':{'id':44,'path':WORKFLOW,'state':'active'},'runs':[run],'run':run,'jobs':jobs,'artifacts':artifacts,'proof':self.proof,'commit':{'sha':self.tested,'tree':{'sha':self.tree},'parents':[{'sha':self.base},{'sha':self.head}]}}
    def tearDown(self): self.tmp.cleanup()
    def git(self,*args): return subprocess.check_output(['git','-C',str(self.repo),*args],stderr=subprocess.PIPE,text=True).strip()
    def verify(self,data=None,event=None,env=None,now=None):
        return verify_main(FixtureAPI(data or self.data),event or self.event,env or self.env,self.repo,now or NOW)
    def invalid(self,fn):
        d=copy.deepcopy(self.data);fn(d)
        with self.assertRaises((Reject,KeyError,TypeError,ValueError)): self.verify(d)
    def test_verified_identical_squash_tree(self):
        self.assertNotEqual(self.tested,self.merged);self.assertEqual(self.proof['tree'],self.tree)
        out=self.verify();self.assertTrue(out['verified']);self.assertEqual(out['main_commit'],self.merged);self.assertEqual(out['run_id'],99)
    def test_verified_identical_two_parent_merge(self):
        merge=self.git('commit-tree',self.tree,'-p',self.base,'-p',self.head,'-m','actual merge');self.git('checkout','-q','--detach',merge)
        self.pr['merge_commit_sha']=merge;event=dict(self.event,after=merge);env=dict(self.env,GITHUB_SHA=merge)
        self.assertTrue(self.verify(event=event,env=env)['verified'])
    def test_direct_fork_wrong_target_and_merge_association(self):
        for label,fn in [('direct',lambda x:x.update(associated=[])),('ambiguous',lambda x:x['associated'].append(copy.deepcopy(x['pr']))),('foreign',lambda x:x['pr']['head'].update(repo={'id':444,'full_name':'fork/game'})),('target',lambda x:x['pr']['base'].update(ref='feature')),('unmerged',lambda x:x['pr'].update(merged=False)),('not-current',lambda x:x['pr'].update(merge_commit_sha='1'*40))]:
            with self.subTest(label=label):self.invalid(fn)
        for event,env in [(dict(self.event,forced=True),self.env),(self.event,dict(self.env,GITHUB_EVENT_NAME='workflow_dispatch')),(self.event,dict(self.env,GITHUB_REF='refs/heads/bal/x')),(self.event,dict(self.env,GITHUB_RUN_ATTEMPT='2')),(dict(self.event,before=self.head),self.env)]:
            with self.assertRaises(Reject):self.verify(event=event,env=env)
    def test_policy_and_tree_mismatch_fallback(self):
        for fn in (lambda x:x['proof'].update(tree='1'*40),lambda x:x['proof'].update(policy_sha256='1'*64),lambda x:x['commit']['tree'].update(sha='1'*40),lambda x:x['commit']['parents'][0].update(sha='1'*40),lambda x:x['proof'].update(pr_number=8),lambda x:x['proof'].update(groups=list(GROUPS)[:-1]),lambda x:x['proof'].update(profile='targeted')):self.invalid(fn)
        old=policy_digest(self.base,self.repo);(self.repo/'scripts/ci_scope.py').write_text('changed gate');self.git('add','.');self.git('commit','-qm','changed');changed=self.git('rev-parse','HEAD');self.assertNotEqual(old,policy_digest(changed,self.repo))
        with self.assertRaises(Reject):self.verify(event=dict(self.event,before=self.merged,after=changed),env=dict(self.env,GITHUB_SHA=changed))
    def test_failed_wrong_attempt_stale_run_and_job(self):
        for fn in (lambda x:x['run'].update(conclusion='failure'),lambda x:x['run'].update(status='in_progress'),lambda x:x['run'].update(run_attempt=2),lambda x:x['run'].update(updated_at='2026-12-26T11:20:00Z'),lambda x:x['run'].update(workflow_id=45),lambda x:x['run'].update(head_sha='1'*40),lambda x:x['run'].update(head_repository={'id':3}),lambda x:x['run'].update(pull_requests=[{'number':8,'head':{'sha':self.head},'base':{'ref':'main'}}]),lambda x:x['jobs'].pop(),lambda x:x['jobs'][0].update(run_attempt=2),lambda x:x['jobs'][0].update(conclusion='cancelled'),lambda x:x['jobs'][0].update(completed_at='2026-12-26T11:20:00Z'),lambda x:x['jobs'].append(copy.deepcopy(x['jobs'][0])),lambda x:next(j for j in x['jobs'] if j['name']=='Drag Engine CI').update(conclusion='failure'),lambda x:next(j for j in x['jobs'] if j['name']=='Classify CI scope').update(steps=[])):
            self.invalid(fn)
        with self.assertRaises(Reject):self.verify(now=NOW+dt.timedelta(days=8))
    def test_missing_expired_digest_or_foreign_artifact(self):
        for fn in (lambda x:x['artifacts'].pop(),lambda x:x['artifacts'][0].update(expired=True),lambda x:x['artifacts'][0].update(expires_at='2026-12-26T11:00:00Z'),lambda x:x['artifacts'][0].update(digest=None),lambda x:x['artifacts'][0]['workflow_run'].update(id=100),lambda x:x['artifacts'][0].update(size_in_bytes=0),lambda x:x['artifacts'].append(copy.deepcopy(x['artifacts'][0])),lambda x:x['proof'].update(run_id=100)):
            self.invalid(fn)
    def test_actual_attestation_rejects_head_only_targeted_or_fork(self):
        self.git('checkout','-q','--detach',self.tested)
        with self.assertRaises(Reject):attest(self.pr_event,self.pr_env,dict(self.plan,comprehensive=False),self.repo)
        with self.assertRaises(Reject):attest(self.pr_event,dict(self.pr_env,GITHUB_RUN_ATTEMPT='2'),self.plan,self.repo)
        child=copy.deepcopy(self.pr_event);child['pull_request']['head']['repo']['id']=777
        with self.assertRaises(Reject):attest(child,self.pr_env,self.plan,self.repo)
        self.git('checkout','-q','--detach',self.head)
        with self.assertRaises(Reject):attest(self.pr_event,dict(self.pr_env,GITHUB_SHA=self.head),self.plan,self.repo)

class ApiContract(unittest.TestCase):
    def test_pagination_and_missing_or_duplicate_pages(self):
        a=object.__new__(GitHub); calls=[]
        def get(path):
            calls.append(path);return {'total_count':101,'jobs':[{'id':i} for i in (range(1,101) if path.endswith('&page=1') else (101,))]}
        a.json=get;self.assertEqual(len(a.all('/jobs','jobs')),101);self.assertEqual(len(calls),2)
        a.json=lambda path:{'total_count':101,'jobs':[{'id':1}]*100 if path.endswith('&page=1') else []}
        with self.assertRaises(Reject):a.all('/jobs','jobs')
    def test_immutable_provenance_zip_digest(self):
        a=object.__new__(GitHub);a.base='https://api.github.com/repos/owner/game';a.headers={};out=io.BytesIO()
        with zipfile.ZipFile(out,'w') as z:z.writestr(RECORD,'{"proof":true}')
        data=out.getvalue();artifact={'id':1,'size_in_bytes':len(data),'digest':'sha256:'+hashlib.sha256(data).hexdigest()}
        class Open:
            def open(self,*args,**kw): return io.BytesIO(data)
        a.opener=Open();self.assertEqual(a.download_record(artifact),{'proof':True})
        with self.assertRaises(Reject):a.download_record(dict(artifact,digest='sha256:'+'0'*64))
        with self.assertRaises(Reject):a.download_record(dict(artifact,size_in_bytes=len(data)+1))
    def test_cli_unavailable_api_falls_back(self):
        with tempfile.TemporaryDirectory() as td:
            out=Path(td)/'out'; env=dict(os.environ,GITHUB_EVENT_NAME='push',GITHUB_REF='refs/heads/main',GITHUB_EVENT_PATH=str(Path(td)/'missing'),GH_TOKEN='')
            result=subprocess.run([sys.executable,str(ROOT/'scripts/ci_release_reuse.py'),'discover','--output',str(out)],env=env,capture_output=True,text=True)
            self.assertEqual(result.returncode,0);self.assertFalse(json.loads(out.read_text())['verified'])

class WorkflowReuse(unittest.TestCase):
    def test_actual_finalizer_and_aggregate_fast_path_fail_closed(self):
        wf=(ROOT/'.github/workflows/rust-runtime-preview.yml').read_text()
        finalize,summary=[textwrap.dedent(v) for v in re.findall(r"python3 - <<'PY'\n(.*?)\n\s*PY\n",wf,re.S)][:2]
        plan=broad('main release',release=True)
        proof={'verified':True,'reason':'trusted','main_commit':'a'*40,'tree':'b'*40,'checkout':'c'*40,'policy_sha256':'d'*64,'run_id':99,'pr_number':7,'run_attempt':1,'profile':'quick'}
        from ci_scope import expected_jobs
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);env=dict(os.environ,RUNNER_TEMP=d,GITHUB_OUTPUT=str(root/'outputs'),GITHUB_STEP_SUMMARY=str(root/'summary'),ALL_GROUPS=json.dumps(list(GROUPS)),SOURCE_BRANCH='',GITHUB_EVENT_NAME='push',GITHUB_REF='refs/heads/main',GITHUB_SHA='a'*40,MANUAL_DEEP='false',CHECKOUT_RESULT='success',TEST_RESULT='success',CLASSIFIER_RESULT='success',REUSE_DISCOVERY_RESULT='success')
            (root/'ci-plan.json').write_text(json.dumps(plan));(root/'ci-reuse.json').write_text(json.dumps(proof));(root/'outputs').write_text('')
            result=subprocess.run([sys.executable,'-c',finalize],env=env,capture_output=True,text=True);self.assertEqual(result.returncode,0,result.stderr)
            outputs=dict(line.split('=',1) for line in (root/'outputs').read_text().splitlines());self.assertEqual(outputs['reuse'],'true');self.assertEqual(json.loads(outputs['plan']),plan)
            needs={'scope':{'result':'success'},**{k:{'result':'success' if v else 'skipped'} for k,v in expected_jobs(plan).items()}}
            for k in ('balance','web-full-play'):needs[k]={'result':'skipped'}
            def check(n,flag='true',record=proof,e=env):
                return subprocess.run([sys.executable,'-c',summary],env=dict(e,PLAN_JSON=json.dumps(plan),NEEDS_JSON=json.dumps(n),REUSE_FLAG=flag,REUSE_EVIDENCE=json.dumps(record)),capture_output=True).returncode
            self.assertEqual(check(needs),0);self.assertIn('Verified prior full regression reused',(root/'summary').read_text());self.assertIn('skipped (verified prior full PR)',(root/'summary').read_text())
            for name in ('portable','windows','web','android','android-release-check','mobile-touch-smoke','web-smoke','windows-parity','web-parity','compare-parity'):
                broken=copy.deepcopy(needs);broken[name]={'result':'skipped'};self.assertNotEqual(check(broken),0,name)
            self.assertNotEqual(check(needs,record=dict(proof,main_commit='0'*40)),0)
            self.assertNotEqual(check(needs,flag='false'),0)
            self.assertNotEqual(check(needs,e=dict(env,GITHUB_REF='refs/heads/feature')),0)
            for bad in ({'verified':False,'reason':'API unavailable'},dict(proof,run_attempt=2),dict(proof,tree='not-sha')):
                (root/'ci-reuse.json').write_text(json.dumps(bad));(root/'outputs').write_text('')
                result=subprocess.run([sys.executable,'-c',finalize],env=env,capture_output=True,text=True);self.assertEqual(result.returncode,0)
                self.assertIn('reuse=false',(root/'outputs').read_text())
            (root/'ci-reuse.json').write_text(json.dumps(proof));(root/'outputs').write_text('')
            result=subprocess.run([sys.executable,'-c',finalize],env=dict(env,REUSE_DISCOVERY_RESULT='failure'),capture_output=True,text=True);self.assertEqual(result.returncode,0);self.assertIn('reuse=false',(root/'outputs').read_text())
    def test_actual_publisher_expression_with_intentional_transitive_skips(self):
        wf=(ROOT/'.github/workflows/rust-runtime-preview.yml').read_text()
        for name in ('publish-pages','publish-release'):
            job=wf.split(f'  {name}:\n',1)[1].split('\n  publish-',1)[0]
            expr=re.search(r'(?m)^    if: \$\{\{ (.*) \}\}',job).group(1)
            direct=re.search(r'(?m)^    needs: \[(.*)\]',job).group(1).split(', ')
            # An explicit status function is essential: GitHub otherwise prepends
            # implicit success(), including skipped transitive dependencies.
            self.assertIn('!cancelled()',expr)
            self.assertEqual(set(re.findall(r"needs\.([\w-]+)\.result == 'success'",expr)),set(direct))
            def evaluate(results, cancelled=False, ref='refs/heads/main', event='push'):
                # Interpret only the exact conjunction grammar above, fail on unknown atoms.
                atoms={'!cancelled()':not cancelled,"github.ref == 'refs/heads/main'":ref=='refs/heads/main',"github.event_name != 'pull_request'":event!='pull_request'}
                atoms.update({f"needs.{n}.result == 'success'":r=='success' for n,r in results.items()})
                return all(atoms[a] for a in expr.split(' && '))
            ok={n:'success' for n in direct}
            for prior_skips in ({'core-rust':'skipped'},{'core-rust':'skipped','balance':'skipped','web-full-play':'skipped'}):
                self.assertTrue(evaluate(dict(ok,**prior_skips)),name)
            for dep in direct:
                for result in ('failure','cancelled','skipped'):
                    self.assertFalse(evaluate(dict(ok,**{dep:result})),(name,dep,result))
            self.assertFalse(evaluate(ok,cancelled=True))
            self.assertFalse(evaluate(ok,ref='refs/heads/feature'))
            self.assertFalse(evaluate(ok,event='pull_request'))
    def test_macos_is_opt_in_and_not_required_for_reuse(self):
        portable=(ROOT/'.github/workflows/portable.yml').read_text()
        caller=(ROOT/'.github/workflows/rust-runtime-preview.yml').read_text()
        call, dispatch = portable.split('  workflow_dispatch:',1)
        self.assertRegex(call, r'include_macos:\n\s+type: boolean\n\s+default: false')
        self.assertRegex(dispatch, r'include_macos:\n\s+description: [^\n]+\n\s+type: boolean\n\s+default: true')
        self.assertIn("inputs.include_macos && '[\"ubuntu-latest\",\"windows-latest\",\"macos-latest\"]' || '[\"ubuntu-latest\",\"windows-latest\"]'",portable)
        self.assertIn('include_macos: false',caller.split('uses: ./.github/workflows/portable.yml',1)[1].split('\n  balance:',1)[0])
        self.assertNotIn('portable / native (macos-latest)',REQUIRED_JOBS)
        self.assertNotIn('native-macos-latest',REQUIRED_ARTIFACTS)
        for os in ('ubuntu-latest','windows-latest'):
            self.assertIn('portable / native ('+os+')',REQUIRED_JOBS)
            self.assertIn('native-'+os,REQUIRED_ARTIFACTS)

    def test_no_output_or_publication_gate_is_reused(self):
        wf=(ROOT/'.github/workflows/rust-runtime-preview.yml').read_text()
        portable=(ROOT/'.github/workflows/portable.yml').read_text()
        sections={name:wf.split(f'  {name}:\n',1)[1].split('\n  ',1)[0] for name in ('windows','web','android','android-release-check','portable','balance','publish-release','publish-pages')}
        self.assertIn('cargo build --manifest-path runtime/Cargo.toml --locked --release',wf)
        self.assertIn('cargo build --manifest-path runtime/Cargo.toml --locked --release --target wasm32-unknown-unknown --lib',wf)
        self.assertIn('cargo build --locked --release',portable);self.assertIn('subprocess.run([str(p.resolve())',portable)
        self.assertIn('verify_android_signer_report android/release-signature.txt stable',wf)
        self.assertIn('node runtime/tests/m2-smoke.cjs',wf);self.assertIn('node runtime/tests/m95-named-starter.cjs bundle/Drag-Engine-Rust-Offline.html touch-smoke/named-starter',wf)
        self.assertIn('title,create,garage,race',wf);self.assertIn('differences --release-smoke',wf)
        for line in ('checksum-web.txt','checksum-windows-exe.txt','checksum-windows-zip.txt','checksum-arm64-v8a.txt'):
            self.assertIn(line,wf.split('  publish-release:',1)[1])
        self.assertIn('checksum-web.txt',wf.split('  publish-pages:',1)[1].split('  publish-release:',1)[0])
        self.assertIn("github.ref == 'refs/heads/main'",wf)

if __name__=='__main__':unittest.main(verbosity=2)
