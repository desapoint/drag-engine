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
