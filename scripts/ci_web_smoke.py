#!/usr/bin/env python3
"""Fail-closed coverage receipt for exact browser smoke shards."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

SHARDS = tuple('abcd')
PREFIX = 'Drag-Engine-Race-Smoke-'
# id, shard, ordinary scope inclusion, valid reuse inclusion, original command.
TESTS = (
    ("t00", "b", "render,economy", True, "node runtime/tests/m2-smoke.cjs bundle/Drag-Engine-Rust-Offline.html garage-map-smoke"),
    ("t01", "c", "render", False, "node runtime/tests/m3-smoke.cjs bundle/Drag-Engine-Rust-Offline.html race-smoke"),
    ("t02", "d", "render,economy", False, "node runtime/tests/m3-rewards.cjs bundle/Drag-Engine-Rust-Offline.html reward-smoke"),
    ("t03", "c", "economy", False, "node runtime/tests/m18-failure-feedback.cjs bundle/Drag-Engine-Rust-Offline.html failure-feedback"),
    ("t04", "c", "economy", False, "node runtime/tests/m19-driver.cjs bundle/Drag-Engine-Rust-Offline.html driver-smoke"),
    ("t05", "d", "render", False, "node runtime/tests/m3-audio.cjs bundle/Drag-Engine-Rust-Offline.html"),
    ("t06", "b", "economy", False, "node runtime/tests/m4-champ.cjs bundle/Drag-Engine-Rust-Offline.html champ-smoke"),
    ("t07", "c", "render", False, "node runtime/tests/m4-dyno.cjs bundle/Drag-Engine-Rust-Offline.html dyno-smoke"),
    ("t08", "b", "economy", False, "node runtime/tests/m33-induction.cjs bundle/Drag-Engine-Rust-Offline.html induction-smoke"),
    ("t09", "c", "economy", False, "node runtime/tests/m34-fuel.cjs bundle/Drag-Engine-Rust-Offline.html fuel-smoke"),
    ("t10", "b", "economy", False, "node runtime/tests/m35-cooling.cjs bundle/Drag-Engine-Rust-Offline.html cooling-smoke"),
    ("t11", "c", "economy", False, "node runtime/tests/m36-clutch.cjs bundle/Drag-Engine-Rust-Offline.html clutch-smoke"),
    ("t12", "a", "economy", False, "node runtime/tests/m36-clutch.cjs bundle/Drag-Engine-Rust-Offline.html flywheel-smoke flywheel"),
    ("t13", "d", "economy", False, "node runtime/tests/m37-gears.cjs bundle/Drag-Engine-Rust-Offline.html gearbox-smoke gearbox"),
    ("t14", "a", "economy", False, "node runtime/tests/m37-gears.cjs bundle/Drag-Engine-Rust-Offline.html differential-smoke differential"),
    ("t15", "a", "economy", False, "node runtime/tests/m38-wheels.cjs bundle/Drag-Engine-Rust-Offline.html wheel-smoke"),
    ("t16", "d", "render,economy", False, "node runtime/tests/m4-parts.cjs bundle/Drag-Engine-Rust-Offline.html parts-smoke"),
    ("t17", "a", "render,economy", False, "node runtime/tests/m4-session.cjs bundle/Drag-Engine-Rust-Offline.html"),
    ("t18", "a", "render", False, "node runtime/tests/m5-pad.cjs bundle/Drag-Engine-Rust-Offline.html pad-smoke"),
    ("t19", "d", "render,economy", False, "node runtime/tests/m5-slots.cjs bundle/Drag-Engine-Rust-Offline.html"),
    ("t20", "a", "economy", False, "node runtime/tests/m5-fe.cjs bundle/Drag-Engine-Rust-Offline.html fe-smoke"),
    ("t21", "b", "render", False, "node runtime/tests/m6-menu.cjs bundle/Drag-Engine-Rust-Offline.html menu-motion"),
    ("t22", "c", "render,economy", False, "node runtime/tests/m6-workshop.cjs bundle/Drag-Engine-Rust-Offline.html workshop-smoke"),
    ("t23", "d", "render,economy", False, "node runtime/tests/m7-edges.cjs bundle/Drag-Engine-Rust-Offline.html edge-smoke"),
    ("t24", "d", "economy", False, "node runtime/tests/m8-orders.cjs bundle/Drag-Engine-Rust-Offline.html order-smoke delivery"),
    ("t25", "d", "economy", False, "node runtime/tests/m8-orders.cjs bundle/Drag-Engine-Rust-Offline.html order-smoke clutch"),
    ("t26", "a", "economy", False, "node runtime/tests/m8-incompatible.cjs bundle/Drag-Engine-Rust-Offline.html incompatible-smoke"),
    ("t27", "b", "render", False, "node runtime/tests/m13-paint.cjs bundle/Drag-Engine-Rust-Offline.html paint-smoke"),
    ("t28", "a", "render,economy", False, "node runtime/tests/m15-reset.cjs bundle/Drag-Engine-Rust-Offline.html reset-smoke"),
    ("t29", "b", "render", False, "node runtime/tests/m15-vehicle-preview.cjs bundle/Drag-Engine-Rust-Offline.html vehicle-preview-smoke"),
    ("t30", "b", "render,economy", False, "node runtime/tests/m11-back.cjs bundle/Drag-Engine-Rust-Offline.html"),
    ("t31", "a", "render", False, "node runtime/tests/m9-layout.cjs bundle/Drag-Engine-Rust-Offline.html layout-smoke"),
    ("t32", "b", "render", False, "python runtime/tests/check-menu-motion.py menu-motion"),
)

def require(ok, message):
    if not ok:
        raise ValueError(message)

def json_unique(path):
    def unique(pairs):
        out={}
        for k,v in pairs:
            require(k not in out, f'duplicate JSON key {k}')
            out[k]=v
        return out
    return json.loads(path.read_text(), object_pairs_hook=unique)

def expected(plan, reuse, shard):
    require(shard in SHARDS, 'unknown shard')
    require(type(plan) is dict and plan.get('healthy') is True, 'unhealthy scope')
    require(type(reuse) is bool, 'invalid reuse flag')
    for k in ('web','render','economy','comprehensive','release'):
        require(type(plan.get(k)) is bool, f'missing scope {k}')
    require(plan['web'], 'no web smoke requested')
    if reuse:
        require(plan['comprehensive'] and plan['release'] and plan.get('profile')=='quick', 'reuse not comprehensive release')
    return {i: ('success' if s==shard and (short or not reuse) and (plan['comprehensive'] or any(plan[k] for k in scopes.split(','))) else 'skipped') for i,s,scopes,short,_ in TESTS}

def identity(bundle, env):
    sha=subprocess.check_output(['git','rev-parse','HEAD'], text=True).strip()
    tree=subprocess.check_output(['git','rev-parse','HEAD^{tree}'], text=True).strip()
    require(sha==env['GITHUB_SHA'] and re.fullmatch(r'[0-9a-f]{40}',tree), 'wrong checkout')
    require(env['GITHUB_RUN_ID'].isdigit() and env['GITHUB_RUN_ATTEMPT'].isdigit(), 'bad run identity')
    html=bundle/'Drag-Engine-Rust-Offline.html'
    require(html.is_file() and html.stat().st_size>0, 'missing offline build')
    return dict(checkout=sha,tree=tree,run=env['GITHUB_RUN_ID'],attempt=env['GITHUB_RUN_ATTEMPT'],wasm_sha256=hashlib.sha256(html.read_bytes()).hexdigest())

def record(plan, reuse, shard, steps, ident):
    want=expected(plan,reuse,shard)
    require(type(steps) is dict, 'missing actual step outcomes')
    actual={}
    for i in want:
        step=steps.get(i)
        # Actions may omit a step that was not run. Missing selected step never passes.
        if step is None:
            actual[i]='skipped'
        else:
            require(type(step) is dict and step.get('outcome')==step.get('conclusion'), f'overridden step result {i}')
            actual[i]=step.get('outcome')
    return dict(version=1,identity=ident,shard=shard,plan=plan,reuse=reuse,outcomes=actual)

def attempt_number(value):
    require(type(value) is str and re.fullmatch(r'[1-9][0-9]{0,8}', value), 'invalid receipt attempt')
    return int(value)

def shard_job(jobs, shard, run, attempt):
    require(type(jobs) is list, 'invalid jobs response')
    matches=[j for j in jobs if type(j) is dict and j.get('name')==f'web-smoke-shard ({shard})']
    require(len(matches)==1, f'missing/duplicate job for shard {shard}')
    job=matches[0]
    require(str(job.get('run_id'))==run and str(job.get('run_attempt'))==attempt
            and job.get('workflow_name')=='Rust runtime build and gated release'
            and job.get('status')=='completed' and job.get('conclusion')=='success',
            f'unsuccessful or foreign job for shard {shard}')
    require(all(type(job.get(k)) is str and job[k] for k in ('head_sha','started_at','completed_at')),
            'missing job execution identity')
    steps=job.get('steps')
    require(type(steps) is list, 'missing job steps')
    for name in ('Record actual tested shard outcomes','Run actions/upload-artifact@v4'):
        found=[s for s in steps if type(s) is dict and s.get('name')==name]
        require(len(found)==1 and found[0].get('status')=='completed'
                and found[0].get('conclusion')=='success', f'missing successful {name}')
    return job

def prove_inherited(shard, prior, ident, job_history):
    # GitHub clones the successful job metadata into the newer attempt when
    # rerunning only failures. Match the actual execution, not its cloned ID.
    require(type(job_history) is dict, 'missing authenticated attempt history')
    current=shard_job(job_history.get(ident['attempt']),shard,ident['run'],ident['attempt'])
    earlier=shard_job(job_history.get(prior),shard,ident['run'],prior)
    require(all(current[k]==earlier[k] for k in ('head_sha','started_at','completed_at','steps')),
            f'shard {shard} was not inherited from receipt attempt {prior}')

def get_job_history(receipts, ident, env):
    current=attempt_number(ident['attempt'])
    prior=set()
    for r in receipts.values():
        require(type(r) is dict and type(r.get('identity')) is dict,'invalid receipt identity')
        a=r['identity'].get('attempt')
        n=attempt_number(a)
        require(n<=current,'future receipt attempt')
        if n<current:
            prior.add(a)
    if not prior:
        return {}
    repo=env['GITHUB_REPOSITORY']
    require(re.fullmatch(r'[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+',repo), 'invalid repository')
    history={}
    for attempt in sorted(prior|{ident['attempt']}, key=int):
        endpoint=f"repos/{repo}/actions/runs/{ident['run']}/attempts/{attempt}/jobs?per_page=100"
        pages=json.loads(subprocess.check_output(['gh','api','--paginate','--slurp',endpoint],text=True))
        require(type(pages) is list and pages, 'missing authenticated job response')
        jobs=[]
        for page in pages:
            require(type(page) is dict and type(page.get('jobs')) is list, 'invalid job response')
            jobs.extend(page['jobs'])
        require(len(jobs)==pages[0].get('total_count'), 'incomplete job history')
        history[attempt]=jobs
    return history

def verify(receipts, plan, reuse, ident, matrix_result, job_history=None):
    require(matrix_result=='success','browser smoke matrix did not succeed')
    require(set(receipts)==set(SHARDS),'missing/extra browser smoke shard')
    selected=[]
    for shard in SHARDS:
        r=receipts[shard]
        require(type(r) is dict and set(r)=={'version','identity','shard','plan','reuse','outcomes'},'invalid receipt schema')
        require(type(r['version']) is int and r['version']==1 and type(r['identity']) is dict
                and set(r['identity'])==set(ident) and r['shard']==shard
                and r['plan']==plan and r['reuse'] is reuse,'wrong receipt identity')
        origin=r['identity']['attempt']
        require(attempt_number(origin)<=attempt_number(ident['attempt']), 'future receipt attempt')
        require(r['identity']==dict(ident,attempt=origin),'wrong receipt identity')
        if origin!=ident['attempt']:
            prove_inherited(shard,origin,ident,job_history)
        want=expected(plan,reuse,shard)
        require(r['outcomes']==want, f'wrong selected outcomes in shard {shard}: {r["outcomes"]!r}')
        selected.extend(i for i,v in want.items() if v=='success')
    require(len(selected)==len(set(selected)) and selected,'missing or duplicate selected tests')
    return dict(version=1,identity=ident,plan=plan,reuse=reuse,passed=sorted(selected),shards=receipts)

def main():
    p=argparse.ArgumentParser()
    p.add_argument('operation',choices=('record','verify'))
    p.add_argument('--bundle',type=Path,required=True)
    p.add_argument('--input',type=Path)
    p.add_argument('--output',type=Path,required=True)
    a=p.parse_args()
    require(os.environ['SCOPE_RESULT']=='success','scope failed')
    plan=json.loads(os.environ['PLAN_JSON'])
    flag=os.environ['REUSE_FLAG']
    require(flag in ('true','false'),'invalid reuse flag')
    reuse=flag=='true'
    ident=identity(a.bundle,os.environ)
    if a.operation=='record':
        result=record(plan,reuse,os.environ['SHARD'],json.loads(os.environ['STEPS_JSON']),ident)
        a.output.write_text(json.dumps(result,sort_keys=True)+'\n')
        require(result['outcomes']==expected(plan,reuse,result['shard']),'shard did not execute exactly selected tests')
    else:
        paths=list(a.input.iterdir())
        require({x.name for x in paths}=={PREFIX+s for s in SHARDS} and all(x.is_dir() for x in paths),'unexpected artifact set')
        r={s:json_unique(a.input/(PREFIX+s)/'smoke-receipt.json') for s in SHARDS}
        result=verify(r,plan,reuse,ident,os.environ['MATRIX_RESULT'],get_job_history(r,ident,os.environ))
        a.output.write_text(json.dumps(result,sort_keys=True)+'\n')
        print(f"PASS: {len(result['passed'])} exact selected browser test commands across {len(SHARDS)} shards: {', '.join(result['passed'])}")
if __name__=='__main__':
    main()
