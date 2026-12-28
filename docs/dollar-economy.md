# Dollar economy (in development)

The new currency is a whole-dollar fictional game economy, not live retail
pricing. The old credits economy is retained by ID 0; DollarV1 is ID 1.
No existing save is switched or converted by this first commit. The pricing
policy is not enabled in playable sessions yet.

## First implementation

* $10,000 starting budget, 19 explicitly priced starter offers ($3,400–$8,400,
  including historical fixtures); 71 explicit factory vehicle asks.
* Preserve seeded offer selection and actual mechanical condition, factory
  output, rank eligibility, and existing upgrade parts.
* Cash quote separates material, paid labor and shipping; DIY waives only
  labor. Integer arithmetic checks overflow. Used quotes and immediate resale
  have a non-arbitrage invariant. Formatting supports large dollar balances.
* All old factory/starter cash values remain exactly the same.

## Remaining implementation and validation

1. Thread the cash version through Save/Session construction and journal replay.
   Existing saves without the new field must opt into legacy by default; fresh
   saves explicitly record DollarV1. Preserve archive rules and meta points.
2. Centralize category-specific parts, service/repair, labor, fuel, express,
   diagnostic/tune, market, fleet, trade, jobs, rewards and fees. Every displayed
   quote and actual debit/award must use the same amount exactly once. Audit
   platform_workshop, f_garage, f_market, f_browser, vehicle_platform, campaign,
   workshop and all runtime query/format paths. Do not silently scale every
   legacy credit amount or confuse points with cash.
3. Make all desktop/web/Android views display the actual versioned balance and
   quotes; confirm responsive large values and a complete starter flow.
4. Measure matched-seed Easy/Normal/Hard progression, cash by rank and event,
   insolvency/recovery, maintenance, DIY vs shop, market and starter equity.
   Preserve mandatory advancement beyond the starter; no physical calibration
   or opponent changes to force success.
5. Follow AGENTS.md: complete feature branch, dedicated bal/* from that exact
   commit, deep balance PR back into feature, comprehensive release-candidate
   gate, then main PR and validated APK release. Do not weaken existing checks.

Initial calibration only; no playability or balance claims until step 4.

Part/service catalogue foundation: `src/economy_parts.rs` now provides explicit
material prices, labor, specialist quotes, fuel, nitrous and shipping. Seven
focused economy tests pass; these prices are not yet wired to live gameplay.

Garage checkpoint: explicit internal wallet currency selection, exact material
orders and shipping, kit completion, used-component resale, chassis repair,
fuel and nitrous quotes/debits. Legacy constructor remains unchanged. Fit
quote helpers are available for the next Session/workshop integration; the
new session mode is still disabled.

Fleet/specialist checkpoint: constructor records explicit starter price, factory
purchases and refueling share the Garage wallet, specialist orders quote shipping
against their own materials and timed fitting/service uses the same-version labor.
Prize acquisitions remain free. Session and save selection are still disabled.

Session checkpoint: the internal versioned starter constructor conserves the
$10,000 budget for all 19 starter offers and retains stock physics and condition.
Market prices, fitting catalogue and start-work charges share versioned amounts;
combined wheel/brake/crank labor, differential work, manual rebuilds, suspension,
ECU/TCU tuning and diagnostics, market refresh and named pit/recovery quotes now
select explicit service prices. Existing external constructors still choose
LegacyCredits; status keys 442–445 expose fuel, diagnostic, suspension preset
and currency information for later UI wiring. Remaining: pit labor for legacy
platform in DollarV1, job/recovery pay, legacy build and car purchase fallbacks,
campaign rewards, public queries and Save/runtime integration. No final
economy calibration or playable DollarV1 release yet.

Campaign checkpoint: explicit F–S whole-dollar tables select ordinary race
($550–$4,200), rival ($850–$6,200), challenge ($700–$5,100), mystery
cash tiers, card fallback, first/second championship ($1,800/$1,050 at
F), and historical package asks. A regular or emergency recovery job
pays $240, preserving the existing availability limits and time. Status
446–450 expose upcoming cash/pit quotes; existing challenge, mystery, job
and package queries now reflect the same wallet version as actual awards.
Legacy replay retains its original amounts. Dollar-only quick fitting and
pit maintenance charge labor once, atomically with the inventory/time
change, including insufficient-funds rollback. Matched opening-race
fixtures have identical results and distinct exact awards; mystery claim
tests cover both currencies with no duplicate claims. Full core suite
passed (268 passed, 3 ignored), then the expanded tree/award suite passed
13/13 (one additional test). This is not calibrated campaign playability:
public creation still uses legacy, UI quoting and journal versioning remain,
and full matched-seed economy balancing is required before release.

Runtime checkpoint: explicit versioned session ABI and save journals;
rules 29 remains LegacyCredits, rules 30 is DollarV1 and unknown/mixed
rules are archived without replay. History/retry retain the rule version;
new public runs intentionally still use LegacyCredits pending calibration.
Starter selection, garage, market, preparation, ECU, pit, route, rewards,
and header now use versioned quotes and cash labels. Dollar pit labor
quotes distinguish generic stock tires from a specific running spare.
The focused journal test passed after these changes (1/1): real workshop
job, exact wallet, calendar and fleet replay; invalid currency/rule
combination archived. No public activation or balance claim yet.
Next: check all active quotes against real charges, test actual dollar
starter and mobile/desktop/WASM layouts, enable DollarV1 only on the
feature branch, and run the separate balance branch/release gates.

Feature-only candidate: newly created and migrated-fresh runs now explicitly
select DollarV1/rules 30; rules 29 archives and retries remain legacy. No
change to main or published build. Core regression 269 passed, 3 existing
ignored before the presentation-only activation. A separate opt-in
`BALANCE_CURRENT=1 BALANCE_DOLLARS=1` actual-career harness uses current
starter purchase, real market quotes and a dollar reserve policy; the
legacy default harness is unchanged. The initial matched Focus Titanium
seed 450 probe (24 careers, two policies, three difficulties, meta off/on)
is recorded in dollar-economy-focus450.csv. Dollar prepared won 5/6 versus
legacy 3/6; fast won 2/6 versus legacy 1/6. The dollar prepared winners
required 128–174 races and 527–683 workshop jobs, which is too much grind
to interpret as success. Further calibration must reduce that dependency
while preserving meaningful parts, maintenance and fleet acquisition
costs and the mandatory vehicle upgrade. No physics, opponent or victory
rules were adjusted by this probe. This single seed cannot establish
balance or release readiness.

Runtime regression on the preceding legacy-default checkpoint: 166/166
passed (426 seconds, including the existing expensive framebuffer test).
On the activated candidate the three focused actual desktop/S24 starter
interaction tests passed, including explicit buy, persistence failure
rollback, and legacy restore. Final native/web/Android and balance gates
remain pending.

Actual compiled offline WASM (v0.2.130 bindgen), Chromium/Playwright:
m96 desktop and S24 starter dealer passed including explicit selection,
cancel, exact purchase, replay; screenshots confirm large prices don't
overlap. m5 journal archival, exact source bytes, one-time meta bank carry
and new rules30 persisted. m95 named car mobile Garage tabs and race entry
passed. A concurrent m19 run timed out during historical retry; isolated rerun
passed both canonical replay resets and paid perk purchases across reload. A focused native/egui retry test now passes both currencies,
retains the earned XP and abandoned history, and debits the exact offer.
The transaction tests (9), explicit currency journal (1) and journal
storage (5) passed against the initial candidate payout adjustment too.

## Calibration experiment A (not selected on this feature commit)

The historical policy 18 explicitly restricts farming to rank E until class
4 and can voluntarily spend twelve days saving per race, making it a poor
measure of typical play when dollar prices are larger. The trial
`BALANCE_RACE_FIRST=1` leaves production rules, simulation and historical
policies intact; it instead chooses affordable eligible higher-class cars,
doesn't wait indefinitely for a prize or cap rank at E, uses the real
advertised race pace, and caps discretionary workshop work to two jobs per
race interval and one waiting day. Emergency recovery remains available.

Raw matched Focus Titanium seed450 experiment CSV:
dollar-economy-candidate-a.csv; experiment groups:
- dollar-race-first: original pricing, no discretionary jobs, still rank-E
  farming ceiling/price preference. Two Easy dollars careers censored at
  600 races; four other dollars careers lost at 14 races.
- dollar-calib-a: candidate A payout tables below, compared both original
  prepared and fast with no discretionary jobs (still E ceiling).
- dollar-calib-b: A, no jobs, removes E ceiling.
- dollar-calib-c: A, additionally chooses affordable cars and does not
  deliberately wait for a prize.
- dollar-calib-d: A, same as C but gives up to two jobs per race interval
  and one waiting day. Easy 2/2 wins (80/76 races; 126/102 jobs),
  Normal 1/2 (105 races, 175 jobs), Hard 0/2. Class 2 at 9–11 races,
  versus 90+ in several original price runs. This is encouraging but
  still excessive workshop dependence, especially Hard; need wider sweep,
  early prize/affordability and true losses versus censored outcomes.
  Candidate A is NOT applied in this feature commit.

Candidate A (F to S):
- ordinary: 900,1250,1800,2500,3400,4700,6500
- rival: 1200,1700,2450,3400,4700,6500,8800
- challenge: 1000,1400,2050,2850,3950,5400,7200
- championship first: 3000,5000,7800,11000,16500,24000,34000
- championship second: 1600,2700,4200,6000,9000,13000,18500
No hardware prices, wear, opponent, availability, eligibility or prize
logic changed. The candidate opening race test expects 900 rather than
550 only when the above table is selected. All ledgers must balance.
Broader model/seed tests and final gates remain required on bal/*.


## Balance branch candidate B (experimental)

Candidate A broad raw results in dollar-economy-candidate-a-broad.csv
are five starter models, two race-first policies, one seed, three
difficulties and meta off/on. This snapshot may be incomplete; do not
count missing rows as losses. Easy prepared no-meta won all five;
Easy prepared meta won one of five. Normal/Hard fast runs recorded no
wins so far. Candidate A is insufficient.

Candidate B applies A plus condition-sized specialist partial rebuild
quotes (minimum 15% materials, 30% labor), preserving repair grade, time
and expertise; legacy/consumables unchanged. At zero health the full
quote still applies. New partial service quote unit test passed.
Actual rebuilt release-mode candidate B yielded Focus seed450 prepared:
Easy 2/2 wins (79/70 races), Normal 2/2 (114/366), Hard no-meta won
(117), Hard meta censored at 600. Exact raw results in
dollar-economy-candidate-b.csv. All six ledgers verified. This is
promising but uneven; no general balance claim. A wider matched B sweep,
fast policy, seed variation and existing full dedicated balance
matrix are mandatory before merging. No physical parameters changed.

## Candidate B reproduction and expanded qualification

The original six Focus candidate B results were reproduced exactly using
`BALANCE_CURRENT=1 BALANCE_DOLLARS=1 BALANCE_RACE_FIRST=1 BALANCE_WEAR=1
BALANCE_PIT=1 BALANCE_FIRST_SEED=450` and policies 18 (prepared) and 22
(fast). The release build binary SHA-256 was
`cc62ae6dce7a99bf21297d8e24c09585eb5ad381047271ebbb42aab10fc8a586`.
With wear and pit disabled it is a different controlled decision policy,
not nondeterminism. Both 72-row cohorts used the exact same candidate B.
The raw reports are in `docs/dollar-economy-experiments/`.

| cohort | Easy prepared / fast | Normal prepared / fast | Hard prepared / fast |
|---|---:|---:|---:|
| B, wear + pit | 11/12 / 8/12 | 6/12 / 0/12 | 1/12 / 0/12 |
| B, no wear-score/pit policy | 9/12 / 9/12 | 3/12 / 0/12 | 1/12 / 0/12 |
| C, wear + pit | 6/12 / 9/12 | 4/12 / 0/12 | 1/12 / 0/12 |

B has four unresolved Hard prepared and one Hard fast in the first
cohort. The control has one Hard fast unresolved. Candidate C added
a partial ordinary card-race purse (350,450,650,900,1200,1650,2300,
legacy zero), with a matching actual card win and foul test passing.
It fails the prepared Easy advantage and is not selected. Candidate D
tests selectively more affordable older performance cars; E tests
higher job pay (350 vs 240) and higher early championship placement
rewards without changing eligibility. Patches in the experiment folder
are evidence only, not production code. Do not silently use holdout
results as tuning inputs.

The dedicated `scripts/dollar_economy_guard.py` verifies exact matched
cohorts and real cash ledgers, class progression, preparation advantage,
difficulty ordering, terminal/censored outcomes, job wage dependence,
and actual expenditures. Its quick/full independent holdout seeds are
451 / 451–452. Calibration may import existing raw data in report-only
mode; CI calls the real binary without that option in the existing
economy group, not an additional 33rd group. Four synthetic report
validator tests passed; those fixtures are not gameplay evidence.
This is a WIP branch: no PR/merge/release is authorized by these
incomplete calibration results.

## Independent check and alternate pricing/purchase experiments

Seed451 B independent holdout (identical explicit flags) yielded Easy
6/12 prepared, 8/12 fast; Normal 3/12 prepared, 0/12 fast; Hard 0/12
both. Four attempts censored; Normal/Hard fast median wage share exceeded
40%; the guard failed. We have not selected B for release.

Seed450 D (older high-performance trims cheaper, actual prices changed):
Easy 12/12 prepared, 10/12 fast; Normal 1/12 prepared, 0/12 fast;
Hard 0/12 both, five censored. D rejected.

The matched original LegacyCredits control (same seed, policies, flags
except DOLLARS unset) returned Easy 8/12 prepared, 6/12 fast; Normal
1/12 prepared, 0/12 fast; Hard 0/12 both; eight censored. Thus the
underlying named-roster difficulty and acquisition strategy are not
well qualified by this test even in the previous currency. B improves
Normal on the same tuning seed but fails independent holdout, so
neither a simple price scale nor a claim of balance is sufficient.
Many Normal and Hard terminal losses occurred with substantial wallet
balances and an actual rival ET slightly faster than the player's.
This motivates transparent preparation-policy experiments, not changing
the racing physics, route outcomes, safety or opponent thresholds.

F (only benchmark decision policy on unchanged B) defers park/switch
into a newly bought/prize model whose advertised healthy ET cannot
safely meet the already-generated route; it selects the next allowable
tree ceiling considering the pace of the planned affordable car.
G additionally allows the prepared policy to spend on legitimate
upgrades instead of holding the whole next car asking price when the
current route is unsafe, while retaining the service reserve.
Both are optional environment flags in the experiment patches, not
production behavior, and must be evaluated against unchanged fast and
legacy controls. Partial CSVs are clearly marked and missing rows are
not losses. All B core tests passed (270, plus three existing ignored).

E completed all 72: Easy 7/12 prepared, 10/12 fast; Normal 3/12
prepared, 1/12 fast; Hard 0/12 both. Four censored; two fast Hard
immobilizations. E rejected. All the production economy experiments
C, D and E remain patches only.

H is another optional benchmark decision experiment on B alone:
the prepared driver performs actual paid preventive service at
higher condition when the published rival pace becomes too close
instead of waiting until 45–55% condition. Uses only legal service
quotes and known route pace, never rewrites damage, race RNG, balance
or victory conditions. `BALANCE_RISK_SERVICE=1` is isolated and
disabled by default. Candidate G and H require more matched evidence.

## Preparation calibration H and medal-priority experiment I

Seed450 H complete (36 prepared) with the **unchanged candidate B**
fast control (36) passes every existing DollarV1 guard criterion.
Prepared wins Easy 12/12, Normal 10/12, Hard 8/12. Rushed wins
8/12, 0/12, 0/12. Prepared Hard has two censored and two losses;
fast Hard has one censored. Median wages share for prepared cohorts
18.4%, 20.9%, 23.0%; fast 12.1%, 30.8%, 29.0%.
This is a promising tuning result, not independent qualification.
H changes only the benchmark driver's observable paid service choices,
not simulation, health, prices, reward RNG or available actions.
H release binary SHA256 55d904a5567dab6b1da5ede1b1b75b0dfb6adc625a41996d0bee18f2ae6f4a85.

The four G Hard caps are class-2 vehicles with only the F medal
despite substantial accumulated funds and rank B. New showroom
class 3 needs a D-or-higher medal; rank editions require an exact
healthy car rank, and the original benchmark insists on first place
for E/B even though second place grants a medal. Optional I combines
G, H and rational medal-first planning: enter a missing progression
edition when public pace, vehicle health, fuel and tech are adequate,
before discretionary upgrades increase the healthy rank. It never
changes an entry rule or manufactures victory. Compare I separately.

J is C's partial cash purse on won card races (actual game change)
with H's real paid preventive service decisions. That legitimate
cash source may reduce excessive dependency on jobs without
weakening the ledger or difficulty guard. Candidate C alone failed;
J is an independent combination, not yet selected. Preserve all
legacy cash and race answers unchanged.

I now has 36/36 prepared calibration attempts (seed450); combined
with the same candidate B fast controls, it passes the full guard:
12/12, 11/12, 11/12 prepared wins vs 8/12, 0/12, 0/12 fast.
Prepared races (median) 82, 122.5, 151; wage shares 18.5%,
19.3%, 21.0%; no prepared cap. Strong calibration on one seed is
not sufficient; independent seeds remain mandatory and high Hard
completion requires checking relative time, exposure, and failure.
The I strategy is a realistic decision path, not production economy
changes. Exact 36 prepared rows in i-seed450-medal-first.csv.

Separate unqualified J UI experiment: fixed the route's hardcoded
legacy credit labels, used actual engine reward preview for dollar
amounts and included card/rival cash on the result receipt. Its patch
dollar-route-receipt-ui-j.patch includes J's engine reward changes
as well as UI; if B is selected, card race cash remains zero, and
legacy reward display is preserved. No release claim until tests,
actual cross-platform layout and the selected balance are qualified.

J calibration complete, seed450 72 matched attempts: Easy 12/12
prepared, 9/12 fast; Normal 10/12 prepared, 0/12 fast; Hard
4/12 prepared, 0/12 fast (three prepared censored). Fast Hard median
wage share 38.4%, below the unchanged 40% bound. Every guard
criterion passes on calibration seed450; this does not qualify J
for release. Compared to I, J's lower Hard completion and
optional card purse change the economy rather than simply changing
observable planning. K combines J's purse with I's planning.
K release binary SHA256 f880642ad80cd0796a9d7875dc07db9895388e249acff2dd0885ed87562cce1d.
J release binary SHA256 6de73b05d8bde024eb6ebb2279c37c250a7efe660f80e5eee1e9261b81aca05c.
The UI experiment's updated core dollar tests passed (11/11),
including the real card pass/foul test and exact preview. Separately
the actual rival-win receipt test passed (1/1): paid amount uses
the finished event's tier even after generating the next tree.
Runtime UI compilation/test and real visual checks are pending.

Independent check I451 (complete, B production): 12/12 Easy,
8/12 Normal (one cap), 9/12 Hard prepared; prepared median races
70.5/124/133 and wage shares 17.9%/23.2%/22.6%. Against exact
B fast controls, the fixed quick guard fails two checks:
prepared Normal/Hard win fractions inverted by one attempt and
fast Normal/Hard wage fractions 43.3%/53.4%. The prepared strategy
is better, but this **is not qualification**. No bounds changed.
One Normal cap reached a class-4 car, rank6 and medals mask117;
two other Normal failures involved model69, one Mazda3 GX. Hard
failures included two model71 cases. The chosen direction should
avoid tying money tuning to a particular vehicle's unchanged
physical behavior.

Additional L fast-policy control uses the previously documented
BALANCE_PRACTICAL_RANK=1, which selects the highest measured rank
for the car rather than assuming its rating alone guarantees pace.
It still enters eligible championships without delay, still has
the same cash and service actions, and is not permitted to farm
below its measured rank. L is B production, H binary, no new code.
Compare seed450 first and then independent seed451, without
modifying thresholds. Continue I452/I453 and K450/K451; record
any cap, negative test or difficulty inversion exactly.

H independent seed452 (complete, 72 careers) passes every guard
criterion: 12/9/6 prepared wins vs 9/0/0 fast, wages 18.9/23.3/25.6%
prepared and 13.4/25.4/37.9% fast. Seed451 H completes 11/6/9
prepared vs 8/0/0 fast and fails ordering/wage checks. Combined
451+452 H passes all except Hard fast wage share 42.4%, narrowly
over the original 40% gate; 23/15/15 prepared vs 17/0/0 fast out
of 24 per cohort. This is meaningful independent success but still
not full qualification. Report both, not only the winning seed.

K seed450 complete (J actual production, I legal decision policy):
prepared 12/11/10 wins vs J fast 9/0/0, no prepared caps, prepared
wage fractions 15.9/18.4/18.7%; full calibration guard passed.
Independent seed451 remains running. I453 prep complete 12/8/10
wins, zero prepared caps; ordering inverted in this particular
sample, fast control pending. All raw outcomes retained.

The experimental runtime route-label regression passed (1/1) after
building native release runtime (three pre-existing warnings).
Actual core card/rival payout tests already passed; this does not
replace cross-platform visual checks when selecting final code.

I independent seed452 completes 11/9/7 prepared wins vs unchanged
B controls 9/0/0. Every guard passes on that seed. Aggregate
I451+452 23/17/16 prepared vs17/0/0 fast; just one censored
prepared attempt in each of Normal and Hard (out of24); full
guard still fails only rushed Hard wage share 42.4%. I is better
on these metrics than H (15/15 Normal/Hard prepare wins), while
I451 and I453 individually have a small difficulty inversion.
Do not change actual physics, rivals or target solely for these
holdouts. J/K and practical-rank fast control remain unqualified.

J451 fast now complete: Easy7/12, Normal0/12, Hard0/12; four
unresolved (Normal1, Hard3). Median wages 14.5%,39.7%,46.5%.
The partial card purse improvement is insufficient for the
unchanged quick guard. K uses identical fast decisions and production
economy, so K cannot qualify the fixed quick guard either, irrespective
of pending prepared cases. K451 prepared Normal already has four
unresolved out of twelve slots (seven observed); retain complete
results when available but do not release this candidate.

Independent I453 and B fast controls complete, all 72: prepared
12/8/10 vs fast7/0/0, zero censored. All wage shares below 28%;
guard fails only prepared difficulty ordering (Normal8 vs Hard10).
The improved prepared strategy is robust across multiple seeds
but the strict per-seed difficulty ordering is not. The observed
difficulty inversion cannot be fixed legitimately by forcing wins
or manipulating seed selection. Finish remaining L and K evidence
before deciding the next action.

### Closed experiments and targeted retry-policy audit

K451 prepared: 12/8/7 winners, Normal four censored, Hard one;
with J451 fast controls the quick guard fails unresolved runs and
wage share. L450 fast: 10/1/0 wins, Hard one unresolved, median
wage shares 14.3/26.2/28.1%. With I450 prepared all guard criteria
pass. L451 fast: 9/0/0 wins, Easy1/Normal1/Hard2 unresolved,
wage shares 14.8/35.8/51.8%; with I451 the guard still fails
difficulty ordering and wages. No changes to candidate B economy.

The exact seed451 Hard Mazda3 GX (model8) trace exposed a driver
harness problem rather than a price itself. Its first championship
at rank E yielded a medal; after four ordinary races, the runner
entered D at race8. From then on it endlessly re-entered the same
edition: its three heats automatically satisfied the benchmark's
"two races since last attempt" rule. The result is 600 races, six
wins, 211 championship attempts, 807 jobs, $200,409 service and
$199,080 revenue ($193,680 jobs), zero replacement cars. The
repeat policy has therefore failed to represent a competent
rushed player. A separate issue remains the previously observed
automatic launch and per-pass service wear: neither is changed
in this experiment. Likewise a Lancer manual seed453 stalled in
the service/pay cycle, so the issue is not exclusively one gearbox.

M test-only policy has one principled correction for every
model/difficulty: the first eligible championship at each rank
is still entered immediately; after a failed attempt at the same
rank with the same car, a fresh ordinary pass plus measured pace
sufficient for two of the three actual published opponents is
required before another attempt. A different car can retry.
It uses the actual adjusted prize opponent and the same standard
rank selection; no economy, vehicle physics, wear, rivals, seed
selection or guard thresholds are altered. The documented binary
SHA256 is 9d544c83683d1dce88a1f4c006fada77ebf7833143c8288fd1c52be41ef36f3c.
The exact patch includes the H optional prepared-service flag
but H is not enabled in these fast controls. The trace for the
same Mazda3 seed451 Hard: both meta states lost after 19 races,
11 wins, 3 championship attempts, 17 jobs, $10,399 service,
$15,180 earned ($4,080 wages, 26.9%), $6,541 remaining.
This is a genuine fast failure instead of a censored grind loop,
not a manufactured victory. Raw trace excerpts and exact row data
are retained. Re-evaluate all four previous seed cohorts under
one fixed M policy, keeping the original B/H/I/J/K/L results.

B-compatible UI correction (not J's rejected card purse):
route nodes and tooltips now show the engine's exact potential
cash for known events; mystery remains undisclosed and regular
card events remain card-only. The rival's result receipt records
the actual won tier's payment before advancing the tree.
Legacy labels and journal economics remain unchanged. Focused
core dollar tests 11/11, full core 271 passed/3 ignored, native
runtime label test 1/1 and full runtime 168 passed. Cross-platform
actual visual validation and fixed balance gates remain pending.

### M four-cohort retry results and N targeted lateral upgrade (06:14 ET)
All four M fast controls completed, 36 rows per seed, no race censor.
Easy/Normal/Hard completion counts and median wage shares:
450: 8/0/0, 12.87/25.01/25.78%; 451: 6/0/0,
14.92/26.98/29.22%; 452: 9/0/0, 13.30/24.29/26.27%;
453: 6/0/0, 13.50/22.63/22.36%.
Aggregate 451+452, unchanged I prepared vs M fast (24 per difficulty
and strategy): 23/17/16 versus 15/0/0; every unchanged full guard
passed, including wage/censor bounds. Quick 451 still fails strict
prepared ordering; likewise the 453 holdout. 450/452 individually pass.
This is not yet release-qualified.

A prepared Focus seed451 Normal/meta=true had 600 races, 588 wins,
class4 Golf R model37, $456,403 wallet and seven medals (mask117),
but the benchmark could only purchase a strictly higher class.
The game allows same-class purchases. N's optional prepared strategy
allows one legal lateral class4 upgrade, only when actual measured pace
cannot meet final route pace with 0.55s margin and candidate healthy
factory ET beats both current measured and factory pace by >=0.35s;
existing route pace and reserve checks still apply. No production
rules, prices, physics, guard thresholds or opponents change.
Factory probe: Golf R 13.379s/$42,500; Mustang GT 12.922s/$40,000;
Challenger Scat 13.133s/$52,000.
Exact targeted replay: meta=false unchanged 132-race win; meta=true
bought Mustang GT at race146 with $2,400 remaining, measured 13.274s,
then completed at race159 instead of censoring at 600.
N binary SHA256 800e15a29d5e1638d88ccd9ae407784c3321a1b076542ed481080b395e43bb04.
N fixed four-cohort prepared validation still running; partials retained.
No N adoption until full data and unchanged guard.

Actual B-compatible WASM locked build succeeded (offline HTML 45 MB);
the native/browser receipt replay test is still unverified: the local
Chromium launcher points to a missing binary, and the official
Playwright download fails with HTTP403. No visual browser pass claimed.

### N exact quick cohort completed (06:39 ET)

The cloud execution container restarted; restored the exact N policy from
the committed patch, and verified the reconstructed release example has
the **same SHA256** as the original N binary. An incomplete Git blob
from the previous UI checkpoint was restored from its intact parent and
the B-compatible reward-preview patch; the fetched source now matches
the full local Git blob. Eleven focused dollar tests passed.

Quick seed451: 72 matched actual attempts. Prepared 12/9/9 wins;
fast 6/0/0 wins (12 per difficulty and strategy), no censor.
Median prepared wages as a share of cash earned: 17.9/23.2/22.6%;
fast: 14.9/27.0/29.2%. Every unchanged review bound passes on this
raw evidence. This is a calibration report from preserved exact rows,
not the final integrated CI gate. The independent prepared cohort 452
and separate 450/453 checks are being completed; the original gameplay
state, thresholds, prices and physics remain unchanged.

Both fixed cohorts are now complete, 144 matched rows. N prepared
23/18/16 wins vs M fast 15/0/0, 24 attempts per group; one Hard
prepared censor, none elsewhere. Each fixed cohort and the aggregate
pass all original review bounds on raw evidence. The combined binary
reproduces the targeted Mazda3 retry and Focus lateral-purchase CSVs
byte-for-byte. The full restored core suite is 271 passing, zero
failures, three previously ignored; Python guard unit tests 4/4.
The combined policy patch is archived; actual integrated quick/full
executions and independent 450/453 rows continue. Do not treat the
raw-review result as hosted release qualification.

### Integrated candidate and independent checks (07:16 ET)

The exact combined example rebuilds to the same SHA256
`7a6ae4407c14adea8f870ebe00eb979e796d63c864dbffefdfd46b8cd68a7068`.
The real quick guard command (no report-only flag) exited successfully,
all 72 rows exactly equal to the archived fixed-cohort evidence.
The actual full guard is running separately.

Calibration seed 450: prepared 12/11/11 and fast 8/0/0, all review
bounds pass. Independent seed 453: prepared 12/8/10 and fast 6/0/0.
Seed 453 fails the single-cohort prepared difficulty ordering despite
all other bounds passing. The aggregate across all four seeds (288
attempts) passes all bounds: prepared 47/37/37 vs fast 29/0/0 out of
48 per difficulty and strategy, one Hard prepared censor. Prepared
median races increase 80.5 / 123 / 150.5. This is evidence of a clear
preparation advantage, not proof of perfect difficulty ordering in
each small sample. Retain the independent inversion; do not tune to
the holdout or weaken the original thresholds.

All policy changes are confined to the benchmark driver and its
explicit strategy-specific environment flags. The production balance
candidate is unchanged. No arbitrary hidden assistance, payouts,
physics, or forced wins were added.

The separately executed actual full guard also exited zero; all 144
rows match the earlier fixed-cohort evidence exactly. Quick and full
commands completed without report-only flags. Hosted comprehensive
cross-platform CI and the release gate remain mandatory.
