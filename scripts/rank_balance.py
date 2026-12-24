#!/usr/bin/env python3
"""Repeatable rank-level balance diagnostics for actual campaign API runs.

Each input CSV corresponds to an identical-stem RANK_TRACE log. Technical
caps/blocking are not losses. Report actual pass margins, not predicted win odds.
"""
import argparse
import collections as C
import csv
from pathlib import Path
import re
import statistics as S

RANKS = ('?', 'F','E','D','C','B','A','S','Final')
DIFFS = ('Easy','Normal','Hard')
POLICIES = {'14':'Rush','15':'Strict prepared','23':'Adaptive prepared','22':'Random','24':'F ceiling','25':'Auto ceiling','29':'No perks'}
MODES = ('Legacy','Paid','DIY','Fleet')
TRUE_LOSSES = {'lost','route_loss'}
FILE = re.compile(r'(reference|average|novice)-d([012])-a([03])-m([0-3])-s(\d+)(-one)?$')
def median(xs):
    return S.median(xs) if xs else None
def fmt(x):
    return '—' if x is None else f'{x:.2f}'
def category(r):
    return 'W' if r['outcome']=='win' else 'L' if r['outcome'] in TRUE_LOSSES else 'U'
def load(out):
    runs=[]; passes=[]; keys=set()
    for f in sorted(out.glob('*.csv')):
        match=FILE.fullmatch(f.stem)
        if not match: continue
        profile,diff,assists,mode,start,single=match.groups()
        cohort=start+(' single' if single else '')
        data=list(csv.DictReader(f.open()))
        if not data: raise ValueError(f'empty {f}')
        batch={}
        for r in data:
            key=tuple(int(r[x]) for x in ('mode','seed','difficulty','assists','policy','meta'))
            assert key[0]==int(mode) and key[2]==int(diff) and key[3]==int(assists)
            assert (profile,cohort,key) not in keys
            keys.add((profile,cohort,key))
            assert int(r['balance_error'])==0
            assert int(r['starting_cash'])+int(r['gross_income'])-int(r['gross_spend'])==int(r['ending_cash'])
            if 'mechanical_fouls' in r: r['driver_fouls']=r.pop('mechanical_fouls')
            r.update(profile=profile,cohort=cohort,single_car=bool(single))
            batch[key]=r
            runs.append(r)
        active=None; count=0; seen=set()
        for line in f.with_suffix('.trace').open():
            v=line.rstrip().split(',')
            if v[0]=='RANK_RUN':
                assert active is None
                key=tuple(map(int,v[1:])); assert key in batch and key not in seen
                active=batch[key]; count=0;seen.add(key)
            elif v[0]=='RANK_PASS':
                assert active is not None
                race,rank,bracket,kind,won=map(int,v[1:6])
                et,rival,estimate=map(float,v[6:9])
                foul,condition,cash_before,cash_after=map(int,v[9:13])
                count+=1;assert race==count
                assert 0<=rank<=7 and 1<=bracket<=8 and kind in (0,1,2)
                passes.append(dict(profile=profile,cohort=cohort,mode=mode,seed=active['seed'],difficulty=diff,assists=assists,policy=active['policy'],meta=active['meta'],race=race,rank=rank,bracket=bracket,kind=kind,won=won,et=et,rival=rival,estimate=estimate,foul=foul,condition=condition,cash_before=cash_before,cash_after=cash_after,margin=rival-et,estimate_delta=et-estimate))
            elif v[0]=='RANK_END':
                assert active is not None
                assert (v[1],v[2],v[3],v[4],v[5],v[6])==tuple(active[x] for x in ('outcome','rank','highest_unlocked','medals','races','ending_cash'))
                assert count==int(active['races'])
                active=None
        assert active is None and seen==set(batch), f'incomplete trace: {f}'
    return runs,passes
def summarize(runs,passes,out):
    if not runs: raise ValueError('no runs')
    def write(name,rows):
        with (out/name).open('w') as f:
            w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
    write('rank-runs.csv',runs);write('rank-passes.csv',passes)
    groups=C.defaultdict(list)
    for r in runs: groups[(r['cohort'],r['profile'],r['difficulty'],r['policy'],r['mode'])].append(r)
    summary=[]
    for (c,p,d,pol,m),rr in sorted(groups.items()):
        counts=C.Counter(map(category,rr))
        summary.append(dict(cohort=c,profile=p,difficulty=d,policy=pol,mode=m,count=len(rr),wins=counts['W'],losses=counts['L'],unresolved=counts['U'],
           median_days=median([float(r['days']) for r in rr]),median_races=median([int(r['races']) for r in rr]),median_parts=median([int(r['purchase_spend']) for r in rr]),median_labor=median([int(r['labor_spend']) for r in rr]),median_income=median([int(r['gross_income']) for r in rr]),median_jobs=median([int(r['job_income']) for r in rr]),median_perks=median([int(r['perk_purchases']) for r in rr]),median_lower=median([int(r['lower_rank_passes']) for r in rr]),median_unlocked=median([int(r['highest_unlocked']) for r in rr]),outcomes='; '.join(f'{k}:{v}' for k,v in sorted(C.Counter(r['outcome'] for r in rr).items()))))
    write('rank-summary.csv',summary)
    detailed=C.defaultdict(list)
    for r in runs: detailed[(r['cohort'],r['profile'],r['difficulty'],r['assists'],r['policy'],r['mode'],r['meta'])].append(r)
    write('rank-by-controls-meta.csv',[dict(cohort=k[0],profile=k[1],difficulty=k[2],assists=k[3],policy=k[4],mode=k[5],meta=k[6],count=len(rr),wins=sum(category(r)=='W' for r in rr),losses=sum(category(r)=='L' for r in rr),unresolved=sum(category(r)=='U' for r in rr),median_races=median([int(r['races']) for r in rr]),median_days=median([float(r['days']) for r in rr]),median_part_spend=median([int(r['purchase_spend']) for r in rr]),median_labor=median([int(r['labor_spend']) for r in rr]),median_perks=median([int(r['perk_purchases']) for r in rr])) for k,rr in sorted(detailed.items())])
    identity=('cohort','profile','mode','seed','difficulty','assists','policy','meta')
    last={tuple(str(x[f]) for f in identity):x for x in passes}
    endings=[]
    for r in runs:
        p=last.get(tuple(str(r[f]) for f in identity))
        endings.append(dict(**{k:r[k] for k in identity},outcome=r['outcome'],race_count=r['races'],highest_unlocked=r['highest_unlocked'],vehicle_rank=r['rank'],last_bracket=p['bracket'] if p else '',last_kind=p['kind'] if p else '',last_margin=p['margin'] if p else '',last_foul=p['foul'] if p else '',last_health=p['condition'] if p else ''))
    write('rank-endings.csv',endings)
    pg=C.defaultdict(list)
    for p in passes: pg[(p['cohort'],p['profile'],p['difficulty'],p['policy'],p['mode'],p['kind'],p['bracket'])].append(p)
    margins=[]
    for (co,profile,d,pol,m,kind,b),pp in sorted(pg.items()):
        valid=[x for x in pp if x['et']>0 and x['rival']>0 and x['foul']==0]
        margins.append(dict(cohort=co,profile=profile,difficulty=d,policy=pol,mode=m,kind=kind,bracket=b,passes=len(pp),wins=sum(x['won'] for x in pp),mechanical_dnfs=sum(x['foul']==4 for x in pp),driver_fouls=sum(x['foul'] not in (0,4) for x in pp),median_margin=median([x['margin'] for x in valid]),median_estimate_delta=median([x['estimate_delta'] for x in valid]),median_condition=median([x['condition'] for x in pp])))
    write('rank-margins.csv',margins)
    # Matched difficulty/mode comparisons, not independent aggregate rates.
    paired=C.defaultdict(dict)
    for r in runs: paired[(r['cohort'],r['profile'],r['difficulty'],r['assists'],r['policy'],r['seed'],r['meta'])][r['mode']]=r
    comparisons=C.defaultdict(C.Counter)
    for key,rr in paired.items():
        if '0' not in rr: continue
        for m,row in rr.items():
            if m!='0': comparisons[key[:3]+(key[4],m)][category(rr['0'])+'→'+category(row)]+=1
    write('paired.csv',[dict(cohort=k[0],profile=k[1],difficulty=k[2],policy=k[3],mode=k[4],**{a+'→'+b:cnt[a+'→'+b] for a in 'WLU' for b in 'WLU'}) for k,cnt in sorted(comparisons.items())])
    lines=['# Rank-level balance diagnostic',f'{len(runs)} matched run observations; {len(passes)} actual passes. W/L/U = win, genuine terminal loss, unresolved (technical cap or blocked policy). Prices are game credits, days simulated.','', '|Cohort|Driver|Difficulty|Policy|Workshop|W/L/U|Median races|Parts|Labor|Days|', '|---|---|---|---|---|---:|---:|---:|---:|---:|']
    for x in summary: lines.append(f"|{x['cohort']}|{x['profile']}|{DIFFS[int(x['difficulty'])]}|{POLICIES.get(x['policy'],x['policy'])}|{MODES[int(x['mode'])]}|{x['wins']}/{x['losses']}/{x['unresolved']}|{fmt(x['median_races'])}|{fmt(x['median_parts'])}|{fmt(x['median_labor'])}|{fmt(x['median_days'])}|")
    lines+=['','Read rank-margins.csv for pass margins by opponent bracket. Positive margin = faster than opponent. Fouls and missing ET excluded from margin medians, but included in pass/outcome totals. See paired.csv for exact matched differences. Champion and route bracket are distinguished from vehicle rating.']
    (out/'rank-report.md').write_text('\n'.join(lines)+'\n')
def compare_variant(runs, baseline, out):
    fields=('cohort','profile','mode','seed','difficulty','assists','policy','meta')
    key=lambda r:tuple(r[k] for k in fields)
    base={key(r):r for r in baseline}
    assert len(base)==len(baseline)
    groups=C.defaultdict(list)
    for r in runs:
        other=base.get(key(r))
        if other is None: raise ValueError(f'no matched baseline for {key(r)}')
        groups[(r['cohort'],r['profile'],r['difficulty'],r['policy'])].append((other,r))
    result=[]
    for k,rr in sorted(groups.items()):
        before=C.Counter(category(b) for b,c in rr);after=C.Counter(category(c) for b,c in rr)
        changes=C.Counter(category(b)+'→'+category(c) for b,c in rr)
        both=[(b,c) for b,c in rr if category(b)==category(c)=='W']
        result.append(dict(cohort=k[0],profile=k[1],difficulty=k[2],policy=k[3],count=len(rr),baseline_W=before['W'],baseline_L=before['L'],baseline_U=before['U'],candidate_W=after['W'],candidate_L=after['L'],candidate_U=after['U'],median_races_baseline=median([int(b['races']) for b,c in rr]),median_races_candidate=median([int(c['races']) for b,c in rr]),both_clear=len(both),paired_clear_days_delta=median([float(c['days'])-float(b['days']) for b,c in both]),**{a+'→'+b:changes[a+'→'+b] for a in 'WLU' for b in 'WLU'}))
    with (out/'variant-paired.csv').open('w') as f:
        w=csv.DictWriter(f,fieldnames=list(result[0]));w.writeheader();w.writerows(result)
    return result

if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('directory',type=Path);ap.add_argument('--compare',type=Path,help='Baseline directory with the same matched run identities');args=ap.parse_args()
    runs,passes=load(args.directory)
    summarize(runs,passes,args.directory)
    if args.compare:
        with (args.compare/'rank-runs.csv').open() as f: baseline=list(csv.DictReader(f))
        compare_variant(runs,baseline,args.directory)
