# Stock roster and career foundations — review evidence

**Draft only; not merge-ready.** Base: `fc7d141f1bedb7bcf77d13d4e0e742e2ccb3f2c9`.
No artwork, CI/release workflow or arbitrary stock horsepower buffs changed.
Stock fidelity, progression fairness, and save migration are separate review
decisions.

## Validation

- 250 Rust core tests passed, 0 failed, 3 pre-existing ignored.
- 138 native runtime tests passed, including actual paid TCU preset journal
  replay, current named starter replay and seeded prize ownership.
- 65 showroom entries (64 primary-source-backed OEM trims + deliberately
  approximate EK-inspired Civic), 13 used starters, **78/78** valid
  deterministic full quarter-mile passes. Final stock audit was byte-for-byte
  unchanged after the TCU and upgrade corrections. OEM maps enforce rated
  crank-power ceiling across the stock operating band; actual modifications
  and torque/thermal/fuel constraints remain in the solver. Source details
  and estimated parameters: [daily roster](daily-roster.md).

Reproducibility:

```sh
cargo test --release --lib
cargo test --manifest-path runtime/Cargo.toml --lib
cargo run --release --example stock_roster_audit
BALANCE_CURRENT=1 BALANCE_FIRST_SEED=450 cargo run --release --example balance_platform_upgrades -- 2 1 0 16
```

For this matched sample, benchmark executable used native stable Rust 1.101
and the same release profile override `CARGO_PROFILE_RELEASE_LTO=false`,
`CARGO_PROFILE_RELEASE_OPT_LEVEL=3` across paired variants. Exact raw samples,
failed experiments and traces were preserved in the private evidence archive.
Use `BALANCE_META_STATE=1` to log actual earned progression state, and
`BALANCE_PRIOR_META` to replay an explicitly identified earned carryover
fixture. No current career gets injected credit, parts or predetermined
race outcomes.

## Final combined candidate, actual matched careers

Policy16 uses paid work/wait, safe eligible race trees, compatible upgrades
and torque-aware preparation. Policy21 progresses rapidly, enters eligible
championships immediately, uses the active car's highest earned rank,
saves for a better actual showroom replacement, and permits at most two
urgent work days for severe known hardware degradation. These *benchmark
policy choices* are not gameplay limits or forced retries.

Easy seeds450–451; Normal/Hard seed450; EK-inspired and Focus DCT used
starter; both fresh economy modes. Each cell is wins / confirmed losses /
policy blocked (not a terminal loss). Technical censor separately counted.

| Strategy | Difficulty | Fresh no meta | Fresh meta | Total | Median races | Median game ticks |
|---|---|---:|---:|---:|---:|---:|
| Prepared | Easy | 3 / 1 / 0 | 4 / 0 / 0 | 7 / 1 / 0 | 53 | 2832.5 |
| Prepared | Normal | 1 / 1 / 0 | 1 / 1 / 0 | 2 / 2 / 0 | 120.5 | 4359.5 |
| Prepared | Hard | 1 / 1 / 0 | 2 / 0 / 0 | 3 / 1 / 0 | 119.5 | 4721 |
| Emergency fast | Easy | 2 / 2 / 0 | 0 / 4 / 0 | 2 / 6 / 0 | 79.5 | 1367.5 |
| Emergency fast | Normal | 0 / 2 / 0 | 0 / 2 / 0 | 0 / 4 / 0 | 89.5 | 1040.5 |
| Emergency fast | Hard | 0 / 1 / 1 | 0 / 2 / 0 | 0 / 3 / 1 | 89.5 | 1028.5 |

No technical-horizon censor in these 32 matrix observations. Median game
ticks include actual paid jobs, waits and service; prepared routes may
require fewer races but meaningfully greater calendar time. The small
sample is not a statistical proof of strict difficulty ordering. Easy
competent fast no-meta is 2/4, not a validated 60–70% target; earlier
expanded value-aware fast no-meta was only 2/12 with 0/12 fresh meta wins.
The career remains too punishing for this target, and the draft must not
claim it is fully fair. An attempted isolated Easy E/D tree offset gave
0/16 fast wins before and after; that failed pacing experiment is **not**
included here. Instant-loss stakes remain unchanged.

Actual prior final-candidate Easy win, EK seed450, bank4, packed perk
levels1184033, driver XP[0,0,265,45]. Carrying this exact legitimate state
to seed451 gives one prepared win and two prepared losses across the
three difficulties; fast loses all three. This is an earned mature-meta
witness, not a guaranteed benefit or any live save migration. Three-tier
progression money remains a separate design, not implemented here.

## Genuine earned vehicle prizes and choice diversity

Separate 24-career matched prize-targeting sample (two seeds/two starters,
all difficulties + fresh economy toggles): prior prize pool 15 wins/9
losses; ranked pool 14 wins/10 losses, 2 claims. Ranked pool:
Easy6/8, Normal5/8, Hard3/8. Actual B claim seed450 meta: race45 Mustang GT,
wallet158→158, became active and was raced through a later loss. Actual
E claim seed451 standard: race107 Impreza RS, wallet1917→1917, actively
used and eventual win at143. Prize rewards are not guaranteed wins.
Unit fixtures drive real E/B first-place races and claim, validate all
12 E / 4 B deterministic seeded models across128 seeds, pending class
prerequisite, duplicate prevention and zero paid price. Existing old
unopted fixture IDs retained and no vehicle resale feature presently
converts a prize into instant credit.

One Easy seed450 matched preference set under the prize-pace candidate:
Mustang GT, Golf R, Challenger R/T, Challenger Scat Pack or class3 WRX
each completed both toggles (2/2 each). Actual combined vehicle costs
955/875/935/985/535 credits respectively. These limited data demonstrate
alternative viable choices; all-Mustang results under a single purchase
score were benchmarking bias, not proof of vehicle dominance.

## TCU and remaining automotive scope

Paid preset requires actual programmable controller, cash/time (or
expertise/time for DIY), and free state. Stock/Street/Drag actual observed
reference totals, not uncapped engine-power buffs:
Focus DCT16.962/16.919/16.888s, Sentra CVT16.784/16.543/16.326s,
Mazda3 converter16.337/16.253/16.151s. No mid-race changes or assist
replacement; actual paid journal replay verifies clock/wallet/tune/current
ET. Fully custom TCU map is deferred.

Strict class3, no unwanted class4 prize acceptance, matched Easy seed450:
Altima V6 CVT previously censored at600 races in both modes; TCU preset
makes both actual class3 finishes possible (140/122 races, total final
ET12.876/12.863 vs13.043/12.978). Mazda3 turbo converter class3 also
completes. Forte GT DCT remains rank A, technically censored after600
in both toggles even with compatible upgraded parts/TCU; it can still
progress by acquiring another named vehicle, but its strict single-car
high-tier performance package gap is separate work. Do not fabricate
factory output or pretend this gap is solved.

## Mandatory review before release

Runtime RULESET_VERSION remains 28 on this draft. **Do not merge this
draft until a save decision is approved.** New physics, payout cadence,
prizes and action105 change deterministic journal behavior. Recommended
release step: bump to29 explicitly and keep incompatible prior journals'
raw metadata/history intact via existing archival decode behavior; start
new runs. If continued active old runs are required, retain old ruleset
execution or implement a separately verified migration. Do not silently
replay an old journal under these changed rules. No migration, merge or
release was performed by this change.

## v29 save policy (approved: archive old runs and start fresh)

Current native desktop and Android app-private `runs.json` are backed up
byte-for-byte to numbered `runs-archive-v29-N.json` siblings before any
replacement. Browser localStorage uses `drag-runtime-preview-v1-archive-v29-N`
and retains older legacy keys. Backup names are immutable; an identical
backup is reused, a different original receives a new number. A failed
backup blocks changes rather than pretending no saves exist.
Current slot storage retains the original structured event/journal content
and marks unsupported versions visibly archived, nonplayable and ineligible
for current rules records; no legacy replay or reinterpretation occurs.
The archive list permits one explicit fresh v29 career per eligible v28
meta bank. Only the already serialized, validated beginning-of-attempt
XP/points/perk levels carry; the v28 schema lacks a separately persisted
current/end-of-attempt bank, so those unbanked values cannot safely migrate
without replay. A single committed transaction consumes this carry and
creates the fresh save, with original events/history untouched. On failure
the archive remains unclaimed. Driver-assist settings and meta mode remain
locked for the transfer; new seed, named car and difficulty may be chosen.
Preferences storage is independent and unchanged. Unknown/versionless
journals remain archived without carry. New careers start at the full
initial ruleset v29; ordinary new saves still start with zero bank.

### v29 holdout, named pit parity, and informed reward previews

The new holdout (EK starter, seeds452–455; 48 actual careers, all
three difficulties and both zero-bank economy modes) exposed the limits of
the earlier narrow sample. Matched tests used policy16 prepared and
policy21 emergency fast. The historical card score is reproduced only
with `BALANCE_HISTORICAL_CARD_SCORE=1`, because the old key3 meant
Civic launch slip but named-car ET. The table below uses the historical
score to isolate pit service and longer-cooling experiments.

| Mode | Easy prepared | Easy fast | Normal prepared | Normal fast | Hard prepared | Hard fast |
|---|---|---|---|---|---|---|
| Original draft | 4/8 | 1/8 | 4/8 | 0/8 | 4/8 | 0/8 |
| Real named pit service | 5/8 | 2/8 | 7/8 | 0/8 | 2/8 | 0/8 |
| Isolated 180-second cooldown trial | 6/8 | 2/8 | 7/8 | 0/8 | 3/8 | 0/8 |

Counts are victories out of all observed careers, not inferred odds. Some
remaining fast cases are immobilized (not converted to defeats); individual
raw outcomes are preserved. The longer fixed cooling experiment was not
selected: it did not improve rushed robustness, and no competitor pace or
instant-loss protection was changed. Engine wear decomposition on the
trial showed many Mustang passes at 96–98 C coolant/oil, thermal wear zero,
but base 5 plus 3–4 points from intentionally chosen cumulative performance
cards. This is a real tradeoff, not an unexplained thermal bug.

Named-car quick pit service now uses a previously delivered model-qualified
tire assembly or a prepaid portable fluids supply, a real labor fee, and
exactly the existing one-unit pit window. The removed tire identity and
condition stay in inventory; neither parked Civic state nor other parts
are repaired. A single quick service and elapsed cooling consume the
same original time budget, not a free bonus. Native real-race regression
and profile journal reload cover actual wallet, time, condition and
inventory. The separate fixture `BALANCE_PIT=1` allows the benchmark to
prepare these supplies legitimately.

The correct common preview key45 now reports current reference quarter-mile
ET in seconds on both Civic and named cars; key3 is launch slip percentage.
Named preview keys9/10/13/14/20 now share the exact architecture-specific
routine wear implementation used by the real career solver. Thermal,
transmission overload, shutdown wear and actual damage remain separate.
The card interface distinguishes estimated ET and routine wear, and the
benchmark scores the actual ET rather than accidentally minimizing Civic
launch slip. `BALANCE_WEAR=1` compares a deliberate wear-conscious policy;
`BALANCE_PRACTICAL_RANK=1` permits rushed ordinary tree selection using the
current measured car capability, never deliberate farming below that
capability and never delaying an eligible championship.

DCT segment evidence: actual class3 Forte GT (model17) acquisition and
real DCT races before normal class4 replacement on seeds450–451, both
economy modes, gave 4/4 prepared Easy wins. This is viable **vehicle
progression**, not proof that the Forte alone can win the final. The
current roster has no class4 DCT; a strictly DCT-only S completion is
not yet supported by the named roster. Earlier strict Forte-only samples
were censored, not losses. A deliberately early fleet-first rush experiment
(policy22) lost 12/12 Easy on seeds450–455, so it is not a recommended
strategy.

At this stage the target of 60–70% competent fast Easy wins and
80–90% prepared Easy wins remains unverified. See final matched raw
evidence for practical-rank, wear-aware and additional holdout outcomes.
No artwork or approved Mazda bytes differ from current main
`c96f5a240b3defe2df8f5dce8cc07317263009ae`. Test fixtures are explicitly
v29 synthetic journals with the same original event sequences and
assertions; real v28 journals are never relabeled or replayed.
