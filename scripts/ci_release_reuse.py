#!/usr/bin/env python3
"""Fail-closed reuse of prior, exact-tree comprehensive PR regression evidence.

Only trusted same-repository PRs merged to main can qualify. GitHub API metadata,
immutable artifact digest, independently fetched Git commit/tree and exact policy
identity all matter; no user-supplied run ID, artifact, or skip flag is accepted.
"""
import argparse
import datetime as dt
import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import urllib.error
import urllib.parse
import urllib.request
import zipfile

from ci_scope import GROUPS
from ci_web_smoke import SHARDS, PREFIX

VERSION = 1
WORKFLOW = '.github/workflows/rust-runtime-preview.yml'
ARTIFACT = 'Drag-Engine-CI-Tree-Provenance'
RECORD = 'ci-tree-provenance.json'
MAX_AGE = dt.timedelta(days=7)
HEX = re.compile(r'^[0-9a-f]{40}$')
DIGEST = re.compile(r'^sha256:[0-9a-f]{64}$')
POLICY_PREFIXES = (b'.github/', b'.cargo/', b'scripts/', b'runtime/tests/', b'runtime/android/', b'runtime/web/', b'tools/')
POLICY_FILES = {b'AGENTS.md', b'Cargo.toml', b'Cargo.lock', b'runtime/Cargo.toml', b'runtime/Cargo.lock', b'.gitmodules', b'.gitattributes', b'.gitignore', b'rust-toolchain', b'rust-toolchain.toml'}
REUSED_JOBS = {'balance', 'web-full-play'}
SHORT_JOBS = ['portable tests (all release binaries rebuilt and checked)', 'Windows unit tests (native EXE rebuilt)', 'native/Web parity (four measured scenes rerun)', 'desktop Web smoke (real initial save and reload rerun)', 'mobile Web smoke (real named starter/save/reload/race rerun)']
REQUIRED_JOBS = {'Classify CI scope', 'windows', 'web', 'portable / android-core',
                 'portable / native (ubuntu-latest)', 'portable / native (windows-latest)', 'portable / native (macos-latest)',
                 'android / package (aarch64-linux-android, arm64-v8a)', 'android / package (x86_64-linux-android, x86_64)',
                 'android / emulator', 'android-release-check', 'windows-parity', 'web-parity', 'compare-parity',
                 'mobile-touch-smoke', 'web-smoke', 'web-full-play', 'balance / Verify balance suite coverage', 'Drag Engine CI'}
REQUIRED_JOBS.update('balance / headless (' + g + ')' for g in GROUPS)
REQUIRED_JOBS.update('web-smoke-shard (' + s + ')' for s in SHARDS)
SKIPPED_JOBS = {'core-rust', 'publish-pages', 'publish-release'}
REQUIRED_ARTIFACTS = {'Drag-Engine-Rust-Windows', 'Drag-Engine-Rust-Web', 'Drag-Engine-Native-Parity', 'Drag-Engine-Web-Parity',
                      'Drag-Engine-Parity-Differences', 'Drag-Engine-Mobile-Touch-Smoke', 'Drag-Engine-Race-Smoke', 'Drag-Engine-Full-Playthrough',
                      'Drag-Engine-Android-arm64-v8a', 'Drag-Engine-Android-x86_64', 'Drag-Engine-Android-emulator-evidence',
                      'native-ubuntu-latest', 'native-windows-latest', 'native-macos-latest', ARTIFACT}
REQUIRED_ARTIFACTS.update('Drag-Engine-Balance-' + g for g in GROUPS)
REQUIRED_ARTIFACTS.update(PREFIX + s for s in SHARDS)

class Reject(ValueError):
    pass

def need(condition, reason):
    if not condition:
        raise Reject(reason)

def sha(value):
    need(type(value) is str and HEX.fullmatch(value), 'invalid Git object SHA')
    return value

def number(value):
    need(type(value) is int and value > 0, 'invalid GitHub identity')
    return value

def timestamp(value):
    need(type(value) is str and value.endswith('Z'), 'missing GitHub timestamp')
    return dt.datetime.fromisoformat(value.replace('Z', '+00:00'))

def git(*args, repo='.'):
    return subprocess.check_output(['git', '-C', str(repo), *args], stderr=subprocess.PIPE)

def tree_at(commit, repo='.'):
    return sha(git('rev-parse', sha(commit) + '^{tree}', repo=repo).decode().strip())

def parents_at(commit, repo='.'):
    return [sha(x) for x in git('show', '-s', '--format=%P', sha(commit), repo=repo).decode().split()]

def policy_digest(commit, repo='.'):
    records = git('ls-tree', '-rz', '--full-tree', sha(commit), repo=repo).split(b'\0')
    selected = []
    for r in records:
        if not r: continue
        _, path = r.split(b'\t', 1)
        if path in POLICY_FILES or path.startswith(POLICY_PREFIXES) or path.endswith((b'/Cargo.toml',b'/Cargo.lock',b'/build.rs',b'.yml',b'.yaml',b'.toml',b'.sh',b'.ps1',b'.py',b'.mjs',b'.cjs')): selected.append(r)
    need(bool(selected), 'empty CI policy tree')
    return hashlib.sha256(b'\0'.join(selected)).hexdigest()

def plan_complete(plan):
    return (type(plan) is dict and plan.get('healthy') is True and plan.get('comprehensive') is True
            and plan.get('profile') in ('quick', 'full') and plan.get('groups') == list(GROUPS)
            and all(plan.get(k) is True for k in ('render', 'economy', 'web', 'portable', 'android'))
            and plan.get('core') is False)

def attest(event, env, plan, repo='.'):
    need(env.get('GITHUB_EVENT_NAME') == 'pull_request' and plan_complete(plan), 'not comprehensive PR validation')
    pr = event['pull_request']; repository = event['repository']; rid = number(repository['id']); no = number(pr['number'])
    need(repository['full_name'] == env.get('GITHUB_REPOSITORY') and pr['base']['ref'] == 'main', 'not main PR')
    need(all(p['repo']['id'] == rid and p['repo']['full_name'] == repository['full_name'] for p in (pr['head'], pr['base'])), 'fork or foreign PR')
    need(env.get('GITHUB_REF') == f'refs/pull/{no}/merge' and env.get('GITHUB_RUN_ATTEMPT') == '1', 'not first synthetic merge run')
    checked = sha(git('rev-parse', 'HEAD', repo=repo).decode().strip())
    need(checked == env.get('GITHUB_SHA'), 'checkout differs from GitHub execution SHA')
    head = sha(pr['head']['sha']); base = sha(pr['base']['sha'])
    need(parents_at(checked, repo) == [base, head], 'checkout is not the tested PR merge tree')
    need(not git('status', '--porcelain', '--untracked-files=no', repo=repo), 'tracked checkout changed during scope')
    return dict(version=VERSION, repository=repository['full_name'], repository_id=rid, workflow=WORKFLOW,
                run_id=number(int(env['GITHUB_RUN_ID'])), run_attempt=1, pr_number=no, pr_head=head, pr_base=base,
                source=pr['head']['ref'], target='main', checkout=checked, tree=tree_at(checked, repo),
                policy_sha256=policy_digest(checked, repo), profile=plan['profile'], groups=list(GROUPS))

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None

class GitHub:
    def __init__(self, repo, token):
        need(re.fullmatch(r'[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+', repo or ''), 'invalid API repository')
        need(bool(token), 'GitHub token unavailable')
        self.base = 'https://api.github.com/repos/' + repo
        self.headers = {'Authorization': 'Bearer ' + token, 'Accept': 'application/vnd.github+json', 'User-Agent': 'Drag-Engine-validated-tree', 'X-GitHub-Api-Version': '2022-11-28'}
        self.opener = urllib.request.build_opener(NoRedirect)
    def json(self, path):
        req = urllib.request.Request(self.base + path, headers=self.headers)
        with self.opener.open(req, timeout=15) as response:
            data = response.read(20_000_001)
        need(len(data) <= 20_000_000, 'API metadata too large')
        return json.loads(data)
    def all(self, path, key=None):
        result = []; total = None
        for page in range(1, 11):
            separator = '&' if '?' in path else '?'
            data = self.json(f'{path}{separator}per_page=100&page={page}')
            rows = data if key is None else data[key]
            need(type(rows) is list and len(rows) <= 100, 'invalid API page')
            if key is not None:
                count = data['total_count']
                need(type(count) is int and count >= 0 and (total is None or count == total), 'API page count changed')
                total = count
            result.extend(rows)
            if (total is not None and len(result) == total) or (total is None and len(rows) < 100):
                break
            need(bool(rows) and (total is None or len(result) < total), 'truncated API pages')
        else: raise Reject('API pagination exceeds safe bound')
        if total is not None: need(len(result) == total, 'missing API rows')
        ids = [number(x['id']) for x in result]
        need(len(ids) == len(set(ids)), 'duplicate API rows')
        return result
    def download_record(self, artifact):
        # Never forward the GitHub token to the signed blob location.
        req = urllib.request.Request(self.base + f'/actions/artifacts/{number(artifact["id"])}/zip', headers=self.headers)
        try:
            with self.opener.open(req, timeout=15) as response:
                data = response.read(65537)
        except urllib.error.HTTPError as e:
            need(e.code == 302 and e.headers.get('Location'), 'artifact download unavailable')
            u = urllib.parse.urlsplit(e.headers['Location']); host = u.hostname or ''
            need(u.scheme == 'https' and not u.username and not u.password and (host.endswith('.blob.core.windows.net') or host.endswith('.githubusercontent.com') or host.endswith('.actions.githubusercontent.com')), 'untrusted artifact download host')
            with self.opener.open(urllib.request.Request(u.geturl(), headers={'User-Agent': 'Drag-Engine-validated-tree'}), timeout=15) as response:
                data = response.read(65537)
        need(0 < len(data) <= 65536 and len(data) == artifact['size_in_bytes'], 'provenance ZIP size mismatch')
        need('sha256:' + hashlib.sha256(data).hexdigest() == artifact['digest'], 'provenance ZIP digest mismatch')
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            infos = z.infolist()
            need(len(infos) == 1 and infos[0].filename == RECORD and 0 < infos[0].file_size <= 16384, 'invalid provenance archive')
            return json.loads(z.read(infos[0]))

def check_jobs(jobs, run, merge_time):
    by_name = {j['name']:j for j in jobs}
    need(len(by_name) == len(jobs) and set(by_name) == REQUIRED_JOBS | SKIPPED_JOBS, 'missing, extra or duplicate required PR jobs')
    for name,j in by_name.items():
        need(j['run_id'] == run['id'] and j['run_attempt'] == 1 and j['head_sha'] == run['head_sha'], 'job not from exact run attempt')
        need(j['status'] == 'completed' and j['conclusion'] == ('success' if name in REQUIRED_JOBS else 'skipped'), 'PR job not in required successful state')
        need(timestamp(j['completed_at']) <= merge_time, 'PR job completed after merge')
        if name == 'Classify CI scope':
            step_names = {s['name']:s for s in j['steps']}
            for n in ('Record tested PR Git tree', 'Upload tested PR Git tree'):
                need(n in step_names and step_names[n]['status']=='completed' and step_names[n]['conclusion'] == 'success', 'trusted attestation step missing')
    return by_name

def check_artifacts(artifacts, run, repository_id, now, merge_time):
    by_name = {a['name']:a for a in artifacts}
    need(len(by_name) == len(artifacts) and set(by_name) == REQUIRED_ARTIFACTS, 'required PR artifacts missing, duplicate or unexpected')
    for a in by_name.values():
        w = a['workflow_run']
        need(w['id'] == run['id'] and w['repository_id'] == repository_id and w['head_repository_id'] == repository_id and w['head_sha'] == run['head_sha'] and w['head_branch']==run['head_branch'], 'artifact from wrong run or repository')
        need(a['expired'] is False and timestamp(a['expires_at']) > now and timestamp(a['created_at']) <= merge_time, 'expired or late artifact evidence')
        need(type(a['size_in_bytes']) is int and a['size_in_bytes'] > 0 and type(a['digest']) is str and DIGEST.fullmatch(a['digest']), 'artifact integrity metadata unavailable')
    return by_name[ARTIFACT]

def verify_main(api, event, env, repo='.', now=None):
    """Return trusted provenance, or raise. Caller translates every failure to full gate."""
    now = now or dt.datetime.now(dt.timezone.utc)
    need(env.get('GITHUB_EVENT_NAME') == 'push' and env.get('GITHUB_REF') == 'refs/heads/main' and event.get('ref') == 'refs/heads/main', 'only main push can reuse')
    need(env.get('GITHUB_RUN_ATTEMPT') == '1' and event.get('forced') is False and event.get('deleted') is False and event.get('created') is False, 'not ordinary main update')
    repository = event['repository']; rid = number(repository['id']); name = repository['full_name']
    need(name == env.get('GITHUB_REPOSITORY'), 'wrong event repository')
    before = sha(event['before']); after = sha(event['after'])
    need(after == env.get('GITHUB_SHA') == git('rev-parse','HEAD',repo=repo).decode().strip(), 'main checkout SHA mismatch')
    need(not git('status','--porcelain','--untracked-files=no',repo=repo), 'tracked checkout changed')
    parents = parents_at(after, repo)
    need(len(parents) in (1,2) and parents[0] == before, 'main push is not a single adjacent merge/squash')
    tree = tree_at(after, repo); policy = policy_digest(after, repo)
    need(policy == policy_digest(before, repo), 'CI/build/test policy changed; run full regression')
    associated = api.all(f'/commits/{after}/pulls')
    candidates = [p for p in associated if p.get('merge_commit_sha') == after and p.get('merged_at')]
    need(len(candidates) == 1, 'no unique merged PR associated with exact main commit')
    pr = api.json(f'/pulls/{number(candidates[0]["number"])}')
    need(pr['id'] == candidates[0]['id'] and pr['state'] == 'closed' and pr['merged'] is True and pr['merge_commit_sha'] == after, 'not a merged PR for exact main SHA')
    need(pr['base']['ref'] == 'main' and all(side['repo']['id'] == rid and side['repo']['full_name'] == name for side in (pr['head'],pr['base'])), 'foreign/fork or wrong target')
    head = sha(pr['head']['sha']); merge_time = timestamp(pr['merged_at']); need(dt.timedelta(0) <= now-merge_time <= MAX_AGE, 'merge timestamp stale/invalid')
    if len(parents)==2: need(parents[1]==head, 'merge parent is not PR head')
    workflow = api.json('/actions/workflows/rust-runtime-preview.yml')
    need(workflow['path'] == WORKFLOW and workflow['state'] == 'active', 'trusted workflow not active')
    wid = number(workflow['id'])
    runs = api.all(f'/actions/workflows/{wid}/runs?event=pull_request&head_sha={head}', 'workflow_runs')
    # Freshest eligible successful run; any new failed/cancelled/incomplete run
    # for that exact head after the candidate must fail closed, not cherry-pick.
    runs = sorted(runs,key=lambda r: timestamp(r['created_at']),reverse=True)
    need(bool(runs), 'no PR run for exact head')
    need(len(runs)==1 or timestamp(runs[0]['created_at'])>timestamp(runs[1]['created_at']), 'ambiguous latest PR run')
    run=api.json(f'/actions/runs/{number(runs[0]["id"])}')
    need(run['id']==runs[0]['id'] and run['workflow_id']==wid and run['path']==WORKFLOW and run['head_sha']==head and run['event']=='pull_request', 'wrong workflow/run association')
    need(run['head_repository']['id']==rid and run['head_repository']['full_name']==name and run['repository']['id']==rid and run['repository']['full_name']==name and run['head_branch']==pr['head']['ref'], 'wrong run repository or branch')
    need(run['status']=='completed' and run['conclusion']=='success' and run['run_attempt']==1, 'latest PR run not complete first-attempt success')
    need(timestamp(run['created_at']) <= timestamp(run['updated_at']) <= merge_time and dt.timedelta(0)<=now-timestamp(run['updated_at'])<=MAX_AGE, 'run not fresh and completed before merge')
    # GitHub sometimes empties run.pull_requests after the PR is merged. When
    # present they must agree; association is independently verified above and
    # via the trusted attestation and exact Git merge parents below.
    if run.get('pull_requests'):
        need(any(p['number']==pr['number'] and p['head']['sha']==head and p['base']['ref']=='main' for p in run['pull_requests']), 'run PR association mismatch')
    jobs=api.all(f'/actions/runs/{run["id"]}/attempts/1/jobs','jobs'); check_jobs(jobs,run,merge_time)
    artifacts=api.all(f'/actions/runs/{run["id"]}/artifacts','artifacts'); artifact=check_artifacts(artifacts,run,rid,now,merge_time)
    proof=api.download_record(artifact)
    expected=dict(version=VERSION,repository=name,repository_id=rid,workflow=WORKFLOW,run_id=run['id'],run_attempt=1,
                  pr_number=pr['number'],pr_head=head,pr_base=before,source=pr['head']['ref'],target='main',tree=tree,
                  policy_sha256=policy,profile=proof.get('profile'),groups=list(GROUPS),checkout=proof.get('checkout'))
    need(proof==expected and proof['profile'] in ('quick','full'), 'trusted scope attestation does not match exact main tree/policy/PR')
    tested = sha(proof['checkout'])
    # The record alone is not authority: independently query GitHub's immutable
    # commit object and verify its real parent identities and full Git tree.
    commit=api.json(f'/git/commits/{tested}')
    need(commit['sha']==tested and commit['tree']['sha']==tree and [p['sha'] for p in commit['parents']]==[before,head], 'actual tested Git merge commit/tree mismatch')
    return dict(verified=True, reason='Trusted comprehensive same-tree PR validation', main_commit=after, run_id=run['id'], run_attempt=1,
                pr_number=pr['number'], checkout=tested, tree=tree, profile=proof['profile'], policy_sha256=policy)

def fallback(reason):
    # Do not put arbitrary API payloads, signed URLs or secrets in logs/outputs.
    return {'verified':False,'reason':reason}

def run_discovery(args):
    env=os.environ
    result=fallback('Prior-tree reuse is main-push only')
    if env.get('GITHUB_EVENT_NAME')=='push' and env.get('GITHUB_REF')=='refs/heads/main':
        try:
            event=json.loads(Path(env['GITHUB_EVENT_PATH']).read_text()); api=GitHub(env.get('GITHUB_REPOSITORY'),env.get('GH_TOKEN'))
            result=verify_main(api,event,env,args.repo)
        except Reject as e: result=fallback(str(e))
        except Exception as e: result=fallback('Evidence unavailable or invalid: '+type(e).__name__)
    print(json.dumps(result,sort_keys=True))
    Path(args.output).write_text(json.dumps(result)+'\n')

def main():
    p=argparse.ArgumentParser(); p.add_argument('mode',choices=('attest','discover')); p.add_argument('--repo',default='.'); p.add_argument('--output',required=True); p.add_argument('--plan'); a=p.parse_args()
    if a.mode=='discover': run_discovery(a); return
    try:
        Path(a.output).unlink(missing_ok=True)
        event=json.loads(Path(os.environ['GITHUB_EVENT_PATH']).read_text()); plan=json.loads(Path(a.plan).read_text())
        proof=attest(event,os.environ,plan,a.repo); Path(a.output).write_text(json.dumps(proof,sort_keys=True)+'\n'); print('Recorded exact checked-out PR merge commit and tree.')
    except Reject as e: print('No reuse attestation: '+str(e))
    except Exception as e: print('No reuse attestation: '+type(e).__name__)

if __name__=='__main__': main()
