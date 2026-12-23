# Headless game balance

Run from the repository root with Rust stable and Python 3 (standard library only).
No browser, renderer, real-time waiting, or manual controls are required.

```sh
python3 scripts/balance.py --profile quick
python3 scripts/balance.py --profile full --output balance-results/full
python3 scripts/balance.py --profile full --output balance-results/new --compare balance-results/full/summary.json
```

- **Quick**: 2 campaign seeds, 2 tree seeds, 8 specialist seeds; all three difficulties and manual/both assists. Intended for every relevant push.
- **Full**: 32 campaign seeds, 6 tree seeds per selected rank, 128 specialist seeds; same difficulty/control coverage. Run on demand in GitHub Actions or locally.
- Use `--campaign-seeds`, `--tree-seeds`, `--strategy-seeds`, `--ranks 1,3,5,7`, `--difficulties 0,1,2`, `--assists 0,3`, `--policies 0,1,2,3,4,5,6,7,8,9` to select a matched experiment. Additional policies 10 and 11 use more proactive maintenance (80% threshold). Policies 12 and 13 seek challenges or choose a seeded random legal path with a lower maintenance budget. Use `--driver-profile average` or `novice` to simulate slower launch reaction and less accurate upshifts. The Easy risk CI cohort tests 16 seeds on policies 12/13 with novice manual control; its only numerical gate is that at least one campaign loses, not an arbitrary target win rate. No implicit random seed; each profile repeats seed indices starting at zero.

The public Rust session API drives the whole campaign; the isolated tree fixtures run the same game rules but install an initial rank-appropriate assembly to separate tree difficulty from the economy. The tree test enumerates **every connected path** and every actual revealed card choice, without rerolls/ban actions; a separate campaign policy exercises finite bans and rerolls when current cards do not fit. The specialist test follows policies that can buy and fit real components only when legally in stock and affordable. A dormant prerequisite is deliberately not treated as a failed test. The campaign uses no injected cash, medals or inventory, and treats immobilization, terminal loss, and the race/action cap as separate outcomes. Reference manual inputs use reaction and shift timings rather than physics shortcutting. Curves and performance therefore reflect the same implementation as the released game.

Read `report.md` first, then `summary.json` and the raw `*.csv` files; the three raw execution logs are retained. Inspect zero-win rank/seed clusters, median race counts and maintenance/workshop cash, active vs dormant build survival, and matched cash/card routes. Leaf-count rates are not player win rates; many card branches can arise from the same tree. No expected 50% win/loss rate or guaranteed build. Optionally use `--fail-on-change` with an explicitly selected comparison and threshold when a frozen balance is desired. A change can be a legitimate intended difficulty change, so comparisons flag material differences both upwards and downwards without automatically failing. Missing/duplicate cases, unparsable data, driver fouls, and simulator/test failures are actual test failures. The committed v12 quick reference preserves the pre-tuning data. CI now compares to the provisional v14 quick reference (Easy corrected, v13 initial-balance reference retained), generated with the exact quick seed profile, and flags large shifts. These are not arbitrary win-rate targets; replace the reference deliberately when adopting a new tested balance. Keep a previous `summary.json` to compare the same seed profile as cards, perks, vehicles, and progression evolve. Use `--driver-xp 300` to test the existing max-level driver experience baseline separately from fresh saves. Add explicit profile parameters for future meta-perk levels when they become real mechanics; don't inject hypothetical synergies into the baseline.

The separate **Headless gameplay balance** workflow runs on relevant pushes/PRs and supports manually choosing full coverage. It publishes a Markdown Actions summary and the underlying evidence CSVs as artifacts.

## First-clear progression comparison

Run `python3 scripts/balance.py --profile quick --ranks 1 --difficulties 0,1 --assists 3 --policies 3,5 --progression-careers 8 --progression-attempts 5 --output balance-results/retries`. Each matched career follows the same sequence of attempt seeds and stops at its first legitimate victory or the retry cap. The standard arm resets driver skill XP each run; the meta arm carries exactly the earned XP, following the currently implemented save behavior. No hypothetical currency, future perk, or harder meta starting modifier is injected. The report counts first-run clears, clears by attempt, capped/uncleared careers, cumulative passes, race seconds (120 Hz), accepted gameplay actions and in-game days. This is a framework for comparing total effort once permanent *purchasable* progression exists. Do not mistake race-only simulated seconds for human wall-clock playtime. Additional meta-mode handicap and purchases must be implemented and calibrated together.

The workflow also runs this matched 8-career / five-attempt reference for Easy and Normal with both control profiles. Its current comparison file records **driver-XP-only** behavior, exactly the current game, and warns on shifts in career clear rate, capped attempt count or race time. The intended future mode difficulty curve is a design target, not a fabricated benchmark result. Its additional purchasable progression must use real persistent state once implemented.

## Long vs rushed campaigns

Use `--policies 14,15,16 --race-limit 800 --decision-limit 6000` to compare immediate championship entry, prepared builds, and deliberately extended low-rank farming. These policies use real seeded rank ceilings, market listings, legal part purchase/fitting/sale, maintenance and jobs. Technical caps are observation boundaries, not defeat; an observed but nonterminal run does not trigger a meta retry. Per-run reports distinguish terminal defeats, capped observations and blocked states, with resolved win rates and spending on upgrade parts. The purchasable progression perk layer is still a separate upcoming mechanic: do not treat its prospective benefits as simulated acquisitions before the real purchase path exists.

## Actual purchases in standard and meta modes

The six-track progression tree is now wired to the real run journal. Policies 17 (perks first, rush), 18 (balanced preparation), and 19 (parts first, extended farming) spend real points through the purchase action and exchange actual market credits for physical parts. Use `--policies 17,18,19 --race-limit 300 --decision-limit 2000 --progression-careers 8 --progression-attempts 5`. On each retry, standard resets earned progression points and leveled perks; meta carries actual ending balances and packed levels. The benchmark verifies both, records purchases and point spend, and does not treat a censure as a defeat. The original v14 XP-only comparison remains historical; use a new same-rules profile to compare purchases. These provisional costs and gains are for initial testing, not final tuned balance; mode-specific extra difficulty needs calibration against the actual results.

### Expanded decisions and opportunity costs

Policies 14/17 are deliberately rushed, not well-serviced reference runs: they limit workshop earnings to low cash, defer preventive maintenance, and enter eligible championships immediately. Policies 20 and 21 pursue clutch/tire cards even when dormant, seek the required equipment through the actual market, and buy affinity/synergy/promotion perks with earned points; policy 22 chooses seeded routes and cards without optimizing the build, while spending points on a fixed order. These are heuristic player profiles, not guaranteed recipes. Draft controls are used on clearly unsuitable offers only. Reports include each career's actual part spend, installs, sales, repair and package/vehicle spend, jobs, waits, failed editions, bans and rerolls. Rates and censored careers must be interpreted with the matched seed roster, difficulty and control profile, not forced to a target.

### Rules v17 calibration (provisional, development branch)

The selected experimental configuration changes rival reference multipliers to 1.005/0.985/0.955 (Easy/Normal/Hard), a fixed 0.99 persistent-mode factor, and final-only multipliers 0.955/0.945/0.935. No adaptive handicapping, forced losses or forced wins; purchased perks do not affect opponent pace. This gives the final opponent a pace appropriate to a prepared car rather than an automatic win on qualification. Hard's earlier rounds are slightly more forgiving than before.

Actual reference-driver matched cohorts (manual + both assists, 24 seeds 0–23 and separate 32 seeds 2000–2031; 300 races/1800 decisions observation only):

| Difficulty | Policy | Calibration wins / 48 | Holdout wins / 64 |
|---|---|---:|---:|
| Easy | Rush championships | 30 | 39 |
| Easy | Prepared build | 46 | 60 |
| Easy | Perks-first rush | 32 | 29 |
| Easy | Balanced preparation | 44 | 64 |
| Normal | Rush championships | 18 | 13 |
| Normal | Prepared build | 44 | 60 |
| Normal | Perks-first rush | 18 | 15 |
| Normal | Balanced preparation | 44 | 62 |
| Hard | Rush championships | 3 | 3 |
| Hard | Prepared build | 36 | 52 |
| Hard | Perks-first rush | 6 | 4 |
| Hard | Balanced preparation | 38 | 48 |

Denominators include observation-censored and policy-blocked runs, NOT labelled defeats. See individual raw results for actual failures and censures. Easy rushed average driver with paid perks, matched 12 career seeds × 2 control modes: standard 15/24 first clears, persistent 8/24; balanced prepared 22/24 and 23/24 respectively. These are model results, not human population rates nor guarantees. Long farming is slower but can substantially improve odds; some prepared cohorts clear every observed seed, which requires further holdout and poor-choice/skill testing, not artificial failure injection. The `--career-seed-start` option supports separate matched holdouts without selecting favorable seeds. Compare metadata includes the offset.

### Rules v18 persistent-mode refinement and learning scenario

The v17 results showed a meaningful difference between rushing and preparing; balanced careers had similar elapsed race counts in standard and persistent modes. Very long prepared Hard careers in persistent mode were frequently right-censored, not defeated. An independent holdout (seeds 4000–4007, 8 careers per driver/control/policy/mode) compared two reversible variations: higher real earnings ([2,4,3,6] versus [1,3,2,4]), and a gentler fixed rival factor (0.995 versus 0.99). Selected the latter for more comparable progress while keeping the higher initial challenge and all paid perks, neutral base draws and mode-specific accrual. With the original earnings, the gentler factor raised observed Hard long clears from 9/16 to 15/16, with the other observation right-censored. The same cohort's Normal long clears rose from 12/16 to 16/16; balanced Easy/Normal retained 16/16 observed clears. This is not a guaranteed strategy; first-run rush and specialist outcomes still vary substantially with seeds and decisions.

Use `--driver-profile learning` for an explicit illustrative progression in mechanical timing: attempt one uses novice timing, attempts two and three use average timing, fourth and later use reference timing. In both modes, only manual control inputs change; the in-game XP and progression ledgers still use the actual award/purchase/reset/carry rules. This is a sensitivity test, not an estimate of how rapidly a human learns. A constant novice (or average/reference) profile remains available as a control. Technical caps are observation-only; no retry after a nonterminal cap.

Learning sensitivity test on 6 independent seeds 6000–6005 × both input-control modes × 3 difficulties × 3 policies × 2 persistence modes: 216 careers, 466 actual attempts. Easy rushed first clears standard/meta were 3/12 and 4/12; observed clear by five attempts was 12/12 and 10/12. Normal balanced was 8/12 and 6/12 first, 12/12 and 12/12 observed clear; Hard balanced 6/12 and 5/12 first, 9/12 and 8/12 eventual. This is evidence that input-learning can matter without a persistent perk advantage, not a literal prediction of new player behavior.

Policy 23 is a separate adaptive long-farming strategy. Policy 19 retains its strict permanent 0.45 s readiness margin and can be censored even at 600 races because the policy refuses an eligible championship. Policy 23 keeps preparing, buys the available real packages when a card-raised rank outpaces the installed assembly, and gradually reassesses willingness to enter after extended farming (8/30/60-race decision heuristics, not gameplay limits). No underlying race or eligibility rules are changed by the policy.

Hard long-run stress test, 8 matched seeds 0–7 × both controls × two modes, 600-race observation/5,000 decision cap: strict policy 19 cleared 12/16 standard and 6/16 persistent, with 4/10 censored; median cumulative observation effort 246/600 races. Adaptive policy 23 cleared 16/16 standard and 15/16 persistent, median 168/191 races; one persistent career remained censored. This identifies rigid benchmark strategy as a major contributor to apparent stagnation, rather than a forced gameplay cap or a need to guarantee the RNG. The adaptive cohort still incurred failed attempts, so an observed career clear is not a guaranteed individual run.


### Controlled route economy and perk opportunity costs (M32)

Policies 24–29 use policy 23's exact adaptive maintenance, parts, package, championship and card-selection policy. Only the selected economic choice changes: F-only ceiling (24), automatic ceiling (25), ordinary card-first (26), cash-first (27), challenge-first (28), and no paid perk spending (29). No lower-rank choice is forced to a higher rank; unlimited trees remain legal. Policies 30–34 separately compare the same preparation with actual available draft tools on unsuitable offers: ordinary adaptive spending (30), basic draft tools without buying perks (31), saving for extra choices/rerolls/blocks (32), category/synergy (33), or owned-card upgrades (34). Focused strategies save for their next preferred level rather than automatically spending spare points. The user can still make any allowed choice.

The report adds matched career outcomes against the corresponding control (23 for 24–29; 30 for 31–34), counts successes unique to each choice, and computes paired race/day differences **only where both actually clear**. It records each attempted run's actual race-tree rank distribution, races below the unlocked rank, selected and won reward nodes, ending credits and owned/active cards. Censored or blocked careers are never treated as defeats by paired comparisons. A favorable cohort is not an optimal recipe, nor a guarantee; an adaptive agent can still be wrong. Calibration runs should use independently selected seed ranges and report first-run as well as eventual clears.

```sh
python3 scripts/balance.py --profile quick --campaign-seeds 1 --tree-seeds 1 --strategy-seeds 1 --ranks 1 --difficulties 0,1,2 --assists 0,3 --policies 23,24,25,26,27,28,29,30,31,32,33,34,35 --driver-profile average --career-seed-start 9100 --race-limit 450 --decision-limit 3500 --progression-careers 2 --progression-attempts 4 --output balance-results/route-economy
```


### Rules v19: hard ordinary risk premium

An ordinary hard node now awards one additional progression point on a real victory, shown as the guaranteed progression reward in the route tooltip. Standard ordinary wins earn 3 (hard 4); persistent ordinary wins earn 1 (hard 2). Optional challenge nodes keep their existing 6/3 points, card and cash reward, with no stacked extra point. Rivals and championship qualifications are unchanged. A red light or loss earns zero; the map preview and core award use the same function. No new category affinity or guaranteed card is introduced. Policy 35 isolates hard ordinary node selection. Alpha v18 saves require a new save.

Controlled v18 evidence: 672 careers (901 attempts) on seeds 9100–9107 × both controls, 3 difficulties and 2 modes, through up to four real attempts. The F-only strategy is slower than Auto on many cohorts. On Normal, cash-first initially cleared 15/16 per mode compared with card-first 14/16 standard, 13/16 persistent; on Hard, cash-first cleared 15/16 standard careers and 11/16 persistent (1/5 observation-censored), versus card-first 16/16 each. For Hard persistent, the respective median total race counts are 450 and 163. Lower-rank farming and cash-first are therefore situational, not universal optimal paths. Separately, 360 careers/404 attempts with controlled perk orders (seeds 9200–9205) show draft-choices-first as useful on Hard persistent: 10/12 first clears vs 12/12 free-tools-only, but median all-career effort 140 vs 198 races. Perks can improve speed without guaranteeing the result. These are observed synthetic policies, not human win probabilities.

Candidate v19 evidence: 480 matched careers/588 attempts comparing adaptive, cards, cash, challenges and hard ordinary choice on seeds 9100–9107. Hard persistent card-first cleared 16/16 careers, cash-first 12/16, hard-ordinary-first 15/16 (only 7/16 first tries). No route was made compulsory. A further 864 single-run scenarios (24 seeds 2000–2023, both modes, both controls, 3 difficulties, rush/paid rush/prepared) showed standard Easy unprepared rush 30/48, Normal 11/48, Hard 2/48. In 384 independent single-run scenarios (seeds 11100–11115), standard paid-rush/prepared had Easy 19/32 vs 30/32, Normal 9/32 vs 28/32, Hard 0/32 vs 26/32. Persistent paid-rush/prepared had Easy 16/32 vs 30/32, Normal 8/32 vs 30/32, Hard 1/32 vs 19/32. Small cohorts occasionally achieve all clears, but neither the mechanics nor the benchmark imposes guaranteed wins. Keep this as an initial balance reference, not a universal win-rate target.

All evidence uses actual paid parts, service, workshop time, and progression as applicable. The new risk premium is intentionally on progression points rather than increasing card odds, preserving the neutral base card draw and the distinct value of challenge tiles.
