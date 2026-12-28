#!/usr/bin/env python3
"""Matched DollarV1 roster test using the real accepted campaign actions.

The default game and old journal policy are untouched. Candidate tuning uses
seed 450; CI holdouts are fixed independently. Censored runs are unresolved.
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

DIFFICULTIES = (0, 1, 2)
POLICIES = (18, 22)
SEEDS = {"quick": (451,), "full": (451, 452)}
OUTCOMES = {"won", "lost", "immobilized", "censored"}
FLAGS = dict(BALANCE_CURRENT="1", BALANCE_DOLLARS="1",
             BALANCE_RACE_FIRST="1", BALANCE_WEAR="1", BALANCE_PIT="1")
# Strategies use only real accepted game actions. Prepared drivers can select
# appropriate preventive maintenance, reserves, medals and a lateral upgrade.
# Rushed drivers may retry an edition after demonstrating improved pace.
POLICY_FLAGS = {
    18: dict(BALANCE_RISK_SERVICE="1", BALANCE_CAREFUL_PURCHASE="1",
             BALANCE_CAREFUL_RESERVE="1", BALANCE_MEDAL_FIRST="1",
             BALANCE_LATERAL_UPGRADE="1"),
    22: dict(BALANCE_RETRY_PACE="1"),
}
CASH_FIELDS = ("start_cash", "final_cash", "cash_earned", "cash_spent",
               "parts_spent", "service_spent", "fuel_spent",
               "vehicles_spent", "jobs_earned")
COUNT_FIELDS = ("races", "race_wins", "jobs", "part_fits", "services",
                "fleet_buys", "prize_claims", "highest_vehicle_class")


def run_cohort(binary, seed, difficulty, policy):
    env = {k: v for k, v in os.environ.items() if not k.startswith("BALANCE_")}
    env.update(FLAGS, BALANCE_FIRST_SEED=str(seed))
    env.update(POLICY_FLAGS[policy])
    result = subprocess.run([str(binary), "1", "0", str(difficulty), str(policy)],
                            env=env, capture_output=True, text=True, check=True)
    if "Cash units: DollarV1" not in result.stderr:
        raise ValueError("DollarV1 selection was not witnessed")
    return list(csv.DictReader(io.StringIO(result.stdout)))


def validate(rows, seeds):
    expected_seeds = set(seeds)
    grouped = collections.defaultdict(set)
    roster = collections.defaultdict(set)
    for r in rows:
        seed, model, difficulty, policy = (int(r[k]) for k in
                                            ("seed", "model", "difficulty", "policy"))
        meta = r["meta"]
        if (seed not in expected_seeds or difficulty not in DIFFICULTIES
                or policy not in POLICIES or meta not in ("false", "true")
                or r["assists"] != "3" or r["opening_mode"] != "0"):
            raise ValueError(f"unexpected cohort {seed, model, difficulty, policy, meta}")
        config = (difficulty, policy, meta)
        if config in grouped[seed, model]:
            raise ValueError(f"duplicate attempt {seed, model, config}")
        grouped[seed, model].add(config)
        roster[seed].add(model)
        values = {k: int(r[k]) for k in CASH_FIELDS + COUNT_FIELDS}
        if min(values.values()) < 0 or values["race_wins"] > values["races"]:
            raise ValueError(f"invalid counts or cash {seed, model, config}")
        if not 1500 <= values["start_cash"] < 10000:
            raise ValueError("starter price/reserve is outside the documented dollar budget")
        if values["start_cash"] + values["cash_earned"] != values["final_cash"] + values["cash_spent"]:
            raise ValueError("cash ledger mismatch")
        if (sum(values[k] for k in CASH_FIELDS[4:8]) > values["cash_spent"]
                or values["jobs_earned"] > values["cash_earned"]):
            raise ValueError("cash flow categories exceed the ledger")
        if r["outcome"] not in OUTCOMES:
            raise ValueError(f"unexpected runtime termination {r['outcome']}")
        if r["outcome"] == "won" and (values["highest_vehicle_class"] < 3
                or values["fleet_buys"] + values["prize_claims"] == 0):
            raise ValueError("victory bypassed mandatory vehicle acquisition")
    expected = {(d, p, m) for d in DIFFICULTIES for p in POLICIES
                for m in ("false", "true")}
    if set(roster) != expected_seeds or len(rows) != len(seeds)*72:
        raise ValueError("missing/extra attempts")
    for seed, models in roster.items():
        if len(models) != 6 or not {1, 39}.issubset(models):
            raise ValueError(f"starter roster coverage invalid: {seed}: {models}")
        # Every scenario has exactly the same selected starter roster.
        for model in models:
            if grouped[seed, model] != expected:
                raise ValueError(f"unmatched cohort: {seed}, {model}")


def summarize(rows):
    result = {}
    for d in DIFFICULTIES:
        for p in POLICIES:
            selected = [r for r in rows if int(r["difficulty"]) == d and int(r["policy"]) == p]
            counts = collections.Counter(r["outcome"] for r in selected)
            n = len(selected)
            values = lambda k: [int(r[k]) for r in selected]
            result[f"{d}/{p}"] = {
                "attempts": n, "outcomes": dict(counts),
                "win_fraction": counts["won"]/n,
                "terminal_loss_fraction": (counts["lost"]+counts["immobilized"])/n,
                "unresolved_fraction": counts["censored"]/n,
                "with_vehicle_progression": sum(int(r["highest_vehicle_class"]) >= 2 for r in selected),
                "median_races": statistics.median(values("races")),
                "median_jobs": statistics.median(values("jobs")),
                "median_wages_fraction": statistics.median(
                    int(r["jobs_earned"])/max(1, int(r["cash_earned"])) for r in selected),
                "totals": {k: sum(values(k)) for k in CASH_FIELDS + ("fleet_buys", "prize_claims")},
                "meta": {m: dict(collections.Counter(r["outcome"] for r in selected if r["meta"] == m))
                         for m in ("false", "true")},
            }
    return result


def balance_findings(report):
    """Review bounds, not guaranteed player win rates. Never count caps as defeats."""
    prep = [report[f"{d}/18"] for d in DIFFICULTIES]
    rush = [report[f"{d}/22"] for d in DIFFICULTIES]
    findings = []
    def require(condition, message):
        if not condition:
            findings.append(message)
    require(.45 <= rush[0]["win_fraction"] <= .85, "Easy fast win fraction outside 45–85%")
    require(prep[0]["win_fraction"] > rush[0]["win_fraction"], "Easy preparation must improve odds")
    require(prep[1]["win_fraction"] >= .25, "Normal preparation has too few successful careers")
    require(prep[2]["win_fraction"] > 0, "Hard preparation has no demonstrated win")
    require(all(prep[d]["win_fraction"] > rush[d]["win_fraction"] for d in (1, 2)),
            "Preparation needs a meaningful Normal and Hard advantage")
    require(prep[0]["win_fraction"] >= prep[1]["win_fraction"] >= prep[2]["win_fraction"],
            "Prepared difficulty ordering is inverted")
    require(all(v["unresolved_fraction"] <= .25 for v in report.values()), "Too many censored attempts")
    require(all(v["median_wages_fraction"] <= .40 for v in report.values()),
            "Jobs dominate career income")
    require(all(v["with_vehicle_progression"] > 0 for v in report.values()),
            "A cohort never progresses beyond the starter")
    require(sum(v["totals"]["parts_spent"] for v in report.values()) > 0
            and sum(v["totals"]["service_spent"] for v in report.values()) > 0
            and sum(v["totals"]["vehicles_spent"] for v in report.values()) > 0,
            "Missing meaningful parts/service/vehicle expenditure")
    return findings


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--profile", choices=SEEDS, default="quick")
    parser.add_argument("--binary", default="target/release/examples/balance_platform_upgrades")
    parser.add_argument("--output", default="balance-results/dollar-roster")
    parser.add_argument("--workers", type=int, default=4)
    parser.add_argument("--report-only", action="store_true",
                        help="Calibration only; never use this option in CI")
    parser.add_argument("--input", nargs="+", type=Path,
                        help="Analyze existing raw cohorts without rerunning")
    parser.add_argument("--seed", nargs="+", type=int, help="Calibration-only seeds")
    args = parser.parse_args()
    if (args.seed or args.input) and not args.report_only:
        parser.error("custom seeds and imported CSV are calibration-only")
    seeds = tuple(args.seed or SEEDS[args.profile])
    if len(set(seeds)) != len(seeds) or not 1 <= args.workers <= 8:
        parser.error("unique seeds and 1–8 workers required")
    output = Path(args.output)
    output.mkdir(parents=True, exist_ok=True)
    if args.input:
        rows = []
        for path in args.input:
            with path.open(newline="") as f:
                rows.extend(csv.DictReader(f))
    else:
        binary = Path(args.binary).resolve()
        # Always compile the exact checkout for the default CI binary.
        if args.binary == "target/release/examples/balance_platform_upgrades":
            subprocess.run(["cargo", "build", "--locked", "--release", "--example",
                            "balance_platform_upgrades"], check=True)
        with ThreadPoolExecutor(max_workers=args.workers) as pool:
            futures = [pool.submit(run_cohort, binary, seed, d, p)
                       for seed in seeds for d in DIFFICULTIES for p in POLICIES]
            rows = [r for job in futures for r in job.result()]
    if not rows:
        raise ValueError("empty attempts")
    with (output/"attempts.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)
    validate(rows, seeds)
    report = summarize(rows)
    findings = balance_findings(report)
    (output/"summary.json").write_text(json.dumps(
        {"seeds": seeds, "environment": FLAGS, "policy_environment": POLICY_FLAGS, "cohorts": report,
         "review_findings": findings}, indent=2)+"\n")
    lines = ["## DollarV1 matched roster", "",
             f"Seeds: {', '.join(map(str, seeds))}; 6 starters, 3 difficulties, 2 strategies, meta off/on.",
             "", "|Difficulty / strategy|Won|Lost or immobilized|Censored|Attempts|Median races / jobs|Median wage share|",
             "|---|---:|---:|---:|---:|---:|---:|"]
    for k, v in report.items():
        counts = v["outcomes"]
        lines.append(f"|{k}|{counts.get('won',0)}|{counts.get('lost',0)+counts.get('immobilized',0)}|"
                     f"{counts.get('censored',0)}|{v['attempts']}|{v['median_races']:.1f} / {v['median_jobs']:.1f}|"
                     f"{v['median_wages_fraction']:.1%}|")
    lines += ["", "Caps are unresolved; no wins are manufactured and no terminal losses are discarded.",
              "Review bounds:", *([f"- {s}" for s in findings] or ["- Passed"])]
    (output/"report.md").write_text("\n".join(lines)+"\n")
    print("\n".join(lines))
    if findings and not args.report_only:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
