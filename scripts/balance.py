#!/usr/bin/env python3
"""Deterministic headless balance regression report (stdlib + Rust only)."""
import argparse
import collections
import csv
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
RANKS = {i: c for i, c in enumerate("FEDCBAS", 1)}
DIFFICULTY = {0: "Easy", 1: "Normal", 2: "Hard"}
POLICIES = {0: "F fallback", 1: "2 ranks lower", 2: "1 rank lower", 3: "Auto conservative",
            4: "Limited workshop", 5: "Cards first", 6: "Cash first", 7: "Clutch specialist", 8: "Tire specialist", 9: "Draft controls", 10: "Proactive maintenance Auto", 11: "Proactive maintenance lower ranks", 12: "Risky challenges", 13: "Budget/random path", 14: "Rush championships", 15: "Prepared build", 16: "Long lower-rank farming", 17: "Perks-first rush", 18: "Balanced preparation", 19: "Parts-first farming", 20: "Speculative clutch + perks", 21: "Speculative tire + perks", 22: "Random route/card + perks", 23: "Adaptive long farming", 24: "F-only farming", 25: "Auto ceiling, same preparation", 26: "Cards-first, same preparation", 27: "Cash-first, same preparation", 28: "Challenges-first, same preparation", 29: "No perk spend, same preparation", 30: "Adaptive + draft tools", 31: "Free draft tools only", 32: "Draft choices/relances first", 33: "Category/synergy first", 34: "Owned-card promotion first", 35: "Hard ordinary races first",36:"Turbo first",37:"Supercharger first",38:"Speculative boost cards",39:"Turbo + pump/injectors",40:"Roots + pump/injectors",41:"Turbo + pump only",42:"Turbo + injectors only",43:"Speculative fuel support",44:"Turbo + fuel + radiator",45:"Turbo + fuel + oil cooler",46:"Turbo + fuel + intercooler",47:"Turbo + fuel + all cooling",48:"Turbo + fuel + wait",49:"Roots + fuel + all cooling",50:"Back-to-back turbo",51:"Back-to-back + wait if hot",52:"Back-to-back + all cooling",53:"Ignore clutch capacity",54:"Minimum rated clutch",55:"Clutch torque reserve",56:"Light flywheel",57:"Heavy flywheel",58:"Neglect gearbox/diff upgrades",59:"Minimum gearbox and axle rating",60:"Gear and axle torque reserve",61:"Close ratios and short LSD",62:"Long final drive",63:"Drag gearbox/plated LSD",64:"Open differential (same ratios)",65:"Helical LSD (same ratios)",66:"Plated LSD (same ratios)",67:"Stock brakes",68:"Sprint brakes",69:"Endurance brakes"}
STRATEGIES = {0: "Generalist", 1: "Clutch specialist", 2: "Tire specialist"}

def run(cmd, dest, env):
    print("+", " ".join(cmd), flush=True)
    with dest.open("w", encoding="utf-8") as raw:
        subprocess.run(cmd, cwd=ROOT, env=env, stdout=raw, stderr=subprocess.STDOUT, check=True)

def parse(raw, output, header, validator):
    names = None
    rows = []
    for line in raw.read_text(encoding="utf-8").splitlines():
        fields = next(csv.reader([line]))
        if line.startswith(header):
            names = fields
            continue
        if names and fields and validator(fields):
            if len(fields) != len(names):
                raise ValueError(f"Malformed row in {raw}: {len(fields)} != {len(names)}: {line}")
            rows.append(dict(zip(names, [v.strip() for v in fields])))
    if not names or not rows:
        raise ValueError(f"No rows in {raw}")
    with output.open("w", encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, names); w.writeheader(); w.writerows(rows)
    return rows

def group(rows, columns):
    result = collections.defaultdict(list)
    for r in rows:
        result[tuple(r[c] for c in columns)].append(r)
    return result

def pct(n, d):
    return round(100 * n / d, 1) if d else None

def wins(rows, field, target):
    return sum(r[field] == target for r in rows)

def median(rows, column):
    return round(statistics.median(float(r[column]) for r in rows), 2) if rows else None

def rate_stats(rows, field, target, seed_cols):
    by_seed = group(rows, seed_cols)
    rates = [pct(wins(g, field, target), len(g)) for g in by_seed.values()]
    return dict(attempts=len(rows), wins=wins(rows, field, target),
                win_pct=pct(wins(rows, field, target), len(rows)),
                seeds=len(rates), worst_seed_pct=min(rates),
                median_seed_pct=statistics.median(rates), best_seed_pct=max(rates),
                all_losing_seeds=sum(r == 0 for r in rates), all_winning_seeds=sum(r == 100 for r in rates))

def summaries(campaigns, paths, strategies, roster, catalog):
    c = {}
    for key, g in sorted(group([r for r in campaigns if r["test"] == "campaign"],
                               ["difficulty","assists","policy"]).items()):
        k = "/".join(key); result = rate_stats(g,"outcome","win",["seed"])
        terminal_losses=sum(r["outcome"] in ("lost","route_loss") for r in g)
        censored=sum(r["outcome"] in ("race_limit","decision_limit","limit") for r in g)
        blocked=len(g)-result["wins"]-terminal_losses-censored
        result.update(defeats=terminal_losses,censored=censored,blocked=blocked,
                      resolved_win_pct=pct(result["wins"],result["wins"]+terminal_losses),
                      median_perk_spend=median(g,"perk_spend") if "perk_spend" in g[0] else None,
                      median_perk_purchases=median(g,"perk_purchases") if "perk_purchases" in g[0] else None,
                      median_part_spend=median(g,"part_spend") if "part_spend" in g[0] else None,
                      median_part_fits=median(g,"part_fits") if "part_fits" in g[0] else None,
                      median_races=median(g,"races"),median_repair=median(g,"repair"),
                      median_workshop=median(g,"job"),median_cash=median(g,"cash"),
                      median_rank=median(g,"rank"),median_cards=median(g,"cards"),
                      cleared_by_races={str(n):sum(r["outcome"]=="win" and int(r["races"])<=n for r in g) for n in (20,30,40,60,100,200,300)},full_medal_winners=sum(r["outcome"]=="win" and int(r["medals"])==127 for r in g),median_bans=median(g,"bans"),median_rerolls=median(g,"rerolls"),
                      outcomes=dict(collections.Counter(r["outcome"] for r in g)),
                      failure_rank_counts=dict(collections.Counter(r["rank"] for r in g if r["outcome"]!="win")),
                      medal_masks=dict(collections.Counter(r["medals"] for r in g)))
        c[k] = result
    t = {}
    for key,g in sorted(group(paths,["tier","difficulty","service"]).items()):
        result = rate_stats(g,"won","true",["seed"]); result.update(
            unique_paths=len({(r["seed"],r["path_id"]) for r in g}),
            median_net_cash=median(g,"net_cash"),
            median_et_gain=round(statistics.median(float(r["base_healthy_et"])-float(r["final_healthy_et"]) for r in g),3))
        t["/".join(key)] = result
    sp = {}
    for key,g in sorted(group(strategies,["strategy","tier","difficulty"]).items()):
        result = rate_stats(g,"won","true",["seed"]); owned=[r for r in g if r["card_owned"]=="true"]
        active=[r for r in owned if r["activated"]=="true"]; dormant=[r for r in owned if r["activated"]=="false"]
        result.update(card_owned=len(owned),activated=len(active),dormant=len(dormant),
                      active_wins=wins(active,"won","true"),dormant_wins=wins(dormant,"won","true"),
                      active_win_pct=pct(wins(active,"won","true"),len(active)),
                      dormant_win_pct=pct(wins(dormant,"won","true"),len(dormant)))
        sp["/".join(key)] = result
    # Compare paths by their full planned composition, including paths
    # whose runs all lose before the later nodes can be reached.
    planned={(r["seed"],r["tier"],r["path_id"]):r for r in roster}
    comparisons=[]
    for key,g in sorted(group(paths,["seed","tier","difficulty","service"]).items()):
        per_path=group(g,["path_id"])
        if len(per_path)<2: continue
        def card_count(h):
            row=planned[(key[0],key[1],h[0]["path_id"])]
            return int(row["planned_card"])+int(row["planned_challenge"])
        def credit_count(h):
            return int(planned[(key[0],key[1],h[0]["path_id"])]["planned_credit"])
        ca=max(per_path.values(),key=lambda h:(card_count(h),-credit_count(h)))
        mo=max(per_path.values(),key=lambda h:(credit_count(h),-card_count(h)))
        if ca is mo or card_count(ca)<=card_count(mo) or credit_count(mo)<=credit_count(ca): continue
        def detail(h):
            w=[r for r in h if r["won"]=="true"]
            gain=round(statistics.median(float(r["base_healthy_et"])-float(r["final_healthy_et"]) for r in w),3) if w else None
            return dict(path=h[0]["path"],win_pct=pct(len(w),len(h)),
                        planned_cards=card_count(h),planned_cash=credit_count(h),
                        median_cash=median(w,"net_cash"),median_et_gain=gain)
        cards,cash=detail(ca),detail(mo)
        def dominates(a,b):
            keys=["win_pct","median_cash","median_et_gain"]
            return all(a[k] is not None and b[k] is not None and a[k]>=b[k] for k in keys) and any(a[k]>b[k] for k in keys)
        comparisons.append(dict(seed=key[0],rank=key[1],difficulty=key[2],service=key[3],cards=cards,cash=cash,
                                dominates="cards" if dominates(cards,cash) else "cash" if dominates(cash,cards) else None))
    # Counts of legal leaf decisions, not human pick frequencies or causal
    # card rankings. A card might be present only in longer surviving runs.
    cards={}
    for card in catalog:
        base=int(card["id"])
        used=[r for r in paths if any(int(i)%100==base for i in r["card_choices"].split("-") if i)]
        promoted=[r for r in used if any(int(i)>=200 and int(i)%100==base for i in r["card_choices"].split("-") if i)]
        cards[str(base)]=dict(name=card["name"],requirement=card["requirement"],rarity=card["base_rarity"],
                              leaves_with_choice=len(used),winning_leaves=wins(used,"won","true"),
                              win_pct=pct(wins(used,"won","true"),len(used)),promotion_leaves=len(promoted))
    return dict(campaign=c,trees=t,specialists=sp,matched_path_comparisons=comparisons,cards=cards)

def progression_summary(rows, careers, attempts):
    results={}
    for key,g in sorted(group(rows,["difficulty","assists","policy","meta"]).items()):
        by=group(g,["career"])
        if len(by)!=careers: raise ValueError("Missing retry career")
        ends=[]
        for h in by.values():
            h=sorted(h,key=lambda r:int(r["attempt"]))
            if [int(r["attempt"]) for r in h]!=list(range(1,len(h)+1)): raise ValueError("Noncontiguous retry attempts")
            if len(h)>attempts or any(r["first_clear"]=="true" for r in h[:-1]): raise ValueError("Invalid first-clear stopping rule")
            if h[-1]["first_clear"]!="true" and len(h)!=attempts and h[-1].get("outcome","lost") in ("lost","route_loss"): raise ValueError("Unexplained incomplete retry career")
            if any(row.get("outcome","lost") not in ("lost","route_loss") for row in h[:-1]): raise ValueError("A nonterminal observed run must not be reset")
            for prev,nxt in zip(h,h[1:]):
                expected=prev["end_xp"] if key[3]=="true" else h[0]["start_xp"]
                if nxt["start_xp"]!=expected: raise ValueError("XP carry/reset violates mode rules")
                if "start_points" in nxt:
                    if key[3]=="true":
                        if nxt["start_points"]!=prev["end_points"] or nxt["start_perks"]!=prev["end_perks"]:raise ValueError("Persistent progression failed to carry")
                    elif nxt["start_points"]!="0" or nxt["start_perks"]!="0":raise ValueError("Standard progression failed to reset")
            ends.append(h[-1])
        clear=[r for r in ends if r["first_clear"]=="true"]
        route_stats={}
        if "route_rank_f_to_s" in g[0]:
            hist=[0]*7
            for row in g:
                ranks=list(map(int,row["route_rank_f_to_s"].split("-")))
                if len(ranks)!=7 or any(n<0 for n in ranks) or sum(ranks)>int(row["run_races"]):
                    raise ValueError("Invalid actual route-rank histogram")
                if not 0<=int(row["lower_rank_passes"])<=sum(ranks):
                    raise ValueError("Invalid lower-rank race count")
                if sum(int(row[f"selected_{k}"]) for k in ("cash","cards","challenge"))>sum(ranks):
                    raise ValueError("Invalid race node count")
                if any(not 0<=int(row[f"won_{k}"])<=int(row[f"selected_{k}"]) for k in ("cash","cards","challenge")):
                    raise ValueError("Invalid selected/won node count")
                if not 0<=int(row["ending_active_card_types"])<=int(row["ending_card_types"])<=int(row["ending_card_levels"]):
                    raise ValueError("Invalid card inventory counts")
                hist=[a+b for a,b in zip(hist,ranks)]
            route_stats=dict(route_rank_counts=dict(zip(RANKS.values(),hist)),
                lower_rank_passes=sum(int(r["lower_rank_passes"]) for r in g),
                selected_nodes={k:sum(int(r[f"selected_{k}"]) for r in g) for k in ("cash","cards","challenge","mystery")},
                won_nodes={k:sum(int(r[f"won_{k}"]) for r in g) for k in ("cash","cards","challenge")},
                median_ending_cash=median(ends,"ending_cash"),
                median_ending_card_levels=median(ends,"ending_card_levels"),
                median_ending_active_card_types=median(ends,"ending_active_card_types"))
            if "hard_ordinary_selected" in g[0]:
                for row in g:
                    if not 0<=int(row["hard_ordinary_wins"])<=int(row["hard_ordinary_selected"]):
                        raise ValueError("Invalid hard ordinary race counts")
                route_stats.update(hard_ordinary_selected=sum(int(r["hard_ordinary_selected"]) for r in g),
                                   hard_ordinary_wins=sum(int(r["hard_ordinary_wins"]) for r in g),
                                   hard_ordinary_points=sum(int(r["hard_ordinary_points"]) for r in g))
        results["/".join(key)]=dict(careers=careers,cleared=len(clear),clear_pct=pct(len(clear),careers),
            first_run_clears=sum(r["attempt"]=="1" for r in clear),censored=careers-len(clear),
            final_outcomes=dict(collections.Counter(r.get("outcome","unknown") for r in ends)),
            individual_run_outcomes=dict(collections.Counter(r.get("outcome","unknown") for r in g)),
            median_attempts_to_first_clear=median(clear,"attempt"),
            median_race_seconds_to_first_clear=round(median(clear,"cumulative_race_ticks")/120,2) if clear else None,
            median_actions_to_first_clear=median(clear,"cumulative_actions"),
            median_calendar_days_to_first_clear=median(clear,"cumulative_days"),
            mean_attempts_through_clear_or_cap=round(statistics.mean(int(r["attempt"]) for r in ends),2),
            median_race_seconds_through_clear_or_cap=round(median(ends,"cumulative_race_ticks")/120,2),
            median_actions_through_clear_or_cap=median(ends,"cumulative_actions"),
            median_races_through_clear_or_cap=median(ends,"cumulative_races") if "cumulative_races" in ends[0] else None,
            cleared_by_attempt={str(n):sum(int(r["attempt"])<=n for r in clear) for n in range(1,attempts+1)},
            total_perk_purchases=sum(int(r.get("perk_purchases",0)) for r in g),
            total_perk_points_spent=sum(int(r.get("perk_spend",0)) for r in g),
            **route_stats,
            **{f"total_{k}": sum(int(r.get(k,0)) for r in g) for k in ("part_spend","part_fits","part_sales","repair_spend","package_spend","vehicle_spend","workshop_credits","waits","failed_editions","bans","rerolls","induction_buys","induction_spend","induction_passes","active_boost_passes","fuel_buys","fuel_spend","fuel_supported_passes","fuel_limited_passes","cooling_buys","cooling_spend","cooling_all_passes","thermal_hot_passes","hot_charge_passes","clutch_buys","clutch_spend","clutch_overloaded_passes","clutch_energy_kj","flywheel_buys","flywheel_spend","light_flywheel_passes","heavy_flywheel_passes","gearbox_buys","gearbox_spend","differential_buys","differential_spend","gear_overloaded_passes","axle_overloaded_passes","lsd_passes","gear_wear_points","axle_wear_points","mechanical_dnfs","wheel_energy_kj","tire_slip_wear","wheelspin_passes","brake_buys","brake_spend","rotor_work_kj","shutdown_tire_kj","brake_lock_ms","shutdown_overshoots","shutdown_hot","shutdown_boil")})
    return results

def matched_policy_comparisons(rows, baseline=23):
    """Paired outcomes on the same career/seed sequence and driver settings.
    A censored/blocked run is not classified as a defeat; time deltas use
    only pairs that both reach genuine victory."""
    comparisons=[]
    for key,g in sorted(group(rows,["difficulty","assists","meta"]).items()):
        policies=group(g,["policy"])
        def career_ends(roster):
            return {k[0]:max(h,key=lambda r:int(r["attempt"])) for k,h in group(roster,["career"]).items()}
        if (str(baseline),) not in policies:continue
        ref=career_ends(policies[(str(baseline),)])
        for (policy,),roster in sorted(policies.items(),key=lambda x:int(x[0][0])):
            if not ((baseline==23 and (24<=int(policy)<=29 or 35<=int(policy)<=57)) or (baseline==30 and 31<=int(policy)<=34)):continue
            test=career_ends(roster)
            if set(test)!=set(ref):raise ValueError("Missing matched policy career")
            pairs=[(ref[k],test[k]) for k in ref]
            both=[(r,t) for r,t in pairs if r["first_clear"]==t["first_clear"]=="true"]
            outcomes=collections.Counter(("clear" if r["first_clear"]=="true" else "defeat" if r["outcome"] in ("lost","route_loss") else "unresolved",
                                          "clear" if t["first_clear"]=="true" else "defeat" if t["outcome"] in ("lost","route_loss") else "unresolved") for r,t in pairs)
            comparisons.append(dict(difficulty=key[0],assists=key[1],meta=key[2],baseline=baseline,policy=int(policy),pairs=len(pairs),
                both_clear=len(both),baseline_only=sum(r["first_clear"]=="true" and t["first_clear"]!="true" for r,t in pairs),
                alternative_only=sum(r["first_clear"]!="true" and t["first_clear"]=="true" for r,t in pairs),
                neither_clear=sum(r["first_clear"]==t["first_clear"]=="false" for r,t in pairs),
                outcomes={f"{a}/{b}":n for (a,b),n in sorted(outcomes.items())},
                median_paired_race_delta=statistics.median(int(t["cumulative_races"])-int(r["cumulative_races"]) for r,t in both) if both else None,
                median_paired_day_delta=round(statistics.median(float(t["cumulative_days"])-float(r["cumulative_days"]) for r,t in both),2) if both else None))
    return comparisons

def assert_matching_profiles(current, previous):
    keys=("seed_counts","ranks","difficulties","assists","policies","driver_xp")
    for key,default in (("race_limit",120),("decision_limit",500),("career_seed_start",0)):
        if current.get(key,default)!=previous.get(key,default):raise ValueError(f"Baseline settings differ ({key})")
    if current.get("driver_profile","reference")!=previous.get("driver_profile","reference"):
        raise ValueError("Baseline settings differ (driver_profile); comparison would be misleading")
    for key in ("progression_attempts","progression_careers"):
        if current.get(key,0)!=previous.get(key,0):
            raise ValueError(f"Baseline settings differ ({key}); comparison would be misleading")
    for key in keys:
        if current.get(key)!=previous.get(key):
            raise ValueError(f"Baseline settings differ ({key}); comparison would be misleading")

def compare(now, old, tolerance):
    warnings=[]
    for category in ("campaign","trees","specialists"):
        for key, fresh in now[category].items():
            previous=old.get(category,{}).get(key)
            if not previous: continue
            if fresh["seeds"]!=previous["seeds"]:
                warnings.append(f"{category} {key}: different seed count; not comparable");continue
            delta=round(fresh["win_pct"]-previous["win_pct"],1)
            if abs(delta)>=tolerance:
                warnings.append(f"{category} {key}: {delta:+.1f} percentage points ({previous['win_pct']}% → {fresh['win_pct']}%)")
    for key,fresh in now.get("progression",{}).items():
        prev=old.get("progression",{}).get(key)
        if prev is None: continue
        change=round(fresh["clear_pct"]-prev["clear_pct"],1)
        if abs(change)>=tolerance: warnings.append(f"progression {key}: {change:+.1f} pp cleared careers")
        for field in ("mean_attempts_through_clear_or_cap","median_race_seconds_through_clear_or_cap"):
            a,b=prev[field],fresh[field]
            if a and abs((b-a)/a*100)>=tolerance: warnings.append(f"progression {key}: {field} {a} → {b} ({(b/a-1)*100:+.1f}%)")
    return warnings

def report(data, warnings):
    lines=["# Drag Engine – headless balance report", "",
           f"Commit: `{data['metadata']['commit']}` · Profile: {data['metadata']['profile']} · Driver: {data['metadata'].get('driver_profile','reference')} · Starting driver XP: {data['metadata']['driver_xp']}" + (" · working-tree experiment" if data["metadata"]["dirty"] else ""),
           "", "No 50% victory target. All rates describe these deterministic simulated scenarios, not human players.",
           "Campaign caps are observation limits, not losses. The campaign and isolated trees use the real Rust simulation. The driver profile affects campaign reference inputs; isolated tree/specialist fixtures use both driving aids. Tree leaf rates are weighted by the number of distinct card choices, not independent players. Rerolls and blocks are not enumerated. Very difficult seeds and failed builds are expected.", "",
           "## Campaign", "", "| Difficulty | Controls | Policy | Wins | Defeats | Censored | Blocked | Win % of resolved | Median races | Median part spend | Median workshop credits |",
           "|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|"]
    # Compact overview before the detailed breakdown.
    overview=["## Overview", "", "| Difficulty | Campaign wins (all policies) | Serviced tree leaves won |", "|---|---:|---:|"]
    for d in range(3):
        c=[t for key,t in data["campaign"].items() if key.split("/")[0]==str(d)]
        tr=[t for key,t in data["trees"].items() if key.split("/")[1]==str(d) and key.endswith("/1")]
        if not c:continue
        cw,cn=sum(t["wins"] for t in c),sum(t["attempts"] for t in c)
        tw,tn=sum(t["wins"] for t in tr),sum(t["attempts"] for t in tr)
        overview.append(f"| {DIFFICULTY[d]} | {cw}/{cn} ({pct(cw,cn)}%) | {tw}/{tn} ({pct(tw,tn)}%) |")
    overview += ["", "These aggregates summarize the tested policy mixture, not the player population.",""]
    lines[7:7]=overview
    for key,t in data["campaign"].items():
        d,a,p=map(int,key.split("/"))
        lines.append(f"| {DIFFICULTY[d]} | {'Manual' if a==0 else f'Assists {a}'} | {POLICIES[p]} | {t['wins']}/{t['attempts']} | {t['defeats']} | {t['censored']} | {t['blocked']} | {t['resolved_win_pct']} | {t['median_races']} | {t['median_part_spend']} | {t['median_workshop']} |")
    lines += ["","### Where non-cleared campaigns stopped","","| Difficulty | Controls | Policy | Stopping ranks (count; includes censored/blocked) |",
              "|---|---|---|---|"]
    for key,t in data["campaign"].items():
        d,a,p=map(int,key.split("/"))
        if t["failure_rank_counts"]:
            counts=", ".join(f"{RANKS.get(int(k),'?')}: {v}" for k,v in sorted(t["failure_rank_counts"].items()))
            lines.append(f"| {DIFFICULTY[d]} | {'Manual' if a==0 else f'Assists {a}'} | {POLICIES[p]} | {counts} |")
    lines += ["","### Clear-time distribution (not a gameplay cap)","","| Difficulty | Controls | Policy | ≤30 races | ≤40 races | ≤60 races | ≤100 races | Total clears |",
              "|---|---|---|---:|---:|---:|---:|---:|"]
    for key,t in data["campaign"].items():
        d,a,p=map(int,key.split("/"))
        if p not in (14,15,16,17,18,19):continue
        counts=t["cleared_by_races"]
        lines.append(f"| {DIFFICULTY[d]} | {'Manual' if a==0 else f'Assists {a}'} | {POLICIES[p]} | {counts['30']} | {counts['40']} | {counts['60']} | {counts['100']} | {t['wins']}/{t['attempts']} |")
    lines += ["","## Exhaustive paths and offered card choices","","| Rank | Difficulty | Maintenance | Paths | Wins / leaves | % | Seed range | Zero-win seeds |",
              "|---|---|---|---:|---:|---:|---:|---:|"]
    for key,t in data["trees"].items():
        rank,d,service=map(int,key.split("/"))
        lines.append(f"| {RANKS[rank]} | {DIFFICULTY[d]} | {'Yes' if service else 'No'} | {t['unique_paths']} | {t['wins']}/{t['attempts']} | {t['win_pct']} | {t['worst_seed_pct']}–{t['best_seed_pct']}% | {t['all_losing_seeds']}/{t['seeds']} |")
    lines += ["","## Speculative builds (real market, no injected parts)","","| Strategy | Rank | Difficulty | Wins | Card obtained | Activated | Dormant | Dormant wins |",
              "|---|---|---|---:|---:|---:|---:|---:|"]
    for key,t in data["specialists"].items():
        strategy,rank,d=map(int,key.split("/"))
        lines.append(f"| {STRATEGIES[strategy]} | {RANKS[rank]} | {DIFFICULTY[d]} | {t['wins']}/{t['attempts']} | {t['card_owned']} | {t['activated']} | {t['dormant']} | {t['dormant_wins']}/{t['dormant']} |")
    pairs=data["matched_path_comparisons"]
    counts=collections.Counter(p["dominates"] or "neither" for p in pairs)
    lines += ["","## Matched planned cash-heavy vs card-heavy paths","",
              f"{len(pairs)} comparable seed/rank/difficulty/service groups. Strict Pareto dominance across survival, successful-run cash and ET improvement: cards {counts['cards']}, cash {counts['cash']}, neither/unresolved {counts['neither']}. A path with no winning leaf has no success-conditional cash/ET median."]
    lines += ["","## Card choice coverage","","| Card | Required part | Leaves containing choice | Promotion leaves | Winning leaves |","|---|---|---:|---:|---:|"]
    for card in data["cards"].values():
        lines.append(f"| {card['name']} | {card['requirement']} | {card['leaves_with_choice']} | {card['promotion_leaves']} | {card['winning_leaves']} |")
    lines += ["","Coverage is observational: a card that appears late only in surviving trees can look stronger than it is. Mystery card grants are not manual choices and are excluded from this table."]
    if data.get("progression"):
        lines += ["","## First-clear progression across retries (currently actual XP and paid progression upgrades)","",
                  "| Difficulty | Controls | Policy | Mode | Clears | First attempt clears | Median attempts (clear only) | Mean attempts (all) | Median race sec (all) | Median actions (all) | Stop reasons | Perk buys | Parts spend | Part fits | Repairs spend | Workshop income |",
                  "|---|---|---|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|"]
        for key,t in data["progression"].items():
            d,a,p,meta=key.split("/")
            stops=", ".join(f"{k}: {v}" for k,v in sorted(t["final_outcomes"].items()))
            lines.append(f"| {DIFFICULTY[int(d)]} | Assists {a} | {POLICIES[int(p)]} | {'Persistent perks + XP' if meta=='true' else 'Run-reset perks + XP'} | {t['cleared']}/{t['careers']} | {t['first_run_clears']} | {t['median_attempts_to_first_clear']} | {t['mean_attempts_through_clear_or_cap']} | {t['median_race_seconds_through_clear_or_cap']} | {t['median_actions_through_clear_or_cap']} | {stops} | {t['total_perk_purchases']} | {t['total_part_spend']} | {t['total_part_fits']} | {t['total_repair_spend']} | {t['total_workshop_credits']} |")
        lines += ["","Non-cleared careers are observed until the retry cap, a nonterminal run observation cap, or a policy blocker; none are falsely marked as a game defeat. Actual terminal run outcomes are reported separately in summary.json. All-career statistics measure effort through first clear or the observation endpoint. Success-only medians are identified separately. Simulated race time excludes time spent deciding, viewing menus, and loading. All perk purchases use earned points and real game actions; no hypothetical perk effects are injected."]
    lines += ["","## Alerts (review, not automatic balance failures)"]
    zero=[k for k,v in data["trees"].items() if v["win_pct"]==0 and k.endswith("/1")]
    lines += [f"- No winning leaf under the serviced policy in rank/difficulty {k}." for k in zero]
    lines += [f"- {w}" for w in warnings]
    if not zero and not warnings: lines.append("- None.")
    lines += ["","See raw CSVs and summary.json for seed-level comparisons and matched cash/card paths. A rate change in either direction may be intentional; never adjust merely to reach 50%.",""]
    matched=data.get("matched_policy_comparisons",[])
    if matched:
        lines += ["","## Controlled route and spending comparisons","",
                  "Same preparation and matched career seed sequences; the compared choice changes only the ceiling, reward preference, or whether points are spent. Time deltas are alternative minus baseline on pairs where both truly clear. Unresolved observations are not defeats.","",
                  "| Difficulty | Controls | Mode | Baseline | Alternative | Both clear | Baseline only | Alt only | Neither | Paired Δ races | Paired Δ days |",
                  "|---|---|---|---|---|---:|---:|---:|---:|---:|---:|"]
        for m in matched:
            lines.append(f"| {DIFFICULTY[int(m['difficulty'])]} | {m['assists']} | {'Meta' if m['meta']=='true' else 'Standard'} | {POLICIES[m['baseline']]} | {POLICIES[m['policy']]} | {m['both_clear']} | {m['baseline_only']} | {m['alternative_only']} | {m['neither_clear']} | {m['median_paired_race_delta']} | {m['median_paired_day_delta']} |")
        lines += ["","| Difficulty | Controls | Mode | Policy | F–S race counts | Below unlocked rank | Cash / cards / challenge / mystery choices | Challenge wins | Hard ordinary wins/selected | Ending active cards |",
                  "|---|---|---|---|---|---:|---|---:|---:|---:|"]
        for k,v in data.get("progression",{}).items():
            d,a,p,meta=k.split("/")
            if not 23<=int(p)<=52 or "route_rank_counts" not in v:continue
            ranks="/".join(str(n) for n in v["route_rank_counts"].values())
            selected="/".join(str(v["selected_nodes"][n]) for n in ("cash","cards","challenge","mystery"))
            lines.append(f"| {DIFFICULTY[int(d)]} | {a} | {'Meta' if meta=='true' else 'Standard'} | {POLICIES[int(p)]} | {ranks} | {v['lower_rank_passes']} | {selected} | {v['won_nodes']['challenge']} | {v.get('hard_ordinary_wins','–')}/{v.get('hard_ordinary_selected','–')} | {v['median_ending_active_card_types']} |")
    if any(v.get("total_induction_buys",0)>0 for v in data.get("progression",{}).values()):
        lines += ["","## Forced-induction build choices","","Purchases include paid replacement orders. Fitted passes include worn hardware; active-card passes require the relevant owned card and fitted hardware.","","| Difficulty | Controls | Mode | Policy | Purchases | Credits | Fitted passes | Active-card passes | First clears / careers |","|---|---|---|---|---:|---:|---:|---:|---:|"]
        for k,v in data["progression"].items():
            d,a,p,meta=k.split("/")
            if int(p) not in (23,36,37,38,39,40,41,42,43):continue
            lines.append(f"| {DIFFICULTY[int(d)]} | {a} | {'Meta' if meta=='true' else 'Standard'} | {POLICIES[int(p)]} | {v['total_induction_buys']} | {v['total_induction_spend']} | {v['total_induction_passes']} | {v['total_active_boost_passes']} | {v['first_run_clears']}/{v['careers']} |")
    if any(v.get("total_fuel_buys",0)>0 for v in data.get("progression",{}).values()):
        lines += ["","## Fuel support","", "| Difficulty | Controls | Mode | Policy | Paid orders | Fuel credits | Both upgrades fitted passes | Fuel-limited passes* |", "|---|---|---|---|---:|---:|---:|---:|"]
        for k,v in data["progression"].items():
            d,a,p,meta=k.split("/")
            if int(p) not in (23,36,37,38,39,40,41,42,43):continue
            lines.append(f"| {DIFFICULTY[int(d)]} | {a} | {'Meta' if meta=='true' else 'Standard'} | {POLICIES[int(p)]} | {v['total_fuel_buys']} | {v['total_fuel_spend']} | {v['total_fuel_supported_passes']} | {v['total_fuel_limited_passes']} |")
        lines += ["","* Fuel-limited passes use the pre-pass full-load redline supply estimate, not measured time at the limiter."]
    if any(v.get("total_wheelspin_passes",0)>0 for v in data.get("progression",{}).values()):
        lines.extend(["","### Driven wheel slip and differential","", "| Difficulty | Assists | Mode | Policy | Wheelspin passes | Tire slip energy kJ | Extra tire wear pts |", "|---|---|---|---|---:|---:|---:|"])
        for key,v in sorted(data["progression"].items()):
            d,a,p,meta=key.split("/")
            lines.append(f"| {DIFFICULTY[int(d)]} | {a} | {'Meta' if meta=='true' else 'Standard'} | {POLICIES[int(p)]} | {v.get('total_wheelspin_passes',0)} | {v.get('total_wheel_energy_kj',0)} | {v.get('total_tire_slip_wear',0)} |")
    if any(v.get("total_rotor_work_kj",0)>0 for v in data.get("progression",{}).values()):
        lines.extend(["","### Four-wheel braking","", "| Difficulty | Assists | Mode | Policy | Brake buys/cr | Rotor work kJ | Tire slip kJ | Wheel lock ms | Overshoots | Hot / boiled |", "|---|---|---|---|---:|---:|---:|---:|---:|---:|"])
        for key,v in sorted(data["progression"].items()):
            d,a,p,meta=key.split("/")
            lines.append(f"| {DIFFICULTY[int(d)]} | {a} | {'Meta' if meta=='true' else 'Standard'} | {POLICIES[int(p)]} | {v.get('total_brake_buys',0)}/{v.get('total_brake_spend',0)} | {v.get('total_rotor_work_kj',0)} | {v.get('total_shutdown_tire_kj',0)} | {v.get('total_brake_lock_ms',0)} | {v.get('total_shutdown_overshoots',0)} | {v.get('total_shutdown_hot',0)} / {v.get('total_shutdown_boil',0)} |")
    if any(v.get("total_gearbox_buys",0)>0 or v.get("total_differential_buys",0)>0 for v in data.get("progression",{}).values()):
        lines.extend(["","### Paid gearbox and differential","", "| Difficulty | Assists | Mode | Policy | Gearbox buys/cr | Diff buys/cr | Gear overloaded | Axle overloaded | LSD passes | Mechanical DNFs |", "|---|---|---|---|---:|---:|---:|---:|---:|---:|"])
        for key,v in sorted(data["progression"].items()):
            d,a,p,meta=key.split("/")
            lines.append(f"| {DIFFICULTY[int(d)]} | {a} | {'Meta' if meta=='true' else 'Standard'} | {POLICIES[int(p)]} | {v.get('total_gearbox_buys',0)}/{v.get('total_gearbox_spend',0)} | {v.get('total_differential_buys',0)}/{v.get('total_differential_spend',0)} | {v.get('total_gear_overloaded_passes',0)} | {v.get('total_axle_overloaded_passes',0)} | {v.get('total_lsd_passes',0)} | {v.get('total_mechanical_dnfs',0)} |")
    if any(v.get("total_clutch_buys",0)>0 for v in data.get("progression",{}).values()):
        lines += ["", "### Clutch support and actual slip load", "", "| Difficulty | Assists | Mode | Policy | Paid clutches | Credits | Overload passes | Friction energy (kJ) |", "|---|---:|---|---|---:|---:|---:|---:|"]
        for key,v in data["progression"].items():
            d,a,p,meta=key.split("/")
            lines.append(f"| {DIFFICULTY[int(d)]} | {a} | {'Meta' if meta=='true' else 'Standard'} | {POLICIES[int(p)]} | {v.get('total_clutch_buys',0)} | {v.get('total_clutch_spend',0)} | {v.get('total_clutch_overloaded_passes',0)} | {v.get('total_clutch_energy_kj',0)} |")
    if any(v.get("total_cooling_buys",0)>0 for v in data.get("progression",{}).values()):
        lines += ["","## Thermal preparation","", "| Difficulty | Controls | Mode | Policy | Paid orders | Cooling credits | All upgrades fitted passes | Hot coolant/oil passes | Hot charge passes |", "|---|---|---|---|---:|---:|---:|---:|---:|"]
        for k,v in data["progression"].items():
            d,a,p,meta=k.split("/")
            if int(p) not in (23,39,40,44,45,46,47,48,49,50,51,52):continue
            lines.append(f"| {DIFFICULTY[int(d)]} | {a} | {'Meta' if meta=='true' else 'Standard'} | {POLICIES[int(p)]} | {v['total_cooling_buys']} | {v['total_cooling_spend']} | {v['total_cooling_all_passes']} | {v['total_thermal_hot_passes']} | {v['total_hot_charge_passes']} |")
    return "\n".join(lines)

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--profile",choices=["quick","full"],default="quick")
    ap.add_argument("--output",type=Path,default=Path("balance-results"))
    ap.add_argument("--campaign-seeds",type=int)
    ap.add_argument("--tree-seeds",type=int)
    ap.add_argument("--strategy-seeds",type=int)
    ap.add_argument("--ranks",default="1,3,5,7")
    ap.add_argument("--difficulties",default="0,1,2")
    ap.add_argument("--assists",default="0,3")
    ap.add_argument("--policies",default="0,1,2,3,4,5,6,7,8,9")
    ap.add_argument("--race-limit",type=int,default=120,help="Technical observation cap per run, not a gameplay limit")
    ap.add_argument("--decision-limit",type=int,default=500,help="Technical observation cap for legal decisions per run")
    ap.add_argument("--driver-profile",choices=["reference","average","novice","learning"],default="reference",help="Manual driver timing; learning uses novice→average→reference on attempts 1, 2–3, 4+; assists retain real automatic behavior")
    ap.add_argument("--driver-xp",type=int,default=0,help="Existing driver XP on active manual/assisted skill tracks; zero for fresh save")
    ap.add_argument("--progression-attempts",type=int,default=0,help="Optional retry cap for matched standard/meta career sequences")
    ap.add_argument("--career-seed-start",type=int,default=0,help="Initial seed offset for separate matched career holdouts")
    ap.add_argument("--progression-careers",type=int,default=8,help="Matched retry seed sequences per selected policy/difficulty/control")
    ap.add_argument("--compare",type=Path,help="Previous summary.json (same settings)")
    ap.add_argument("--alert-delta",type=float,default=15.,help="Absolute percentage-point change to flag")
    ap.add_argument("--require-perk-purchases",action="store_true",help="Fail if no real perk purchases occur in the progression cohort")
    ap.add_argument("--require-easy-loss",action="store_true",help="Fail if every tested Easy campaign wins; use an explicit risky/novice cohort")
    ap.add_argument("--fail-on-change",action="store_true",help="Optional gate: fail when comparison flags a material change (either direction)")
    args=ap.parse_args()
    full=args.profile=="full"; counts=(args.campaign_seeds or (32 if full else 2),args.tree_seeds or (6 if full else 2),args.strategy_seeds or (128 if full else 8))
    if any(n<1 for n in counts): ap.error("Seed counts must be positive")
    for string,valid in [(args.ranks,set(range(1,8))),(args.difficulties,{0,1,2}),(args.assists,{0,1,2,3}),(args.policies,set(POLICIES))]:
        try: values=list(map(int,string.split(",")))
        except ValueError: ap.error(f"Invalid list {string}")
        if not values or len(values)!=len(set(values)) or not set(values)<=valid: ap.error(f"Invalid list {string}")
    if args.race_limit<1 or args.decision_limit<1:ap.error("Invalid observation cap")
    if not 0<=args.career_seed_start<=4294967295:ap.error("Invalid career seed offset")
    if args.progression_attempts<0 or args.progression_careers<1: ap.error("Invalid progression attempt/career count")
    if not 0<=args.driver_xp<=1000000: ap.error("Driver XP outside supported range")
    dest=args.output.resolve();dest.mkdir(parents=True,exist_ok=True)
    env=os.environ.copy();env.update(TREE_BALANCE_TAG="balance",TREE_SEEDS=str(counts[1]),STRATEGY_SEEDS=str(counts[2]),TREE_TIERS=args.ranks,TREE_DIFFICULTIES=args.difficulties,BALANCE_DIFFICULTIES=args.difficulties,BALANCE_ASSISTS=args.assists,BALANCE_DRIVER_XP=str(args.driver_xp),BALANCE_DRIVER_PROFILE=args.driver_profile,BALANCE_RACE_LIMIT=str(args.race_limit),BALANCE_DECISION_LIMIT=str(args.decision_limit),BALANCE_CAREER_SEED_START=str(args.career_seed_start))
    t=time.time()
    run(["cargo","run","--locked","--release","--example","balance_campaign","--","--catalog"],dest/"catalog.log",env)
    catalog=parse(dest/"catalog.log",dest/"catalog.csv","id,name,base_rarity",lambda f: len(f)>1 and f[0].isdigit())
    run(["cargo","run","--locked","--release","--example","balance_campaign","--",str(counts[0]),"balance","0",args.policies],dest/"campaign.log",env)
    campaign=parse(dest/"campaign.log",dest/"campaign.csv","tag,test,seed",lambda f: f[0]=="balance")
    run(["cargo","test","--locked","--release","--lib","exhaustive_tree_balance::exhaustive_route_roster","--","--ignored","--nocapture"],dest/"roster.log",env)
    roster=parse(dest/"roster.log",dest/"roster.csv","seed,tier,path_id",lambda f: len(f)>1 and f[0].isdigit() and f[1].isdigit())
    run(["cargo","test","--locked","--release","--lib","exhaustive_tree_balance::enumerate_all_routes_and_cards","--","--ignored","--nocapture"],dest/"trees.log",env)
    tree=parse(dest/"trees.log",dest/"trees.csv","tag,seed,tier",lambda f: f[0]=="balance")
    run(["cargo","test","--locked","--release","--lib","exhaustive_tree_balance::speculative_equipment_builds","--","--ignored","--nocapture"],dest/"specialists.log",env)
    specialist=parse(dest/"specialists.log",dest/"specialists.csv","strategy,seed,tier",lambda f: len(f)>1 and f[0] in {"0","1","2"} and f[1].isdigit())
    n_d=len(args.difficulties.split(","));n_a=len(args.assists.split(","));n_p=len(args.policies.split(","));n_r=len(args.ranks.split(","))
    expected=counts[0]*n_d*n_a*(2+n_p)
    if len(campaign)!=expected or len(specialist)!=3*counts[2]*n_d*n_r: raise ValueError("Missing campaign or specialist cases")
    unique=lambda data,keys: len({tuple(row[k] for k in keys) for row in data})==len(data)
    if not unique(campaign,["test","seed","difficulty","assists","policy"]) or not unique(specialist,["strategy","seed","tier","difficulty"]) or not unique(tree,["seed","tier","difficulty","service","path_id","card_choices"]): raise ValueError("Duplicate cases")
    if len(group(tree,["seed","tier","difficulty","service"]))!=counts[1]*n_r*n_d*2: raise ValueError("Missing tree configuration")
    if any(int(r["fouls"]) for r in campaign): raise ValueError("Reference driver unexpectedly fouled")
    commit=subprocess.check_output(["git","rev-parse","HEAD"],cwd=ROOT,text=True).strip()
    # A staged working-tree experiment must not masquerade as a released commit.
    dirty=subprocess.check_output(["git","status","--porcelain","--untracked-files=no"],cwd=ROOT,text=True).strip()
    actual_paths=group(tree,["seed","tier","path_id"])
    if not unique(roster,["seed","tier","path_id"]) or set(actual_paths)!={(r["seed"],r["tier"],r["path_id"]) for r in roster}: raise ValueError("Every planned route must be present in tree results")
    if any(len(group(rows,["difficulty","service"]))!=n_d*2 for rows in actual_paths.values()): raise ValueError("A planned route is missing a difficulty/service combination")
    data=summaries(campaign,tree,specialist,roster,catalog)
    if args.progression_attempts:
        run(["cargo","run","--locked","--release","--example","balance_campaign","--","--progression",str(args.progression_careers),str(args.progression_attempts),args.policies],dest/"progression.log",env)
        progression=parse(dest/"progression.log",dest/"progression.csv","career,difficulty,assists",lambda f: len(f)>1 and f[0].isdigit() and f[1].isdigit())
        data["progression"]=progression_summary(progression,args.progression_careers,args.progression_attempts)
        data["matched_policy_comparisons"]=matched_policy_comparisons(progression)+matched_policy_comparisons(progression,30)
        if len(data["progression"])!=2*n_d*n_a*n_p: raise ValueError("Missing matched retry mode group")
    data["metadata"]=dict(commit=commit,dirty=bool(dirty),profile=args.profile,seed_counts=list(counts),ranks=args.ranks,difficulties=args.difficulties,assists=args.assists,policies=args.policies,driver_xp=args.driver_xp,driver_profile=args.driver_profile,race_limit=args.race_limit,decision_limit=args.decision_limit,career_seed_start=args.career_seed_start,progression_attempts=args.progression_attempts,progression_careers=args.progression_careers if args.progression_attempts else 0,seconds=round(time.time()-t,2))
    warnings=[]
    if args.compare:
        old=json.loads(args.compare.read_text(encoding="utf-8"))
        assert_matching_profiles(data["metadata"],old["metadata"])
        warnings=compare(data,old,args.alert_delta)
    data["review_alerts"]=warnings
    (dest/"summary.json").write_text(json.dumps(data,indent=2),encoding="utf-8")
    (dest/"report.md").write_text(report(data,warnings),encoding="utf-8")
    print(f"Saved {len(campaign)} campaign/driver cases, {len(tree)} exhaustive leaves, {len(specialist)} specialist simulations to {dest}")
    if args.require_perk_purchases:
        if not data.get("progression") or not all(t["total_perk_purchases"]>0 for t in data["progression"].values()): raise ValueError("Progression cohort did not exercise real perk purchases")
    if args.require_easy_loss:
        easy=[r for r in campaign if r["test"]=="campaign" and r["difficulty"]=="0"]
        if not easy: raise ValueError("No Easy campaigns in the requested loss-risk cohort")
        if wins(easy,"outcome","win")==len(easy): raise ValueError("Every Easy risk scenario won: review difficulty/choices")
    if args.fail_on_change and warnings: sys.exit(2)
if __name__=="__main__":
    main()
