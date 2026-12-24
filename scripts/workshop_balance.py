#!/usr/bin/env python3
"""Paired workshop-economy regression with actual accepted career actions.

Technical caps and blocked policies are unresolved, not game defeats.
The prices in the current catalogue are synthetic game credits.
This probe never modifies game state to force wins or grant free parts.
"""
import argparse
import collections
import csv
import io
import json
import os
from pathlib import Path
import statistics
import subprocess
from concurrent.futures import ThreadPoolExecutor

MODES = {"0":"Legacy (no labor)", "1":"Paid / wait for active car", "2":"DIY when qualified / wait", "3":"Paid / race with other car"}
DIFFS = {"0":"Easy", "1":"Normal", "2":"Hard"}
POLICIES = {"14":"Rush", "15":"Prepared", "22":"Random", "70":"Budget-aware rush"}
TRUE_LOSSES = {"lost", "route_loss"}
FAMILIES = ("engine","gearbox","clutch","tires","fluids","brakes","induction","pump","injectors","radiator","oilcooler","intercooler","flywheel","differential")


def cohort(binary, seed, count, difficulty, assists, policies, modes, metas, limit):
    env = dict(os.environ, BALANCE_DIFFICULTIES=str(difficulty), BALANCE_ASSISTS=str(assists),
               BALANCE_WORKSHOP_MODES=modes, BALANCE_METAS=metas,
               BALANCE_RACE_LIMIT=str(limit), BALANCE_DECISION_LIMIT="3500",
               BALANCE_DRIVER_PROFILE="reference", BALANCE_DRIVER_XP="0")
    raw = subprocess.check_output([str(binary), "--workshop", str(count), str(seed), policies],
                                  env=env, text=True)
    return list(csv.DictReader(io.StringIO(raw)))


def category(row):
    return "win" if row["outcome"] == "win" else "loss" if row["outcome"] in TRUE_LOSSES else "unresolved"


def summarize(rows):
    groups = collections.defaultdict(list)
    paired = collections.defaultdict(dict)
    for r in rows:
        groups[(r["difficulty"],r["policy"],r["mode"])].append(r)
        key = (r["difficulty"],r["policy"],r["seed"],r["assists"],r["meta"])
        assert r["mode"] not in paired[key], f"duplicate matched observation: {key}"
        paired[key][r["mode"]] = r
        assert int(r["balance_error"]) == 0, f"cash accounting discrepancy: {key}"
        assert int(r["gross_income"])+int(r.get("starting_cash",24))-int(r["gross_spend"]) == int(r["ending_cash"])
        assert int(r["purchase_spend"]) == sum(int(r[f"{f}_purchase"]) for f in FAMILIES)
        assert int(r["labor_spend"]) == sum(int(r[f"{f}_labor"]) for f in FAMILIES)
        if r["mode"]=="0": assert int(r["labor_spend"])==int(r["paid_fits"])==int(r["diy_fits"])==0
        if r["mode"] in ("1","3"): assert int(r["diy_fits"])==0
        if r["mode"]=="1": assert int(r["service_wait_ticks"])==int(r["service_ticks"])
    report=[]
    for key,batch in sorted(groups.items()):
        diff,policy,mode=key
        outcomes=collections.Counter(category(r) for r in batch)
        median=lambda col:statistics.median(float(r[col]) for r in batch)
        wins=outcomes["win"];lost=outcomes["loss"];n=len(batch)
        comparison=collections.Counter()
        for r in batch:
            baseline=paired[(diff,policy,r["seed"],r["assists"],r["meta"])].get("0")
            if baseline is not None: comparison[f"{category(baseline)}→{category(r)}"]+=1
        report.append(dict(difficulty=diff,policy=policy,mode=mode,count=n,wins=wins,losses=lost,unresolved=n-wins-lost,
            outcomes=dict(collections.Counter(r["outcome"] for r in batch)),median_races=median("races"),median_days=median("days"),
            median_purchase=median("purchase_spend"),median_labor=median("labor_spend"),median_cash=median("ending_cash"),median_income=median("gross_income"),median_total_spend=median("gross_spend"),
            median_service_ticks=median("service_ticks"),median_wait_ticks=median("service_wait_ticks"),
            paid_fits=sum(int(r["paid_fits"]) for r in batch),diy_fits=sum(int(r["diy_fits"]) for r in batch),
            failed_fits=sum(int(r["fit_denied"]) for r in batch),fleet_switches=sum(int(r["fleet_switches"]) for r in batch),
            matched_deltas=dict(comparison)))
    family={}
    for m in sorted({r["mode"] for r in rows}):
        selected=[r for r in rows if r["mode"]==m]
        family[m]={f:{"buys":sum(int(r[f"{f}_buys"]) for r in selected),"purchase":sum(int(r[f"{f}_purchase"]) for r in selected),
                      "labor":sum(int(r[f"{f}_labor"]) for r in selected)} for f in FAMILIES}
    mode_meta=[]
    for diff,policy,mode in sorted(groups):
        for meta in sorted({r["meta"] for r in groups[(diff,policy,mode)]}):
            cohort_rows=[r for r in groups[(diff,policy,mode)] if r["meta"]==meta]
            c=collections.Counter(category(r) for r in cohort_rows)
            mode_meta.append(dict(difficulty=diff,policy=policy,mode=mode,meta=meta,count=len(cohort_rows),wins=c["win"],losses=c["loss"],unresolved=c["unresolved"],
                                  median_days=statistics.median(float(r["days"]) for r in cohort_rows)))
    reviews=[];compared=0
    for mode in ("1","2","3"):
        rush=next((g for g in report if g["difficulty"]=="0" and g["policy"]=="14" and g["mode"]==mode),None)
        prep=next((g for g in report if g["difficulty"]=="0" and g["policy"]=="15" and g["mode"]==mode),None)
        if rush and prep:
            compared+=1
            n=rush["count"];pct=rush["wins"]/n if n else 0
            if not 0.45<=pct<=0.85:reviews.append(f"Mode {mode}: Easy rushed outside broad 45–85% review band ({pct:.1%})")
            if prep["wins"]/prep["count"]<=pct:reviews.append(f"Mode {mode}: preparation did not improve observed wins")
    return {"observations":len(rows),"groups":report,"by_meta":mode_meta,"family":family,"review_required":reviews,"comparable_easy_pairs":compared}


def render(result):
    lines=["## Matched early workshop economy", "", "|Difficulty|Strategy|Workshop|W/L/U|Median days|Parts cr|Labor cr|",
           "|---|---|---|---:|---:|---:|---:|"]
    for g in result["groups"]:
        lines.append(f"|{DIFFS[g['difficulty']]}|{POLICIES.get(g['policy'],g['policy'])}|{MODES[g['mode']]}|{g['wins']}/{g['losses']}/{g['unresolved']}|{g['median_days']:.1f}|{g['median_purchase']:.0f}|{g['median_labor']:.0f}|")
    lines += ["", "### Review flags (development gate, no automatic win adjustment)"]+([f"- {r}" for r in result["review_required"]] or ["- No broad Easy guard flag in this sample." if result["comparable_easy_pairs"] else "- No comparable Easy rush/prepared pair in this sample."])
    lines+=["", "W = true victory; L = terminal defeat; U = unresolved, including technical caps and non-terminal blocked policies.",
            "Median spend includes runs that end early. Inspect matched seed transitions rather than assuming lower spend is better.",
            "No outcome is forced. Modes 0–2 can still own/switch cars; only mode 3 opportunistically races another car while the active car is serviced. Current catalog only; unimplemented parts require another pass before publication."]
    return "\n".join(lines)+"\n"


def main():
    p=argparse.ArgumentParser()
    p.add_argument("--output",default="balance-results/workshop-economy")
    p.add_argument("--binary",default="target/release/examples/balance_campaign")
    p.add_argument("--profile",choices=("quick","full"),default="quick")
    p.add_argument("--workers",type=int,default=4)
    p.add_argument("--input",nargs="+",help="summarize existing CSV shards instead of running")
    args=p.parse_args()
    out=Path(args.output);out.mkdir(parents=True,exist_ok=True)
    if args.input:
        rows=[r for file in args.input for r in csv.DictReader(open(file))]
    else:
        binary=Path(args.binary).resolve()
        if not binary.exists():
            subprocess.run(["cargo","build","--locked","--release","--example","balance_campaign"],check=True)
        # Quick: 2 independent seeds × all difficulties/control/meta × 4
        # strategies × 4 modes = 384 observations. Full expands holdouts.
        count=2 if args.profile=="quick" else 8
        jobs=[(binary,start,count,d,a,"14,15,22,70","0,1,2,3","0,1",350)
              for start in ([25100] if args.profile=="quick" else [25100,25108])
              for d in (0,1,2) for a in (0,3)]
        with ThreadPoolExecutor(max_workers=args.workers) as pool:
            futures=[pool.submit(cohort,*j) for j in jobs]
            rows=[r for job in futures for r in job.result()]
        assert len(rows)==len(jobs)*count*4*4*2, "incomplete campaign matrix"
    result=summarize(rows)
    with (out/"attempts.csv").open("w",newline="") as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
    (out/"summary.json").write_text(json.dumps(result,indent=2)+"\n")
    (out/"report.md").write_text(render(result))
    print(render(result))
    # These are hard transactional invariants, not win-rate manipulation.
    # Review actual results before activating the new economy in retail UI.
    assert result["observations"]>0


if __name__=="__main__":
    main()
