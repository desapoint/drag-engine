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
- Use `--campaign-seeds`, `--tree-seeds`, `--strategy-seeds`, `--ranks 1,3,5,7`, `--difficulties 0,1,2`, `--assists 0,3`, `--policies 0,1,2,3,4,5,6,7,8,9` to select a matched experiment. Additional policies 10 and 11 use more proactive maintenance (80% threshold) with Auto or lower-rank preference; compare them separately with the default 55% threshold. No implicit random seed; each profile repeats seed indices starting at zero.

The public Rust session API drives the whole campaign; the isolated tree fixtures run the same game rules but install an initial rank-appropriate assembly to separate tree difficulty from the economy. The tree test enumerates **every connected path** and every actual revealed card choice, without rerolls/ban actions; a separate campaign policy exercises finite bans and rerolls when current cards do not fit. The specialist test follows policies that can buy and fit real components only when legally in stock and affordable. A dormant prerequisite is deliberately not treated as a failed test. The campaign uses no injected cash, medals or inventory, and treats immobilization, terminal loss, and the race/action cap as separate outcomes. Reference manual inputs use reaction and shift timings rather than physics shortcutting. Curves and performance therefore reflect the same implementation as the released game.

Read `report.md` first, then `summary.json` and the raw `*.csv` files; the three raw execution logs are retained. Inspect zero-win rank/seed clusters, median race counts and maintenance/workshop cash, active vs dormant build survival, and matched cash/card routes. Leaf-count rates are not player win rates; many card branches can arise from the same tree. No expected 50% win/loss rate or guaranteed build. Optionally use `--fail-on-change` with an explicitly selected comparison and threshold when a frozen balance is desired. A change can be a legitimate intended difficulty change, so comparisons flag material differences both upwards and downwards without automatically failing. Missing/duplicate cases, unparsable data, driver fouls, and simulator/test failures are actual test failures. The committed v12 quick reference preserves the pre-tuning data. CI now compares to the provisional v13 initial-balance quick reference, an exact matching seed subset of the extended local run, and flags large shifts. These are not arbitrary win-rate targets; replace the reference deliberately when adopting a new tested balance. Keep a previous `summary.json` to compare the same seed profile as cards, perks, vehicles, and progression evolve. Use `--driver-xp 300` to test the existing max-level driver experience baseline separately from fresh saves. Add explicit profile parameters for future meta-perk levels when they become real mechanics; don't inject hypothetical synergies into the baseline.

The separate **Headless gameplay balance** workflow runs on relevant pushes/PRs and supports manually choosing full coverage. It publishes a Markdown Actions summary and the underlying evidence CSVs as artifacts.
