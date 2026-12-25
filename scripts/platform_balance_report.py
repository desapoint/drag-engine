"""Report observed outcomes; measurement caps are not game losses."""
import csv
import collections
import statistics
import sys

rows = [r for p in sys.argv[1:] for r in csv.DictReader(open(p, newline=""))]
groups = collections.defaultdict(list)
for r in rows:
    groups[(int(r["model"]), int(r["difficulty"]), int(r["policy"]), int(r["opening_mode"]))].append(r)
print("model difficulty policy opening n wins losses censored other medals_avg races_avg elapsed_avg cash_avg fits_avg services_avg spend_avg earned_avg expenses_avg vehicle_spend_avg fleet_buys_avg")
for key, group in sorted(groups.items()):
    count = collections.Counter(r["outcome"] for r in group)
    avg = lambda name: statistics.mean(int(r[name]) for r in group)
    medals = statistics.mean(int(r["medals"]).bit_count() for r in group)
    other = len(group) - count["won"] - count["lost"] - count["censored"]
    print(*key, len(group), count["won"], count["lost"], count["censored"], other,
          f"{medals:.2f}", *(f"{avg(field):.1f}" for field in
          ("races","elapsed_ticks","final_cash","part_fits","services","opening_spent","cash_earned","cash_spent")), f"{avg('vehicles_spent'):.1f}", f"{statistics.mean(int(r.get('fleet_buys',0)) for r in group):.2f}")
print("Total observations:",len(rows))
print("Opening decisions actually executed:",sum(int(r["opening_spent"])>0 for r in rows))
print("Wins/losses/censors/other:",dict(collections.Counter(r["outcome"] for r in rows)))

errors = [r for r in rows if int(r["start_cash"]) + int(r["cash_earned"]) != int(r["final_cash"]) + int(r["cash_spent"])]
print("Wallet ledger errors:", len(errors))
assert not errors, "wallet ledger mismatch"
if rows and "highest_vehicle_class" in rows[0]:
    print("Staged vehicle acquisition by policy (zero means not acquired)")
    for policy in sorted({r["policy"] for r in rows}):
        group = [r for r in rows if r["policy"] == policy]
        print("policy", policy, "class reached", dict(collections.Counter(r["highest_vehicle_class"] for r in group)),
              "prizes", sum(int(r["prize_claims"]) for r in group))
        for tier in (2,3,4):
            got = [r for r in group if int(r[f"class{tier}_race"]) > 0]
            if got:
                print("class", tier, "acquired", len(got), "median races",
                      statistics.median(int(r[f"class{tier}_race"]) for r in got),
                      "median elapsed ticks", statistics.median(int(r[f"class{tier}_ticks"]) for r in got))
