# Bounded risk-aware benchmark comparison (test only)

Base game correction: 5c7e473fe4fd9c25868c4c45b4a0fe2e9bbe3031. These examples and CSVs make no further game/price/physics/rival/reward edits.

Commands:
- `BALANCE_CURRENT=1 cargo run --release --example balance_risk_probe -- 2 1 x 15`; repeat 16.
- `BALANCE_CURRENT=1 cargo run --release --example balance_risk_lateral_probe -- 1 1 x 15`; repeat 16.
- Both use Civic, all difficulties and meta flags, real new acquisition journal 104. Policies15/16 are purchase/prize-seeking respectively. First covers seeds450–451, final variant seed450 only; no additional optimization after these bounded runs.

The risk-aware policy uses observed component condition decline per owned car, budgeted compatible reinforcement fits, projected three-heat wear, actual posted opponent pace, owned-car live reference ET comparison and real repairs/repair kit before marginal races. It still sometimes commits a risky pass when legal alternatives are exhausted; such defeats remain real. The final variant additionally reevaluates owned higher-class cars and permits a paid same-class class4 upgrade when a better factory showroom value is available and current rank is insufficient. Any 600-pass cap is an unresolved measurement censor, never a loss.

| Matched sample | Wins | Actual terminal losses | Censored | Median passes | Median ticks |
|---|---:|---:|---:|---:|---:|
| Adaptive base seeds450–451, 24 | 1 | 23 | 0 | ~92 | ~1800 |
| Risk aware seeds450–451, 24 | 2 | 16 | 6 | 185.5 | 3837.5 |
| Final lateral seed450, 12 | 2 | 10 | 0 | 242.5 | 6000 |

Risk aware: all 24 reached class2/3, 16 class4; median acquisition pass12/52/126.5 among reached. Gross 8759, service5068, parts2330, vehicles720 median. 201 fleet checks,58 switches,241 additional risk repairs,54 compatible reinforcement fits,50 remaining marginal starts. Final lateral: all12 class2/3,11 class4; median acquisition12/57/127, median gross12877.5, service7981, parts3896, cars747.5. 2149 owned-focus checks,86 risk fleet checks,78 switches,89 repairs,33 reinforcement fits,22 marginal starts,2 paid same-class purchases. No ledger discrepancies and no natural prize claims in these samples. Every win Easy/meta-on.

Case validating lateral purchase: seed450 Easy/meta purchase policy previously censored600 with class4 Golf R, rank A and cash5559. Final lateral actual paid same-class purchase enables Mustang GT win at392 passes, 8052 ticks, last12.018s against12.978; gross19960, service13126, parts5630, cars1140. Other variant wins GR86 class3 at218 vs290 passes in original risk-aware. No claim of target fairness: caution can delay defeat or produce censored runs; even the best observed improvements incur high real maintenance and clock costs. Normal/Hard victories not achieved in bounded cohorts.

Separate same-policy matched Civic72 comparison (seeds450–453 all difficulty/meta and policies9/11/12) CSVs included: historical *current acquisition reference* negative-control M95 before rank fix 2W/31 terminal losses/3 immobilized/36 censored; corrected 5W/31 terminal losses/3 immobilized/33 censored. All ledger checks passed. Rush remains0/24. Actual reference change fixes known misclassification, but does not guarantee wins and does not settle final economy calibration.
