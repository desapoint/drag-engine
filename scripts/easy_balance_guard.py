#!/usr/bin/env python3
"""Deterministic Easy pacing guard using real accepted campaign actions.

The guard has deliberately wide bounds. A failure prompts a review of the
model and decisions; it never changes cards, finish times or seeds in-game.
"""
import argparse
import collections
import csv
import io
import json
import os
from pathlib import Path
import subprocess
from concurrent.futures import ThreadPoolExecutor


def run_cohort(binary, start, count, assists, policies, profile):
    env = dict(os.environ, BALANCE_DIFFICULTIES="0",
               BALANCE_ASSISTS=str(assists), BALANCE_CAREER_SEED_START=str(start),
               BALANCE_RACE_LIMIT="450", BALANCE_DECISION_LIMIT="3500",
               BALANCE_DRIVER_PROFILE=profile, BALANCE_DRIVER_XP="0")
    raw = subprocess.check_output(
        [str(binary), "--progression", str(count), "1", policies], env=env, text=True)
    return list(csv.DictReader(io.StringIO(raw)))


def summarize(rows):
    result = {}
    for policy in ("14", "15", "22"):
        selected = [r for r in rows if r["policy"] == policy]
        counts = dict(collections.Counter(r["outcome"] for r in selected))
        n = len(selected)
        wins = counts.get("win", 0)
        losses = counts.get("lost", 0) + counts.get("route_loss", 0)
        result[policy] = {"n": n, "wins": wins, "losses": losses,
                          "unresolved": n-wins-losses,
                          "win_fraction": wins/n if n else 0,
                          "outcomes": counts}
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", default="balance-results/easy-calibration")
    parser.add_argument("--binary", default="target/release/examples/balance_campaign")
    args = parser.parse_args()
    output = Path(args.output)
    output.mkdir(parents=True, exist_ok=True)
    binary = Path(args.binary).resolve()
    if not binary.exists():
        subprocess.run(["cargo", "build", "--locked", "--release", "--example",
                        "balance_campaign"], check=True)
    # Holdout roster fixed in source, distinct from tuning seeds 11100–11111.
    with ThreadPoolExecutor(max_workers=4) as pool:
        tasks = [pool.submit(run_cohort, binary, seed, 8, assists, "14,15,22", "reference")
                 for seed in (17100, 17108) for assists in (0, 3)]
        rows = [row for job in tasks for row in job.result()]
    with (output/"attempts.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)
    result = summarize(rows)
    (output/"summary.json").write_text(json.dumps(result, indent=2)+"\n")
    lines = ["## Easy progression risk (reference driver, fixed independent holdout)",
             "", "|Policy|Wins|Losses|Unresolved|Attempts|",
             "|---|---:|---:|---:|---:|"]
    labels = {"14": "Rushed", "15": "Prepared", "22": "Random choices"}
    for key, x in result.items():
        lines.append(f"|{labels[key]}|{x['wins']}|{x['losses']}|{x['unresolved']}|{x['n']}|")
    lines += ["", "Technical caps are unresolved, not defeats. These are synthetic matched",
              "campaigns under the actual game rules, not guaranteed player outcomes."]
    (output/"report.md").write_text("\n".join(lines)+"\n")
    print("\n".join(lines))
    rushed, prepared, random = [result[x] for x in ("14", "15", "22")]
    assert all(x["n"] == 64 for x in result.values()), "missing holdout observations"
    assert rushed["losses"] > 0 and rushed["wins"] > 0, "rushing must allow success and failure"
    assert 0.45 <= rushed["win_fraction"] <= 0.85, "review rushed Easy pacing (target about 0.65)"
    assert prepared["win_fraction"] > rushed["win_fraction"], "preparation should improve chances"
    assert random["win_fraction"] < rushed["win_fraction"] and random["losses"] > 0, "choices must matter"


if __name__ == "__main__":
    main()
