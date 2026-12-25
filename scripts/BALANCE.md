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

### Rules v20: physical forced induction

The two starter Civic configurations are retained. The exclusive induction family contains the atmospheric assembly (9), a street turbo kit (10), a Roots blower kit (11), and a deliberately incompatible manifold kit (12). Induction uses actual rolling-shelf stock and paid reorder/delivery, distinct IDs, installation and old-part retention. Races, healthy reference rank and settled dyno curves share the same pressure/torque model. Race boost has a transient response; boost on the dash is live, is not an estimate, and the DSP receives the same pressure signal. Parts wear independently; a worn kit delivers proportionally less boost, and at zero condition the alpha abstraction bypasses boost instead of immobilizing the vehicle. Rescue kits restore the active assembly. All figures are provisional game-scale fixtures, not calibrated component data.

Turbo 7 psi, 3 kit wear points/pass and +2 engine wear; Roots 5 psi, 2 kit wear points/pass and +1 engine wear, with earlier response and a belt-drive loss. Both compete for the same physical slot. Boost cards 19 and 20 accumulate with the other run bonuses (no part swap); their matching underlying hardware is required for effects. The card may appear before fitting and becomes dormant after removal. Promotion/level rules and default neutral rolls are unchanged. No turbo-specific adaptive card odds are applied without purchased progression perks.

Case 23 stays the M32 adaptive baseline. Policies 36 and 37 prioritize actual turbo or blower purchases and corresponding cards. Policy 38 speculates on the hardware implied by available owned cards. They maintain a cash reserve and pay for replacement orders; unavailable equipment remains unavailable. Use `--policies 23,36,37,38 --progression-careers 8 --progression-attempts 3 --career-seed-start 12000 --race-limit 450 --decision-limit 3500`. The report includes paid induction purchases, spending, fitted passes, and fitted passes with an active matching bonus, distinguishing censored observations from losses. These cohorts must not be interpreted as human-player rates. Initial higher wear was revised after observing expensive repeated replacements in Hard. Standalone supporting fuel, cooling and drivetrain components, extra vehicles, detailed compressor maps, heat/oil failure modes and OEM-calibrated sounds remain later content.

Initial matched v20 comparison: 384 careers / 589 attempts (seeds 12000–12007, both modes, both controls, 3 difficulties), 540 exhaustive route/card leaves and 9 isolated specialist simulations. In the original Easy finale calibration, Hard careers cleared 30/32 baseline, 23/32 turbo-first, 28/32 Roots-first and 25/32 speculative boosts; median races among actual clears were 169.5, 269, 164.5 and 129 respectively. Each of the three alternative policies cleared two paired careers the baseline did not and each improved elapsed race count in 34–40 jointly successful pairs, yet also lost some careers the baseline cleared. This is a meaningful risk/effort trade-off, not guaranteed success. Hard persistent turbo-first remains expensive: supporting fuel/cooling/driveline components and more adaptive purchasing should be tested as those systems expand.

The expanded neutral card pool regressed the previous Easy rush calibration (same reference seeds 2000–2023 and controls: v19 30/48 unprepared standard rushes vs first v20 22/48). Two static final rival pace candidates were tested with all other rules unchanged: multiplier 0.965 yielded 26/48, and 0.975 yielded 32/48 (66.7%). The selected v20 Easy final multiplier is 0.975, about +0.211 s versus 0.955; Normal/Hard, card odds, route pacing, physics, and economy are unchanged. Prepared Easy retained 46/48 standard and 46/48 meta clears; first-run rush still fails often, and no outcomes are forced. Paid rush was 34/48 standard and 36/48 persistent in these matched synthetic reference scenarios. This is one calibration cohort, not a human win probability; independent cohorts are recorded separately.
Independent Easy validation (seeds 11100–11115, reference driver, both controls): standard unprepared 21/32, persistent unprepared 19/32; standard paid rush 21/32, persistent paid rush 22/32; adaptive preparation 32/32 and 28/32 respectively. A perfect small prepared cohort is not a mathematical guarantee (46/48 in the other cohort). Poor decisions and risk still produce real failures.

### Rules v21: supporting fuel delivery
- The Civic's two separate fitted families are electric pump (13 stock, 14 high flow) and a set of injectors (16 stock, 17 high flow). Compatible references can be ordered from the catalog; standard delivery 2 days, express 1 day, with existing installation, used-part resale, per-car identity and rescue kit logic. Incompatible families 15/18 cannot be fitted or ordered; no cash or part grants. New artwork is generated from the reproducible procedural 3D models. No fuel tank management yet.
- Costs: pump 22/47 cr; injectors 30/64 cr (stock/high flow), express +10. The package's naturally aspirated reference is normalized to 100% flow; existing complete-build packages are the sizing baseline, not an absolute measured cc/min. Stock pump 134%, injectors 129%; upgraded each 185%. A higher RPM or power card and boost raise demand. Boost contribution includes a fixed enrichment proxy (1.55 × gauge boost / 14.7), calibrated against a matched driving-input pass rather than redline-only restriction. Underdelivery scales actual torque conservatively (ECU-safe derate); pump flow shortage lowers a *relative differential pressure proxy*, which also reduces achievable injector flow. No OEM pressure, injector duty-cycle waveform, AFR, lean damage or actual fuel mass consumed is claimed. Load and RPM determine demand; low throttle may be fully supplied by stock. Same formula on race, healthy rank and dyno; lack of fuel at high load is not a guaranteed race loss.
- Each boosted completed pass consumes 2 condition points for stock fuel components and 1 for upgraded ones; worn capacity scales 72–100% until zero health prevents starting. Condition hidden until separate tests. Existing naturally aspirated baseline gets no additional per-pass fuel wear in this slice. Repair kits restore both without time. Active and parked hardware never share identities or condition.
- Policy 39 turbo + pump/injectors, 40 Roots + both, 41 turbo + pump only, 42 turbo + injectors only, 43 speculative support after owning a boost card. Profiles 36–38 retain their preferred induction and buy emergency replacement fuel components; 23 stays adaptive unboosted. All spend real credits on available orders and retain the same policies for routes and perks. No extra draft bias or guaranteed build. Catalog fuel support is available for planning; actual turbo/Roots offer remains seeded and uncertain. Fuel-limited passes are counted from pre-pass full-load redline supply; not time at redline. Run: `--policies 23,36,37,38,39,40,41,42,43 --progression-careers 6 --progression-attempts 3 --career-seed-start 12000 --race-limit 450 --decision-limit 3500`.
- v21 invalidates previous alpha builds. The M17 steering wheel palette regression is corrected in independent commit 70e6fdb (original blue-charcoal gradients, newer grain retained).

### Rules v22: cooling, heat retention and joint engine limits
- Three separate physical cooling families: radiator (19/20, 25/50 cr), oil circuit (21/22, 22/44 cr), charge-air cooling (23/24, 25/57 cr). The basic charge cooler represents the induction kit's reference exchanger; the slot has no effect without boost. New references can be ordered through the same catalogue, express +10 cr, same delivery, fitting, spare retention, used resale, compatibility and per-vehicle identity. Procedural cel-shaded radiator, oil cooler and intercooler models are bundled.
- Coolant, oil and intake each have Celsius lumped states and separate heat inputs, capacity/rejection coefficients and airflow. Ambient is fixed 22°C for the current test track. Pre-staging warm-up is implicit: at least 85°C for coolant/oil without erasing prior heat. Radiator and oil performance also depend on fluid condition. Cooling efficiencies are normalized fixtures, not calibrated heat-exchanger kW. Increments from actual delivered load, RPM, boost and engine effort; moving airflow and independent capacity determine heat rejection. Radiator high flow 1.75, oil cooler 1.85, intercooler 1.75 relative, wear scales effective coefficient 50–100%. Overheated coolant (>103°C), oil (>120°C) or boosted intake (>45°C) create protective torque limits; never a power bonus. Inactive charge cooler never increases NA power.
- Crucial coupling: v21 fuel ceiling and thermal ceiling are compared against the same unrestricted requested combustion load (minimum, not multiplication of duplicate loss). Fuel demand and rail-pressure proxy decrease as thermal protection reduces the allowed load, but hotter air cannot magically improve power by releasing a fuel bottleneck. Race and dyno share the same core equations; dyno previews keep a separate local temperature state and actual samples without rewriting the save.
- Completed racing passes retain thermal state, ceding passive cooling for observed runoff duration. Stage warm-up is implicit for this alpha. Championship pit idle time provides 40 seconds of cooling per abstract tick; normal-day actions and wait cool both cars according to the existing day clock. Condition damage from peak coolant >110°C and oil >130°C; radiator/charge/oil part wear only under respective hot workload. Zero radiator health immobilizes the car; oil/charge deterioration can still limit capacity, no fabricated catastrophic failure mode. Rescue kit restores all condition without cooling or advancing time. Diagnostic only reveals part condition after selected checks, while measured temperatures remain visible. Race coolant instrument and dyno temperature readouts are real state.
- Compare 39/40 (turbo/Roots + fuel), 44 radiator only, 45 oil only, 46 intercooler only, 47 all thermal support, 48 waiting strategy without hardware, 49 Roots + both fuel and all thermal support; all share adaptive policy 23. Cooling orders are paid and time advances. Metrics include actual peak temperatures (tenths °C), thermal-hot and hot-charge passes, purchased/fitted components and spending. Manual no-delay repeated pass stress probes and rested controls complement the real career bench; no free cooling purchases or hidden odds.
- Run: `--policies 23,39,40,44,45,46,47,48,49 --driver-profile average --progression-careers 6 --progression-attempts 3 --career-seed-start 12000 --race-limit 450 --decision-limit 3500`. Previous alpha saves invalidated (v22). No absolute OEM temperatures under specific duty cycle, coolant quantity or chemistry, true gas-density compressor map, knock chemistry, oil pressure, fans/thermostat component control, or complete drivetrain models at this stage.

- Separate hot-lap profiles 50 baseline, 51 waits if coolant >100°C or oil >115°C before service, 52 buys all cooling. All use turbo + fuel support, inspect at four-pass intervals unless immobilized, skip otherwise-unnecessary jobs, and use the same 45-point ordinary service threshold, keeping more residual heat. Championship prep remains legal and unchanged. This explicitly tests low-intervention successive passes; cautious workshop profiles cool pass-to-pass as a real benefit of spending time, not an artificial forced overheat.

### Rules v23: clutch torque capacity and RPM slip

- Nominal clutch torque limits are alpha fixture values at the engine shaft (420 / 750 / 1250 / 2200 N·m). Four compatible catalogue references; incompatible part remains separate. Capacity falls with friction lining condition and temperature. Upgrading a clutch cannot add engine torque.
- Race model: static and kinetic friction, effective rotational inertia, 120 Hz torque balance, engine/shaft RPM mismatch, continuous heat accumulation (friction torque × relative angular speed), fade, and overload wear; shift synchronization has finite friction and a continuous RPM transition. Actual wheel/road tire slip remains a separate existing contact proxy. No claim of a complete torsional driveline or OEM clutch match.
- Dyno uses uncapped engine output and actual capped coupling; roller/hub output reflects clutch slip. Bench heat stays local. Installed clutch temperature and overload history are vehicle-local, cool with time, and are not restored by an instant repair kit.
- Additional controlled policies 53–55 share the adaptive route/perk/maintenance profile: neglect supporting clutch capacity, buy the minimum nominal capacity, or buy a torque reserve. All use real orders, delivery and fitting, no injected upgrades. Reports include overload passes, friction energy, paid clutch counts and cost. `cargo run --release --example clutch_probe` gives a matched component matrix; `-- --trace` records acceleration, shifts and throttle release at 120 Hz.
- v23 saves require a new run. UI test fixtures are regenerated using actual accepted action/tick journals.
- Four independent material/geometry profiles: stock organic (420 N·m, 6.5 kg, two faces), reinforced organic (750 N·m, 7.2 kg, two faces), ceramic-metal competition (1250 N·m, 5.3 kg, two faces), multi-disc drag (2200 N·m, 9.5 kg, four faces). Torque capacity uses friction coefficient, clamp load, effective friction radius and face count; thermal capacity, fade onset and energy-to-wear differ by material. These are synthetic type-level reference parts, not measured manufacturer specifications. The pressure assembly contributes its ring inertia separately.
- Flywheel is a separately fitted, paid and replaceable family, stock 8.0 kg / 0.109 kg·m², lightweight 4.8 kg / 0.058 kg·m², heavy 10.8 kg / 0.152 kg·m². Total engine-side inertia combines fixed crank/engine contribution, clutch assembly and flywheel. Inertia affects neutral rev response, clutch slip and shift synchronization, and reflected effective mass during coupled acceleration. No direct steady-state torque increase. Flywheel surface condition participates in coupling and wear. Engine-side motion uses the alpha gear-coupling target (not a measured input shaft). A full torsional/wheel shaft model and engineering-calibrated components are future tasks.
- Policies 56 and 57 compare paid light and heavy flywheels with the minimum-rated clutch policy. Reports include flywheel cost, purchase and fitted pass counts. `cargo run --release --example clutch_probe -- --flywheel` records matched free revving; `--trace` records actual engine RPM, gear-coupling target, torque, slip and temperature.

### Rules v24: gearbox, final drive and differential
- Four 5 MT gearbox families: stock 600 N·m input rating (42 cr), reinforced 1050 N·m (76 cr), close ratio 950 N·m (87 cr), drag 1800 N·m (115 cr). Ratios are relative to this alpha's existing engine-speed/vehicle-speed curves; the tuned stock tractive envelope and legacy RPM offset remain, not an OEM gearset. Ratios modify speed ceiling, crank-to-wheel torque multiplication and shift crossover consistently. No direct engine torque increment. Shift cut includes installed gearbox response and existing wear; no fake gear slip. Mesh efficiency 0.96, 0.95, 0.955, 0.95 respectively; legacy stock envelope already includes stock losses, hence apply normalized relative efficiency.
- Separate differential assemblies: open stock 5000 N·m ring-gear rating (38 cr), helical 6500 (70 cr, torque bias 3:1), plated 10000 (96 cr, bias 4:1 + 140 N·m preload), short helical +12% ratio 6500 (85 cr), long open -10% ratio 6500 (66 cr). Final-drive ratio changes speed/tractive torque, with no crank HP increase. A helical unit cannot conjure grip when its weak contact has zero resistance; plate preload permits limited transfer. Equal contacts get no extra grip. Seeded left/right asymmetry and contact ceilings are derived from legacy calibrated open-differential contact loss; not a full two-wheel rotational/contact solver.
- Actual clutch-transmitted torque drives gear and differential fatigue. Differential ring load includes gear multiplication and mesh efficiency. Gearbox input speed for heat uses coupled shaft slope, not flared engine RPM; dyno uses actual reflected roller/hub speed. Heat from transmission losses and fatigue depending on load/capacity, material fixtures and current wear; overload wear accumulated fractionally across passes, not rounded away. Zero remaining fatigue-health during a pass interrupts drive (no time, mechanical DNF, not red light). The existing runoff simulation coasts down from actual location/speed. Hardware failure does not cause fictional tooth slip, and cause is not revealed before inspection. Separate health, temperature, identity, ordering, compatibility and fitment; repair kit restores health not temperature. Existing generic gearbox replacement is explicitly stock and returns removed assembly.
- Current fixture only models FWD 5 MT; full individual gear/shaft/bearing/synchronizer mechanics, discrete backlash, tooth stress, multi-axle/torsen center designs and calibrated OEM maps are future work. Dyno's isolated pull uses same gear ratio/efficiency/fatigue and can abort without changing the save.
- Matched policies 58 (no uprating, stock repairs allowed), 59 (minimum rating), 60 (reserve), 61 (close ratios/short LSD where rated), 62 (long final drive where rated), 63 (drag gearbox/plated LSD where rated). All actual paid repairs and deliveries; count legacy gearbox replacement purchases too. Report per-family spend, loaded passes, overload, estimated fatigue and mechanical DNFs separately from timing fouls. Probe with `cargo run --release --example gear_probe`, `-- --trace`, `-- --contacts`. New v24 save required.
- Engineering direction references: MathWorks, [Model Gears with Losses](https://www.mathworks.com/help/sdl/ug/model-gears-with-losses.html); Eaton, [Detroit Truetrac FAQ](https://www.eaton.com/ca/fr-ca/products/differentials-traction-control/aftermarket-differentials/detroit-truetrac-faqs.html). Reference physical principles only; not manufacturer-calibrated part data.

### Rules v25: individual driven wheels and shaft coupling

- The modern FWD race now solves both driven wheels independently: angular inertia, contact slip, longitudinal force, dynamic front axle load, actual carrier speed, static/kinetic clutch coupling and engine inertia. Four internal substeps per 120 Hz tick, seven projected-impulse iterations. Open differential distributes equal torque; limited-slip transfers torque from faster to slower within bias/preload and dissipates energy. No extra grip created on equal contacts. The fixed physical ratios use a 6900 RPM stock reference, so changing the limiter does not change gear teeth. Actual engine RPM and wheel angular motion feed gauges, sound and sprites. Independent slip energy/temperature follows each driven tire; additional condition wear is aggregated at the existing tire-set level. Per-car temperatures persist; repair kits do not remove heat.
- Synthetic FWD reference: 1040 kg, 0.285 m radius, 2.62 m wheelbase, 0.48 m CG height, 62% static front load, 1.45 peak reference friction. Road asymmetry is deterministic from the seed, not measured pavement. Street/drag/endurance tires have separate inertia, slip peak, sliding coefficient and energy behavior. Passive rear-wheel inertia affects translational mass. Actual low-speed slip is regularized; slip above 100% is possible. No measured OEM tire curve, lateral force, carcass model, manual clutch, multiple driven axles or independent brake runoff solver yet. Dyno uses local coupled shaft/rotor inertia and finite clutch coupling without changing save state. Legacy reference fixtures retain their own solver.
- Matched physical probe: same S-build and gearing: open 12.566 s, helical 11.955 s, peak transfer 106.1 N·m. Weak clutch 19.505 s and 2.248 MJ friction work, vs correctly rated 58.3 kJ. Drag tire 11.978 s with less contact energy than street helical; not a universal speed advantage. Run `cargo run --release --example wheel_probe` or `-- --trace`. Policies 64/65/66 select open/helical/plated via actual paid parts; wheel energy, peak temperature, slip and differential transfer are reported. No forced card synergies.
- Physical reference times change; E–S qualifying thresholds are initially 16.15/15.45/14.75/14.15/13.6/12.45 s, with physical tier rivals and a 12.85 s final base. This preserves a feasible F–S progression, verified by a complete deterministic paid-parts career; it is **not** final balance calibration. Initial matched Easy samples show 0/8 rushed clears, 8/8 prepared clears. Long campaigns may be censored by the bench limit, not counted as losses. The next milestone must recalibrate route/rival/economic risk with larger cohorts, all difficulties, actual purchases and preparation strategies. CI partitions the existing cohorts without removing coverage, and adds wheel-specific cohorts.
- Physical direction references: MathWorks [Tire (Magic Formula)](https://www.mathworks.com/help/sdl/ref/tiremagicformula.html), [Tire-Road Interaction](https://www.mathworks.com/help/sdl/ref/tireroadinteractionmagicformula.html), [Limited-Slip Differential](https://www.mathworks.com/help/sdl/ref/limitedslipdifferential.html). The game uses a simplified contact/impulse model rather than a fitted Magic Formula. Ruleset 25 requires a fresh alpha save.

### Rules v26: restore meaningful Easy wins after physical wheel coupling

The v25 wheel solve is unchanged. Easy physical-rule E–S route and championship reference ET multiplier is 1.025 (previously 1.005, roughly 0.3–0.4 s more time); F opener/bracket remains 1.005. The physical Easy final multiplier is 1.015 (previously 0.975, 12.85 s × 1.015 = 13.04275 s before seeded variation). The same static pacing is used by the game and the preparation policy's estimate. Legacy rules, Normal/Hard, rank thresholds, card odds, purchases, maintenance, seed RNG and all mechanical simulation are unchanged. The existing meta-mode factor 0.995 remains. No input-dependent/adaptive opponent pace or guaranteed win.

Matched tuning seeds 11100–11111, both control modes and both progression modes: original rushed reference driver 5/48 wins; 1.025/1.015 32/48; 1.035/1.015 40/48. Rejected 1.055/1.055 (22/24, 6 tuning seeds) and 1.075/1.075 (23/24) as too forgiving. Independent holdout 17100–17115: rushed 43/64 (standard 22/32, persistent 21/32), prepared 60/64 (30/32 each), random-choice policy 22 0/64. All 192 resolved, median races among rushed/prepared winners 40 / 59.5. Average driver holdout 18100–18107: rushed 17/32, prepared 28/32, paid rush 17/32, adaptive long preparation 25/32. Novice holdout 19100–19103: rushed 4/16, prepared 8/16. These are synthetic policy observations, not a human win probability; no guaranteed strategy. The positive effect of patience remains despite the static Easy allowance.

`python3 scripts/easy_balance_guard.py` runs the independent reference holdout in the actual game API, exports CSV/JSON/Markdown and flags gross regression (rushed 45–85% tolerance around the 65% target, actual wins and losses, preparation must improve and random choices must not dominate). This wide guard is a review trigger, not an in-game success-rate rule. Technical caps are unresolved, not defeats. It is a dedicated CI matrix group; existing cohorts remain. Rules v26 requires a fresh alpha save because race outcomes and deterministic replay can change; fixtures are generated from accepted gameplay actions.

### Rules v27: four-contact physical shutdown and full rescue reset

Modern physical passes now start shutdown from the actual front-wheel angular state and rolling rear wheels, with a shared longitudinal slip/friction contact law. All four wheel inertias are integrated at 480 Hz inside the 120 Hz tick, with separate wheel torque, contact force, slip and angle. Longitudinal weight transfer changes normal load. Fixed synthetic 70/30 brake bias; per-wheel slip feedback modulates the commanded torque to reduce lock (not a separately fitted OEM ABS). No grip or position snap. The legacy scalar planner supplies only an initial coast estimate; actual stop distance follows the coupled contact dynamics and automatic board-target controller. The clutch disconnects after the recorded beam; free engine inertia/motoring drag settle toward idle, with continuous audio. Rival shutdown uses the same solver with synthetic reference hardware; rival elapsed time/finish speed remain authored, not full opponent simulation. Braking work and wheel slip dissipate energy; brake fade/fluid boil and aggregate rotor/fluid thermal indices arise from actual brake work, while individual tire temperatures and the fractional residual braking slip-wear remainder persist per vehicle. Peak brake slip, actual lock time, rotor and tire work, overshoot, hot/boiled and gravel entry are observable. Brake thermal scales are synthetic gameplay indices, not measured Celsius or independent rotor/fluid channels per corner.

Healthy 43 m/s example: stopped at 198.028 m, 826.45 kJ brake work. Matched 58 m/s cold vs hot worn brake/fluid: 283.43 vs 449.73 m, hot entered arrestor at 27.20 m/s. Weak 80 m/s on F track stopped at 531.62 m, entered gravel at 44.62 m/s; same hardware on 800 m track stopped at 642.22 m with no gravel damage. Unregulated split-grip test produces actual individual wheel lock and tire heat; controller typically prevents full lock while maintaining attainable braking. This is post-finish only; brake swaps do not change the same matched race ET. Any course risk/pacing change comes through subsequent real heat, wear and economy.

The full rare kit now resets fitted-part/chassis/fluid condition, all current-vehicle thermal states (ambient 22°C or zero normalized heat), accumulated gear/differential fatigue, fractional tire-wear remainder and overload history. It preserves fitted part identity, paint, settings, cards, parked vehicle, inventory, currency and calendar. It can be used for retained heat alone; rejected when already pristine. Next pass retains normal implicit warm-up. Earlier v25/v26 description that kit did not cool is superseded. Rules v27 requires fresh alpha saves; canonical action journals regenerated, F–S 459-event route validated after carrying fractional braking wear. Easy reference holdout after physical shutdown and repair change: 46/64 rushed, 56/64 prepared, 0/64 random; 192 resolved, no hidden changes to rival pacing.

`cargo run --release --example brake_probe` / `-- --trace` supplies actual stop and contact measurements. Policies 67–69 compare stock, sprint and endurance brakes under the same adaptive preparation, with actual paid catalogue order/delivery or market purchase and existing part replacement rules. The report accumulates paid brakes, work, lock time, missed board and thermal outcomes; technical campaign caps remain censored. Existing all-rank cohorts remain. New browser regression checks actual launch spin/recovery, deceleration to idle, and exact replay with a durable non-reseeded reload sentinel.

### M41 (developer foundation, existing v27 player rules unchanged)
The approved part catalogue expands in stages; the first shared workshop implementation is gated behind journal opcode 45 while the UI and cost-aware campaign policies are being migrated. This is intentional, not a completed player feature or new balance calibration. Tests exercise the actual career host and replay, not fake UI state. Existing v27 canonical fixtures still provide a baseline; old free fitting opcodes 7/23/27 are rejected after the gate is enabled outside pit service. New actions 39/40 reserve a running part for professional/DIY fitting, 41/42 clutch, 43/44 generic stock. Labor, required expertise and duration come from shared quote metadata (synthetic alpha starting rates). A paid professional job reserves the part and charges once without advancing time; each vehicle has its own pending job, cannot race or mutate its fitted setup until complete, and completes when actual calendar time elapses, even while the other vehicle competes. DIY advances the clock for the full work duration, pays no labor and earns 1 expertise on completion; no opportunity to race during that interval. Removed identity-based parts return to inventory on completion, not at booking. The duration reduction helper exists, but the purchasable progression perk is not yet wired. Current compatibility uses the existing Civic reference catalogue; engine/vehicle-specific fitment and separate axle components remain subsequent work.

Commercial proof recipes 1 (radiator/oil cooling) and 2 (pump/injectors) are only developer fixtures. Actions 46/47 order one initial kit standard/express, 48/49 order only missing references; the kit recipe is remembered across event replay. Parts remain independent in inventory; intact installed or spare parts and incoming/reserved parts are not ordered again. Best spare selected by health then stable identity unless the installed item is at least as healthy. Insufficient funds, unavailable incompatible recipe, duplicate purchase and no missing components reject atomically. This first path uses existing catalogue delivery quotes; live market offer aggregation, group install/maintenance, inventory views, complete fitment schema and changes to the actual game balance policy follow. Status 193–196 quotes, 197 expertise, 198/199 remaining fitting time, 200 gate, 201–207 kit state and quotes. Run cargo run --release --example workshop_probe for a compact real-session trace.

### M42: cost-aware workshop calibration (development gate remains off in ordinary UI)

A new fitting fee must not simply be added on top of the previously calibrated full fitted cost. The initial combined-fee pilot reduced Easy rushed wins from 46/64 to 6/64 even at reduced fees. The current candidate instead allocates part of the old cost to actual labor: at the catalogue, material + professional labor = previous fitted total for every compatible model, including express surcharge. Examples (credits): engine 47+8=55, gearbox 35+7=42, stock clutch 21+5=26, tires 21+1=22, brakes 27+3=30, fluids 11+1=12. Fuel/cooling labor 2, induction/flywheel/differential 5. DIY saves labor, requires expertise and takes longer. The seeded used-market price is split similarly, with a floor strictly above the actual immediate resale quote to prevent a low-health offer creating repeatable money; incompatible items are not charged fitting. All prior ungated economy, race physics, reward odds, rival pace, and legacy journal semantics are unchanged. A static cash allowance was tried on tuning seeds but did not consistently improve the intended tradeoff and was not adopted. Opcode 50 waits only to the active car's actual workshop completion, not an arbitrary free day.

Run cargo run --release --example price_audit -- 256 for a complete current 52-reference list (40 compatible; 12 explicit incompatible), with order eligibility, standard/express and all-in costs, observed seeded market quotes, resale check, and nominal mechanical capabilities. 4,127 observed offer snapshots across 256 seeds, zero profitable immediate resale after the floor. Unit tests compare all compatible fitted totals and delivery surcharges; actual transaction and save replay are exercised. The audit is not a claim that every future planned part has a price or calibrated physical model.

The workshop matrix uses the real public career actions, full cost in purchasing reserves, no free funds/parts, actual installation time, and actual paid labor. Four matched modes: 0 legacy, 1 paid on current vehicle, 2 DIY when qualified otherwise paid, 3 paid with a suitably ranked available second vehicle while the first is in service (otherwise exact wait). Competent strategies avoid duplicate healthy-spare orders and purchases without sufficient fitting budget; the random strategy does not use those aids. Mode 3 only uses the other car if ready and of sufficient rank, and advances the real calendar through a race or an explicit wait. Policy 70 is a budget-aware impatient racer, still attempting championships immediately, choosing cash among safe routes if under 50 credits. The existing reference 14/15/22 profiles remain. Each row reconciles opening cash + actual gross receipts − actual gross expenditure = ending cash, tracks purchase and labor separately by 14 component categories, fits, refused fitting, waits, real failures and unresolved caps. A separate --workshop-career path exercises multiple attempts, existing persistent driver XP/perks and standard reset. The future mechanical time-reduction perk is not yet attached, and gate remains off in retail UI.

Matched independent prior Easy roster 17100–17115, both control and progression modes, 768 complete observations. Wins out of 64 per profile/mode: legacy rushed 46/prepared 56/random 0; paid 24/56/0; DIY 22/56/0; paid plus suitable second car 52/56/0 (two of the latter prepared observations unresolved, not defeats). Prepared professional median labor 262 cr and 171.9 days; DIY 60 cr and 186.2 days, showing a real time/credit tradeoff with equal observed wins. The rushed single-car profiles remain below the broad 45–85% review band and cannot yet be declared calibrated. The small Normal/Hard cohort and specialist/long-run checks are exploratory, not a final tuning verdict. No player-facing activation until those reviews and all new part families are covered; no hidden success-rate adjustment. Headless CI now includes workshop-economy, workshop-parts, and workshop-retries; the ordinary baseline Easy guard remains unchanged.

Additional checks: 256 same-seed budget-aware-rush observations resulted in 46/22/24/52 wins out of 64 for modes 0/1/2/3 respectively, so simple cash prioritization did not remove the single-car pacing issue. The 96-case Normal/Hard sample (two seeds, one control mode, both persistence modes) is too small for a win-rate claim; Hard had genuine defeats and unresolved long runs. The 26 specialist campaigns actually purchased parts in all 14 audited families (from engine to differential), rather than treating the presence of catalogue rows as purchase coverage. A four-attempt retry smoke test verified that standard reset kept zero starting points while persistent mode carried the actual 27 earned points into retry. These samples motivate continued calibration; they do not authorize guaranteed wins or activation.

### M43: decision-quality and recovery audit (prices unchanged)

Trace a representative matched career with:

```sh
BALANCE_TRACE=1 BALANCE_DIFFICULTIES=0 BALANCE_ASSISTS=3 BALANCE_METAS=0 BALANCE_WORKSHOP_MODES=0,1 cargo run --release --example balance_campaign -- --workshop 1 17111 14
```

Trace goes to stderr, CSV to stdout. Includes seed, strategy, accepted actions, actual cash/time, car, rank, component condition, and pass/rival ET. The underlying race really ran; no win or resource is injected. In M42 seed 17111 (Easy, assists, standard), paid mode replaced the failed clutch with a returned 4%-health spare and charged another 5 credits; pass 17 took 26.511s against 20.589s and lost the run. A competent fitting decision instead buys a suitable replacement when affordable, producing 14.829s in that pass and eventually a win. Retain the actual service charge and duration. Competent workshop profiles now prefer healthier spares and apply role-specific minimum residual condition when selecting a replacement. These are benchmark decision heuristics, not restrictions on player freedom. The legacy and reckless policies retain their behavior. Full prices and simulated physics remain unchanged.

A separate holdout seed 25111 (Easy, assisted, standard, qualified DIY) exposed a recoverable stop: 13 credits, failed clutch, and obsolete inventory. The driver now actually sells the worn spares and re-evaluates the normal budget. The three sales return 9 credits, allowing a new 21-credit clutch and qualified installation; the particular replay wins on pass 53, rather than stopping after 33. This is not a guaranteed outcome or a bailout. No additional starting credits, forced rewards, free labor, rival changes, or job overrides. The report distinguishes engine defeats from policy blocks and caps. Two seed-level regression tests exercise the real gameplay API, in addition to a decision-floor unit test.

Stage A (minimum spare condition, 16 seeds 17100–17115, both assists and meta, 576 observations; same seed set as M42): rushed paid 50/64, DIY 52/64, fleet 53/64, compared with M42 24/22/52. Prepared 64/64, 64/64, 62/64, random 0/64 each. Prepared paid median labor 248 credits and 185.9 game days; DIY 58 credits and 191.8 days. The 100% result in some competent samples is not a guarantee, and needs continued sampling: the novice profile and fleet strategy still fail. Stage B extends condition-aware selection to specialist hardware and adds strict single-car sampling. Stage C adds the liquidation fallback. Final Stage C independent roster 25108–25111 (144 observations) paid/DIY/fleet rush 15/16, 11/16, 11/16; prepared 16/16, 16/16, 12/16, random 0/16 all. The four DIY unresolved outcomes from Stage B turn into four wins through real sale/recovery actions. The small paid rushed sample remains above the broad review band, not a justification for artificially changing results.

Use `BALANCE_SINGLE_CAR=1` to prohibit the second-car purchase in a benchmark. Modes 0–2 otherwise still allow normal car purchases and swaps; they only differ from mode 3 by waiting rather than opportunistically racing the parked car while the selected car is serviced. In Stage A's 48-observation strict one-car exploratory cohort, Easy 8/8 per strategy across paid/DIY, Normal rushed 0/8 and prepared 3/8 (4 losses, 1 unresolved), Hard rushed 0/8 and prepared 8 unresolved at the 350-pass cap. Stage B Normal/Hard 72 matched workshop cases and 36 legacy reference cases show the base pacing issue exists even without shop fees: Normal legacy rush 0/6, prepared 1/6, compared with paid 0/6 and 2/6, DIY 0/6 and 1/6; Hard prepared remained unresolved at the cap in all three modes. Easy novice (32 cases) rushed 0/16, prepared 3/16, one unresolved. Therefore no generic price increase, no forced 50/50 balance, and no retail activation based on Easy-only figures. The next tuning work should distinguish rank progression/run risk from fitting fees, especially Normal/Hard, before enabling the workshop in ordinary UI. Price audit re-run is byte-identical to M42's 52 entries.

### Rules v28 / M44 — rank-level diagnosis and fixed pace correction

The v27 workshop catalogue and all prices are unchanged. The M43 CI input
fix was verified on all seven runtime jobs; the twelve v27 headless groups
also passed. This milestone compared actual paid/DIY/fleet and pre-workshop
reference runs rather than subsidizing parts, changing card draws, or adding
a hidden win chance.

Run the new independent diagnostic using the same compiled game API:
```sh
cargo build --locked --release --example balance_campaign
python3 scripts/rank_matrix.py --design quick --workers 4 --output balance-results/rank-quick
python3 scripts/rank_balance.py balance-results/rank-quick
# Full diagnostic: 1,128 first-run observations across seeded cohorts.
python3 scripts/rank_matrix.py --design baseline --workers 8 --output balance-results/rank-full
python3 scripts/rank_balance.py balance-results/rank-full
# Compare a changed build with a saved, matching matrix.
python3 scripts/rank_balance.py balance-results/rank-full --compare balance-results/previous
```
The quick matrix has 96 observations and checks the real credit ledger,
exact run/pass identities and trace completeness. The reports distinguish
vehicle rating, generated route rank, championship bracket, terminal loss,
nonterminal cap, actual ET/rival margin, component condition, jobs, paid
perks, labor, purchases and control/meta cohorts. All observations use
legal gameplay actions. Only paired victories are used for paired clear-time
comparisons. Individual wins can turn into losses because path decisions
and subsequent seeded rewards change; this is not a guaranteed strategy.

Baseline: 1,128 observations and 159,772 actual passes (seeds 29100,
30100, 31100, with strict single-car and route/perk alternatives). The
Normal rushed reference cohort lost predominantly in C-bracket ordinary
races; prepared terminal failures were mostly the final (29/32 strict,
25/37 adaptive). Hard strict preparation reached the 350-observation cap
or immobilization on 60/64 runs; most unresolved runs had unlocked D,
even before adding workshop labor. Thus a global price discount would
misdiagnose the issue. Mechanics/part prices remain provisional for the
next component families, but the 52-price audit is byte-identical to M43.

Adopt fixed, physical-only Hard D–S opponent time multiplier 0.975 (was
0.955), Normal final 0.965 (was 0.945), Hard final 0.945 (was 0.935).
Easy, F/E, legacy nonphysical rules, part wear, prizes, progression/card
probabilities, and the difficulty ordering are unchanged. This increases
opponent ETs, not player output. No player-state scaling. Alpha rules v28
requires a new save; all canonical Easy fixture journals preserve their
actions, with schema version updated.

Matched reference seeds 29100–29103, both controls and both progression
modes, all four economies, W/L/U (unresolved is not a loss):

|Difficulty|Policy|v27|v28|
|---|---|---:|---:|
|Normal|Rush|0/58/6|5/53/6|
|Normal|Strict preparation|29/32/3|55/6/3|
|Normal|Adaptive preparation|27/37/0|40/24/0|
|Hard|Rush|0/64/0|0/61/3|
|Hard|Strict preparation|0/4/60|28/25/11|
|Hard|Adaptive preparation|12/7/45|27/20/17|

Independent manual holdout (seeds 32100–32103, both progression modes,
four economies, 32 observations per row):

|Difficulty|Policy|v27|v28|
|---|---|---:|---:|
|Normal|Rush|0/32/0|2/30/0|
|Normal|Strict preparation|6/25/1|19/12/1|
|Normal|Adaptive preparation|18/14/0|21/11/0|
|Hard|Rush|0/32/0|0/31/1|
|Hard|Strict preparation|0/2/30|16/8/8|
|Hard|Adaptive preparation|2/6/24|6/12/14|

Hard remains difficult, especially with more cautious route ceilings,
and long-game duration still needs the planned tiered progression economy.
The Hard mid-rank-only candidate (without final adjustment) yielded
14/64 strict clears and 22/64 adaptive, followed by 11/32 and 6/32 in
the independent holdout. The final correction improves strict preparation
without making rushing dominant. The same game seeds show some failures
even after an apparently favorable build; the Easy novice cohort was
0/12 rushed and 6/12 adaptive, average 7/12 and 10/12. Easy final regression
32 matched rows were identical in every recorded gameplay field. The
development gate for paid workshop is still OFF in the player UI,
awaiting rollout; this is the current catalogue, not a guarantee about
future parts or human win rates.

### M45 — independent brake assemblies (workshop experiment)

The existing package path and all ordinary saves remain unchanged. The
workshop test configuration uses action 45 followed by action 51 at the
start of a physical-rules run to expose separate axle sets. The first
axle-component installation can also migrate an existing workshop
vehicle, inheriting its prior brake grade and condition without a free
repair. Old all-in-one packages cannot be fitted to a separated vehicle.
Each of six slots has an independent identity, fitted grade, condition
and fractional wear. Pads determine friction/fade, rotors thermal mass
and dissipation, calipers clamp capacity. The four-contact runoff solver
measures actual work; front and rear have separate residual heat.
Repair-kit restoration retains installed IDs and clears heat and wear.
All 18 references are compatible stock-dimension axle pairs; larger
diameter conversion fitment and the player-facing grouped workshop
install/maintenance screen are intentionally out of this slice.
Complete-vehicle and per-axle purchases use the existing remembered
kit recipes (IDs 3–11), independently replaceable in inventory.

New fitted package totals preserve 30/42/38 credits for stock/sprint/
endurance across six pairs. Standard replacement pairs cost 4–6 credits
including fitting; express fees apply per ordered reference. This is
a synthetic game economy, not a market-price estimate.

Run the matched real-career benchmark:
```sh
cargo build --release --example balance_campaign
for grade in legacy 0 1 2; do
  BALANCE_AXLE_BRAKES=$grade BALANCE_WORKSHOP_MODES=1,2 \
    BALANCE_DIFFICULTIES=0,1,2 BALANCE_ASSISTS=3 BALANCE_METAS=0,1 \
    BALANCE_RACE_LIMIT=350 BALANCE_DECISION_LIMIT=3500 \
    target/release/examples/balance_campaign --workshop 2 33100 14,15,23 > "axle-$grade.csv"
done
```
Grade is a policy preference for buying replacement pairs, not a free
starting upgrade. The headless policy inspects condition, buys and
installs from actual inventory and pays real fees. Run caps are
measurement limits. Record unfinished runs separately from defeats.

### M47: bottom-end packages (experimental alpha)
The workshop-enabled cumulative-card career can explicitly enable bottom-end hardware using action 53. Old journals remain deterministic with the flag off; the UI exposes this in Inventory. Stock, reinforced and drag blocks have torque-equivalent gas-load ratings of 340/650/1050 Nm; matched piston/rod packages have 300/610/1000 Nm and 7400/8500/10000 RPM synthetic limits. They are engine-family compatible sets (not individual pistons). These are fixture ratings, not certified vehicle specifications. Healthy parts add no torque, but under-rated parts wear with actual crank load, engine speed, oil temperature and existing condition. Damage carries across passes per vehicle; a mechanical DNF occurs when either fitted part exhausts its condition. The full repair kit restores condition, not the stock component model. Dyno output shares the sealing factor but does not consume persisted condition; no new ECU, compression-ratio/stroker or engine-swap model yet.

Standard fitted block prices: 58/99/155 credits (labor 18, professional 16 ticks, DIY 24 ticks, required expertise 12). Matched piston/rod kits: 48/86/135 (labor 15, professional 12 ticks, DIY 18, expertise 10). Express +10. The multi-vehicle inventory retains removed parts. Orders for incompatible engine families are rejected, as are new-part orders before experimental activation. `internal_probe` exercises actual physics for stock and stage-7 packages on identical inputs: the healthy stock engine runs 16.757 s regardless of upgraded internals. At stage 7 the stock parts lose 83.093/82.464 condition points on a pass (11.955 s), while matched reinforced and drag parts do not lose extra condition or add power. A 30%-condition stock bottom end aborts mechanically. These deliberately high loads are a stress test, not a guarantee about ordinary engines or eventual 900 HP builds.
The price audit now covers 85 references, with incompatible entries included for visibility. The headless CI matrix runs legacy, stock, forged, drag policies with matched seeds, all difficulties, standard/meta and real paid/DIY orders. It records wins, losses, technical stops, costs and purchases without changing opponent pacing or setting a forced success rate.

Initial local matrix (one shared seed 33100, twelve observations per difficulty per profile covering policies 14/15/23, both economy modes and both workshop modes; 144 total, zero ledger errors):
- Legacy (flag off): Easy 12/12, Normal 3/12, Hard 3/12 (2 technical caps on Hard).
- Stock-only: 0/12 at each difficulty (2 technical caps on Hard).
- Forged at D: Easy 8/12, Normal 3/12, Hard 0/12; median Easy bottom-end spending 185 credits.
- Drag upgrade from B: Easy 6/12, Normal 6/12, Hard 4/12; median Easy bottom-end spending 333 credits.
- Easy rushed policy: legacy 4/4, forged 0/4, drag 2/4; prepared/long policy results differ. The stock-only and mandatory early spending outcomes indicate a need for further calibration; this single seed is not a final win-rate estimate. Keep this change opt-in and do not alter race pacing from it. Larger independent multi-seed cohorts and a condition-aware shopping policy should precede default activation.
Local tests: 139 core passed, 3 existing ignored; 97 runtime tests passed (including paid bottom-end save replay); 85 price references, 4127 offers, zero immediate resale arbitrage.

### M48 crankshaft and matched stroker (opt-in alpha)
Activate workshop, engine internals (53), then crankshaft hardware (54).
Stock-stroke crank models vary in strength and polar inertia; do not add
steady-state output. The stroker fixture increases swept volume by 15%,
and fuel demand, heat loading and piston-speed stress scale with stroke.
Models are synthetic for the current compatible engine family, not OEM ratings.
Stroker purchase recipe 12 delivers the independent crank and piston/rod set.
Actions 55/56 reserve compatible geometry together, charge one overlapping
labor quote, and complete atomically. Standard stroke can be restored by
the same paired operation; already matched components are changed separately.
Compare actual campaign purchases and costs with `BALANCE_INTERNALS=drag`
and `BALANCE_CRANK=stock|forged|light|stroker` (unset for M47 baseline).
The crank-parts CI group uses identical seeds and reports the actual ledger;
a decision or race cap is not a defeat. `cargo run --release --example internal_probe -- crank`
isolates hardware behavior with common driver/traction. Scope: no new engine
families, ECU tuning, bore machining, or final economy calibration.

The stroker-saving benchmark compares the same exposed choices with an opt-in
budget-first driver: after C unlock, cap the next seeded route at E, choose
lower-risk cash nodes, work available jobs, defer optional hardware and
championships until the matched kit is affordable, then resume the normal
policy. Existing maintenance, wear, job availability, race losses, and
progression are unchanged. The benchmark reserves raw material prices plus
the actual combined installation quote and 35-credit buffer, not both
individual labor quotes. At very low crank condition it can buy an ordinary
compatible replacement rather than abandon an otherwise recoverable build.
The `stroker-saving` CI group compares 96 matched observations and checks
real pair installation/use and ledger integrity, without requiring a win rate.

### M50 ECU tuning (experimental opt-in)
Action 58 enables the ECU layer after the workshop, bottom-end and valvetrain
gates. Original ECU replacement: 24 fitted credits; programmable: 78 fitted
credits; installation labor 5, three professional ticks or five DIY ticks
at expertise 5 (the quote is authoritative). Paid presets cost 12 credits
and 2 ticks, DIY presets require expertise 8 and 3 ticks, configurable ECU
changes take 1 tick. Expertise 4 reveals mechanical RPM warnings; 8 reveals
all available warning categories. A paid 5-credit candidate diagnostic exposes
those categories regardless of expertise. No tune grants mechanical expertise
or automatically changes the engine's physical capacity. Repair kits retain
installed calibration, and calibration is independent per vehicle. Replacing
the ECU restores its default map. The high-RPM card still changes power and
wear, but no longer overrides the electronic limiter under this opt-in gate.

`cargo run --locked --release --example ecu_probe` is a controlled physical
witness, not a purchasable vehicle build: identical launch, shift, wheel,
fuel and gearing inputs. Stock at 6900 RPM: 12.115 s; same hardware at
9000 RPM: 11.744 s with 6.404 points each of rod/head/cam wear; supported
high-RPM hardware at 6900/9000: 12.223/11.560 s with no additional internal
damage. Aggressive advance/lean mixture on the same supported build: 11.730 s
and 9.870 points of block/rod damage. Limits are fixture values, not advice
for real engines. The current dyno is a non-persisting measurement fixture.

The ECU CI group runs five strategies (legacy, stock, preset, programmable,
risky) on matched careers across three difficulties, both workshop/economy
modes and short/prepared policies. The harness buys and fits an actual ECU
when affordable, pays for professional tuning, and records tune count, spend,
and tuned passes. No free upgrades, adaptive opponent change or forced win
rate. Caps are unfinished observations, not defeats.

First matched local cohort (two seeds 34100–34101, 48 careers per strategy,
16 per difficulty): 240 careers, zero ledger mismatches.
| Strategy | Easy wins | Normal wins | Hard wins | Overall wins | Technical caps |
|---|---:|---:|---:|---:|---:|
| Legacy limiter behavior | 10/16 | 3/16 | 3/16 | 16/48 | 2 |
| Stock ECU | 10/16 | 7/16 | 4/16 | 21/48 | 1 |
| Preset | 6/16 | 5/16 | 1/16 | 12/48 | 2 |
| Programmable, safe preset + modest timing | 9/16 | 5/16 | 0/16 | 14/48 | 1 |
| Deliberate maximum-RPM/lean/advance risk | 0/16 | 0/16 | 0/16 | 0/48 | 0 |

The preset strategy performed 117 calibrations total (including DIY operations
with no fee); programmable made 41 actual ECU purchases and 84 calibrations.
The deliberately destructive strategy made 42 purchases, with 253 tuned
passes across its 48 runs. Keep the gate opt-in: always buying/tuning at D
is not a proven superior strategy. The improvement is physical, not a
guaranteed career outcome; an economy-aware optional investment policy and
additional seeds should be evaluated before general activation. No opponent
pacing or earlier part prices were modified for this milestone.

### M51 ignition kits (opt-in alpha)
Action 63 after ECU activation adds an independently replaceable compatible
ignition set (plugs, coils and wiring). Ordinary aspirated engines with healthy
stock ignition gain no power from upgrades. Relative charge pressure and
recharge frequency limit the mean successful combustion fraction under load;
worn or overloaded parts reduce realized race and dyno torque, and accrue
condition loss from the same pressure/RPM demand. This is a simplified
average combustion model, not per-cylinder misfire acoustics or OEM ratings.
No starter or battery gameplay is introduced. Stock/sport/drag fitted prices
are 18/31/49 credits (3 labor, 2 professional ticks, 3 DIY ticks, expertise 3).
An incompatible family is rejected before ordering. ECU professional
diagnostics and advanced expertise flag ignition capacity concerns without
blocking a physically compatible but unwise tune. Condition and installed
identity are per vehicle; the rare repair kit retains parts and restores
condition. No previous price or opponent pace is changed.
Controlled matched synthetic pass results from `ignition_probe`:
| Setup | ET (s) | Ignition wear (points) |
|---|---:|---:|
| Healthy NA stock / sport | 12.115 / 12.115 | 0.261 / 0.261 |
| Boosted stock / sport | 11.856 / 11.716 | 3.635 / 0.251 |
| High-RPM boosted stock / drag | 11.644 / 11.604 | 3.977 / 0.258 |

The headless matrix compares the previous ECU-enabled baseline, stock-only
ignition, purchase when boost is present, and a rank-based drag upgrade. It
uses actual order/installation fees and independent seeds across difficulties,
standard/meta and paid/DIY, with unchanged pacing. A technical cap is unfinished,
not a gameplay loss. No guaranteed successful strategy is assumed.

### M52 intake manifold (opt-in alpha)
Action 64, after ignition activation, adds an independently fitted runner/plenum
assembly, distinct from the external filter and inlet duct. The head and
manifold are serial flow bottlenecks; runner profiles move cylinder filling
between low, mid and high RPM. Healthy stock on a stock engine retains the
previous curve. The same breathing calculation affects race, dyno and fuel
requirement, with pressure-load seal degradation and condition-dependent charge.
No increase in airflow can bypass another installed component's capacity.
Stock/torque/street/drag fitted prices are 26/39/53/72 credits (5 labor,
4 professional ticks, 6 DIY ticks, expertise 5). Physical incompatibility
blocks purchase; overload warnings depend on expertise or diagnosis. All
installed parts, degradation, and orders are per vehicle. Full repair retains
installed hardware. No external inlet kit or acoustic renderer change is included.

`intake_probe` is a matched synthetic physical witness (not a purchasable
build). NA stock/torque: 12.115/11.973 s. Boosted high-flow stock/drag:
11.963/12.142 s at stock RPM limit; 11.812/12.142 s at higher RPM limit.
The drag part increases high-RPM filling in the matched dyno test and reduces
relative pressure loading (0.922 to 0.590 in the boosted passes), but its
low-RPM tradeoff does not improve ET in this particular setup. Higher price
is not automatically faster. Dedicated tests cover head bottleneck, fuel demand,
pressure wear, compatible purchase, atomic incompatible refusal and repair.
The automated intake matrix compares legacy, stock, torque, street and drag
profiles on 360 matched careers across all difficulties, regular/persistent
progression and paid/DIY fitting. It makes actual purchases, tracks each
family's spending and validates the cash ledger; time caps are unfinished,
not losses. Existing opponent pacing and previous part prices are unchanged.
The catalogue audit covers 112 references and 4,127 observed market offers
with zero immediate resale arbitrage. New manifold references are order-only.
