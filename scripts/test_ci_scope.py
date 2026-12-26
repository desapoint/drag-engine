#!/usr/bin/env python3
"""Actual path classifier, git-diff, fail-closed summary and workflow wiring tests."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest
from ci_scope import GROUPS, ECONOMY, broad, expected_jobs, git_paths, plan_event, plan_paths, verify_results

ROOT=Path(__file__).resolve().parents[1]
WF=ROOT/'.github/workflows/rust-runtime-preview.yml'
BAL=ROOT/'.github/workflows/balance.yml'


def pr(paths, source='feature/example'):
    return plan_paths(paths,event='pull_request',source=source,ref='refs/pull/7/merge')


def needs_for(p):
    return {'scope':{'result':'success'},**{k:{'result':'success' if v else 'skipped'} for k,v in expected_jobs(p).items()}}


def heredoc(text, marker='PY'):
    pattern=r"python3 - <<'"+marker+r"'\n(.*?)\n\s*"+marker+r"\n"
    matches=re.findall(pattern,text,re.S)
    import textwrap
    return [textwrap.dedent(x) for x in matches]


class Scopes(unittest.TestCase):
    def test_documentation_only(self):
        p=pr(['README.md','docs/new-note.md','runtime/UI-KIT.md','web/mazda3-sprite/README.md'])
        self.assertEqual(p['kind'],'docs');self.assertFalse(any(expected_jobs(p).values()))
        self.assertTrue(verify_results(p,needs_for(p)))
    def test_visual_input_layout(self):
        for path in ['web/roster-sprite/shard-001.bin','runtime/assets/track/road.png','runtime/src/roster_sprite.rs','runtime/src/input.rs','runtime/tests/m59-responsive.cjs','art/mobile-controls/render.py']:
            with self.subTest(path=path):
                p=pr([path]);jobs=expected_jobs(p)
                self.assertEqual(p['kind'],'render');self.assertTrue(all(jobs[j] for j in ['web','windows','web-parity','windows-parity','compare-parity','web-smoke','mobile-touch-smoke']))
                self.assertFalse(jobs['balance']);self.assertFalse(jobs['android']);self.assertFalse(jobs['portable']);self.assertFalse(jobs['web-full-play'])
    def test_physics_mapping(self):
        p=pr(['src/powertrain_clutch.rs']);self.assertEqual(set(p['groups']),{'core','drivetrain','transmission-engineering','manual-strengthening','workshop-parts'})
        self.assertTrue(p['core']);self.assertFalse(p['web']);self.assertFalse(p['android']);self.assertFalse(p['portable'])
        brakes=pr(['src/brake_parts.rs']);self.assertIn('axle-brakes',brakes['groups']);self.assertNotIn('boost-control',brakes['groups'])
    def test_economy_targeted(self):
        p=pr(['src/f_market.rs','src/progression.rs']);self.assertEqual(set(p['groups']),ECONOMY)
        self.assertTrue(p['core'] and p['web'] and p['economy']);self.assertFalse(p['render']);self.assertFalse(p['android']);self.assertFalse(expected_jobs(p)['web-full-play'])
    def test_union_without_global_broadening(self):
        p=pr(['src/powertrain_clutch.rs','web/roster-sprite/shard-001.bin','src/f_market.rs','docs/notes.md'])
        self.assertEqual(set(p['groups']),set(pr(['src/powertrain_clutch.rs'])['groups'])|ECONOMY)
        self.assertTrue(p['core'] and p['render'] and p['economy']);self.assertFalse(p['comprehensive']);self.assertFalse(p['android'])
        mixed=pr(['runtime/src/garage_ui.rs']);self.assertTrue(mixed['render'] and mixed['economy'])
    def test_unknown_and_cross_cutting_are_comprehensive(self):
        for path in ['src/race.rs','src/lib.rs','src/f_browser.rs','src/vehicle_platform.rs','Cargo.lock','runtime/src/journal_storage.rs','runtime/android/smoke.sh','.github/workflows/balance.yml','scripts/ci_scope.py','AGENTS.md','runtime/tests/fixtures/new.json','new-dir/new-file.unknown','web/roster-sprite/future.rs','src/nested/powertrain_clutch.rs']:
            with self.subTest(path=path):
                p=pr([path]);self.assertEqual(p['groups'],list(GROUPS));self.assertTrue(p['comprehensive'] and p['android'] and p['portable'])
    def test_malformed_paths_and_empty_diff_are_broad(self):
        for paths in [None,[],{},[''],['/README.md'],['docs/../src/race.rs'],['docs/a\n.md'],['docs\\a.md'],['./README.md'],[4],['docs//a.md']]:
            with self.subTest(paths=paths): self.assertTrue(pr(paths)['comprehensive'])
    def test_release_and_deep_overrides(self):
        self.assertEqual(len(GROUPS),32);self.assertEqual(len(set(GROUPS)),32)
        for source in ['release/christmas','release','main-integration-preview','main']:
            p=pr(['README.md'],source);self.assertTrue(p['release']);self.assertEqual(p['profile'],'quick');self.assertEqual(p['groups'],list(GROUPS))
        p=plan_paths(['README.md'],event='push',ref='refs/heads/main');self.assertTrue(p['release']);self.assertTrue(p['android']);self.assertEqual(p['groups'],list(GROUPS))
        p=pr(['README.md'],'bal/calibration');self.assertEqual(p['profile'],'full');self.assertEqual(p['groups'],list(GROUPS));self.assertTrue(p['portable'] and p['android'])
        p=pr(['README.md'],'feature/bal/not-prefix');self.assertEqual(p['kind'],'docs')
        self.assertEqual(plan_paths([],event='workflow_dispatch',ref='refs/heads/main',deep=True)['profile'],'full')
        self.assertEqual(plan_paths([],event='workflow_dispatch',ref='refs/heads/feature')['profile'],'quick')
    def test_source_ref_is_not_target_ref(self):
        p=plan_paths(['README.md'],event='pull_request',source='feature',ref='refs/heads/main');self.assertEqual(p['kind'],'docs')
        p=plan_paths(['README.md'],event='pull_request',source='bal/calibration',ref='refs/pull/12/merge');self.assertEqual(p['profile'],'full')
        # A balance PR against its feature branch must remain deep. GitHub's
        # ref is a PR merge ref, not the destination; source controls depth.
        p=plan_event({'pull_request':{'head':{'ref':'bal/calibration'},'base':{'ref':'feature/car'}}},event='pull_request',source='bal/calibration',ref='refs/pull/12/merge',repo=ROOT);self.assertEqual(p['profile'],'full');self.assertEqual(p['groups'],list(GROUPS))
    def test_summary_fail_closed(self):
        for p in [pr(['README.md']),pr(['src/powertrain_clutch.rs']),pr(['src/f_market.rs']),pr(['runtime/src/input.rs']),broad('shared')]:
            needs=needs_for(p);self.assertTrue(verify_results(p,needs))
            for job,required in expected_jobs(p).items():
                altered=json.loads(json.dumps(needs));altered[job]['result']='skipped' if required else 'success';self.assertFalse(verify_results(p,altered))
            altered=dict(needs);altered['scope']={'result':'failure'};self.assertFalse(verify_results(p,altered))
            p=dict(p,healthy=False);self.assertFalse(verify_results(p,needs))


class GitDiff(unittest.TestCase):
    def test_real_git_change_delete_rename_and_bad_refs(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td)
            def git(*args): return subprocess.check_output(['git','-C',td,*args],stderr=subprocess.PIPE,text=True).strip()
            git('init','-q');git('config','user.name','CI Test');git('config','user.email','ci@example.invalid')
            (root/'src').mkdir();(root/'docs').mkdir();(root/'src/powertrain_clutch.rs').write_text('x');(root/'README.md').write_text('readme');git('add','.');git('commit','-qm','base');base=git('rev-parse','HEAD')
            git('mv','src/powertrain_clutch.rs','docs/old.md');(root/'README.md').write_text('changed');git('add','.');git('commit','-qm','rename');head=git('rev-parse','HEAD')
            paths=git_paths(root,base,head,three_dot=True)
            self.assertEqual(set(paths),{'src/powertrain_clutch.rs','docs/old.md','README.md'})
            event={'pull_request':{'base':{'sha':base},'head':{'sha':head,'ref':'feature'}}}
            p=plan_event(event,event='pull_request',source='feature',ref='refs/pull/7/merge',repo=root);self.assertIn('drivetrain',p['groups']);self.assertFalse(p['comprehensive'])
            p=plan_event(event,event='pull_request',source='bal/deep',ref='refs/pull/7/merge',repo=root);self.assertEqual(p['profile'],'full')
            p=plan_event(event,event='pull_request',source='other',ref='refs/pull/7/merge',repo=root);self.assertTrue(p['comprehensive'])
            event['pull_request']['base']['sha']='0'*40
            p=plan_event(event,event='pull_request',source='feature',ref='refs/pull/7/merge',repo=root);self.assertTrue(p['comprehensive'])
            push={'before':base,'after':head,'ref':'refs/heads/gameplay-dev'}
            self.assertFalse(plan_event(push,event='push',ref=push['ref'],source='',repo=root)['comprehensive'])
    def test_invalid_event_files(self):
        for payload in [None,[],{}, {'pull_request':{'base':{},'head':{}}}]:
            self.assertTrue(plan_event(payload,event='pull_request',source='feature',ref='refs/pull/7/merge',repo=ROOT)['comprehensive'])


class Workflow(unittest.TestCase):
    def test_all_matrix_groups_and_publication_gates_preserved(self):
        runtime=WF.read_text();bal=BAL.read_text()
        self.assertEqual(set(re.findall(r"matrix.group == '([^']+)'",bal)),set(GROUPS))
        self.assertIn('balance-summary:',bal);self.assertIn('actual==expected',bal);self.assertIn("MATRIX_RESULT']=='success'",bal)
        self.assertIn('name: Drag Engine CI',runtime);self.assertIn('if: always()',runtime)
        for job in expected_jobs(broad('shared')):
            self.assertRegex(runtime,rf'(?m)^  {re.escape(job)}:')
        for pub in ('publish-release','publish-pages'):
            section=runtime.split(f'  {pub}:\n',1)[1].split('\n  publish-',1)[0]
            self.assertIn("github.ref == 'refs/heads/main'",section);self.assertIn("needs.ci-summary.result == 'success'",section)
            self.assertIn('ci-summary, web, windows, portable, compare-parity, web-smoke, mobile-touch-smoke, android-release-check',section)
            self.assertIn('web-full-play',runtime.split('  ci-summary:\n',1)[1].split('  publish-pages:',1)[0])
        self.assertIn('android-release-check]',runtime.split('  publish-release:\n',1)[1])
        # Real job-specific dependencies and release all-step condition.
        smoke=runtime.split('  web-smoke-shard:\n',1)[1].split('  web-full-play:\n',1)[0]
        for line in smoke.splitlines():
            if line.strip().startswith('- if:'):
                self.assertIn("needs.scope.outputs.comprehensive == 'true'",line)
    def test_cancellation_policy_is_pr_scoped_and_release_safe(self):
        rt=WF.read_text();con=rt.split('concurrency:\n',1)[1].split('jobs:\n',1)[0]
        for marker in ("github.workflow", "github.event_name == 'pull_request'", "github.event.pull_request.number", "github.head_ref", "!startsWith(github.head_ref, 'release/')", "github.head_ref != 'main'", "github.head_ref != 'main-integration-preview'", "github.run_id"):
            self.assertIn(marker,con)
        self.assertNotIn('cancel-in-progress: true',con)
        # Ordinary PR revisions group by PR, protected pushes/dispatches and
        # release PRs are unique and cannot cancel one another.
        def policy(event,source,pr_number,run_id):
            cancel=event=='pull_request' and not source.startswith('release/') and source not in ('release','main','main-integration-preview')
            return ('pr-'+str(pr_number) if cancel else 'protected-'+str(run_id),cancel)
        self.assertEqual(policy('pull_request','feat/x',7,1),policy('pull_request','feat/x',7,2))
        self.assertNotEqual(policy('pull_request','feat/x',7,1),policy('pull_request','feat/x',8,2))
        for event,source in [('pull_request','release/v1'),('push','main'),('workflow_dispatch','main'),('pull_request','main-integration-preview'),('pull_request','main')]:
            self.assertFalse(policy(event,source,7,1)[1]);self.assertNotEqual(policy(event,source,7,1),policy(event,source,7,2))
    def test_real_workflow_finalize_and_summary_scripts(self):
        finalize,summary=heredoc(WF.read_text())[:2]
        with tempfile.TemporaryDirectory() as td:
            temp=Path(td);env=dict(os.environ,RUNNER_TEMP=td,GITHUB_OUTPUT=str(temp/'output'),GITHUB_STEP_SUMMARY=str(temp/'summary'),ALL_GROUPS=json.dumps(list(GROUPS)),SOURCE_BRANCH='feature',GITHUB_EVENT_NAME='pull_request',GITHUB_REF='refs/pull/1/merge',MANUAL_DEEP='false',CHECKOUT_RESULT='success',TEST_RESULT='success',CLASSIFIER_RESULT='success')
            for p in [pr(['README.md']),pr(['runtime/src/input.rs']),pr(['src/powertrain_clutch.rs']),pr(['src/f_market.rs']),broad('shared')]:
                (temp/'ci-plan.json').write_text(json.dumps(p));(temp/'output').write_text('')
                r=subprocess.run([sys.executable,'-c',finalize],env=env,capture_output=True,text=True);self.assertEqual(r.returncode,0,r.stderr)
                parsed=dict(line.split('=',1) for line in (temp/'output').read_text().splitlines());self.assertEqual(json.loads(parsed['plan']),p)
                n=needs_for(p);e=dict(env,PLAN_JSON=parsed['plan'],NEEDS_JSON=json.dumps(n));r=subprocess.run([sys.executable,'-c',summary],env=e,capture_output=True,text=True);self.assertEqual(r.returncode,0,r.stderr)
                summary_text=(temp/'summary').read_text();self.assertIn('Comprehensive candidate validation requested.' if p['comprehensive'] else 'Targeted change validation only',summary_text)
                n['web']={'result':'cancelled'};e['NEEDS_JSON']=json.dumps(n);self.assertNotEqual(subprocess.run([sys.executable,'-c',summary],env=e,capture_output=True).returncode,0)
            # Independent protected-branch/deep validation must reject a
            # syntactically valid docs plan, even if the planner misbehaves.
            for e in (dict(env,SOURCE_BRANCH='bal/deep'),dict(env,SOURCE_BRANCH='release/v1'),dict(env,GITHUB_EVENT_NAME='push',GITHUB_REF='refs/heads/main'),dict(env,GITHUB_EVENT_NAME='workflow_dispatch',GITHUB_REF='refs/heads/feature',MANUAL_DEEP='true')):
                (temp/'ci-plan.json').write_text(json.dumps(pr(['README.md'])));(temp/'output').write_text('')
                r=subprocess.run([sys.executable,'-c',finalize],env=e,capture_output=True,text=True);self.assertEqual(r.returncode,0,r.stderr)
                p=json.loads(dict(line.split('=',1) for line in (temp/'output').read_text().splitlines())['plan']);self.assertTrue(p['comprehensive']);self.assertFalse(p['healthy'])
            # Broken/malformed classifier outputs trigger full matrix and
            # failing aggregate even if all broad gates subsequently pass.
            for failed in (False,True):
                (temp/'ci-plan.json').write_text('{malformed' if not failed else json.dumps(pr(['README.md'])));(temp/'output').write_text('')
                e=dict(env,TEST_RESULT='failure' if failed else 'success')
                r=subprocess.run([sys.executable,'-c',finalize],env=e,capture_output=True,text=True);self.assertEqual(r.returncode,0,r.stderr)
                parsed=dict(line.split('=',1) for line in (temp/'output').read_text().splitlines());p=json.loads(parsed['plan'])
                self.assertTrue(p['comprehensive']);self.assertEqual(p['groups'],list(GROUPS));self.assertFalse(p['healthy'])
                e.update(PLAN_JSON=parsed['plan'],NEEDS_JSON=json.dumps(needs_for(p)));self.assertNotEqual(subprocess.run([sys.executable,'-c',summary],env=e,capture_output=True).returncode,0)
    def test_balance_artifact_coverage_real_workflow_script(self):
        script=heredoc(BAL.read_text(),'PYBALANCE')[0]
        with tempfile.TemporaryDirectory() as td:
            root=Path(td);artifact=root/'selected-balance/Drag-Engine-Balance-core';artifact.mkdir(parents=True);(artifact/'report.md').write_text('passed')
            env=dict(os.environ,EXPECTED_GROUPS='["core"]',MATRIX_RESULT='success',GITHUB_STEP_SUMMARY=str(root/'summary'))
            def run(e): return subprocess.run([sys.executable,'-c',script],cwd=root,env=e,capture_output=True).returncode
            self.assertEqual(run(env),0)
            self.assertNotEqual(run(dict(env,EXPECTED_GROUPS='["core","thermal"]')),0)
            self.assertNotEqual(run(dict(env,MATRIX_RESULT='failure')),0)
            self.assertNotEqual(run(dict(env,EXPECTED_GROUPS='[]')),0)


if __name__=='__main__': unittest.main(verbosity=2)
