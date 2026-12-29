# Drag Engine contributor instructions

## CI scope and release procedure

The normal CI entry point is **Rust runtime build and gated release**. Every pull
request must produce the stable **Drag Engine CI** aggregate check, even when no
game build is needed. Changes must be assessed from the actual Git diff (including
deletions and both sides of renames) and the PR **source** branch
(`github.head_ref`), not the target or `refs/pull/*/merge` label.

| Change scope | Required validation |
| --- | --- |
| Documentation only | CI scope self-tests and aggregate summary; no game compilation, rendering, simulation or APK build. |
| Sprites, presentation, layouts, controls/input | Native Windows and offline WASM builds, native/web framebuffer parity, desktop UI/controller smoke, mobile layout/touch input and applicable paint/reward tests. No unrelated balance suites. |
| Physics and mechanical parts | Rust core/runtime tests and the relevant matched physical, durability, workshop and economy simulation suites. Do not run unrelated 32-suite matrices by default. |
| Economy, progression, challenges, rewards | Targeted core, progression, economy, Easy-risk, paid workshop, retry and rank balance; core/runtime tests and relevant actual UI/journal checks. |
| Mixed changes | Union of every affected scope. Shared state/physics, compatibility, build, workflow, unclassified or unreadable changes default to comprehensive validation rather than a guessed narrower scope. |
| `bal/*` source PR or manual **deep** option | All 32 balance groups and comprehensive cross-platform gates, using the existing full seed profile (larger core campaign/tree/specialist and rank-matrix coverage; fixed witnessed regression cases remain unchanged). |
| Release candidate (`release/*`, `release`, `main-integration-preview`), ordinary manual comprehensive run, or main push without verified identical-tree evidence | All 32 regression-depth balance suites, Windows/Linux and Android core, native/Web build, all existing desktop/mobile smoke and full-play/parity tests, real ARM64/x86_64 APK packaging, x86_64 emulator save/archive/race replay, exact APK checksum/ABI checks. Manual deep optionally expands the existing full profile. |
| Verified identical-tree main push | Reuse only completed comprehensive PR regression evidence from the exact tested Git tree and unchanged trusted CI policy. Rebuild all new Web/Windows/Linux/Android artifacts; run four-scene native/Web framebuffer parity, desktop and mobile actual save/reload smoke, all portable executable checks, Android APK packaging/emulator/save/replay and permanent signer/checksum checks. |

## Balance branch workflow

When a feature needs balance work, first implement the actual feature on its
feature branch. Branch `bal/*` **from that exact feature commit**, not from
main. Run the deeper CI matrix on the balance branch; iterate on calibration
and evidence there until it is ready. Open the balance PR with `bal/*` as the
source and the original feature branch as the destination. After the deep gates
pass and the balance changes are approved, merge that balance PR into the
feature branch. Then open or update the ordinary feature PR targeting main.
Do not directly merge a balance-only branch into main by default. The planner
recognizes `bal/*` from `github.head_ref` regardless of the destination branch.
The economy group also qualifies the versioned DollarV1 game with matched
seeded starter careers. Use the explicit real-action policy flags in
`scripts/dollar_economy_guard.py`; legacy balance stays unchanged. Count
run caps as unresolved, never as defeats, and require exact cash ledgers
and real vehicle progression. Do not tune on the fixed CI holdout seeds.
The normal feature PR uses changed-scope validation; a comprehensive pre-merge release gate is still required. Main will run all 32 suites again unless the exact validated-tree evidence qualifies under the rules below.

## Explicit release-candidate gate before main merge

A green targeted feature PR is **not** a release-ready result. Before merging
an integrated release candidate to main, run comprehensive **quick regression**
validation against the exact candidate commit/tree: either use a `release/*`
source PR, or manually dispatch **Rust runtime build and gated release** on the
exact feature/integration branch with `deep` unchecked. Confirm the run's head
matches the intended candidate; a changed commit or changed integration tree
requires a new gate. The release-candidate run must show all 32 balance groups,
portable/native/web/Android gates and the successful aggregate. `bal/*` remains
the deeper engineering calibration path, not the normal release regression
profile. Do not broaden every ordinary PR merely because its destination is
main. A targeted PR check is sufficient only for its identified change scope;
it cannot substitute for the explicit comprehensive pre-merge release gate.
Main independently rebuilds its exact commit and validates all release outputs
before Pages or release publication. The full comprehensive quick regression
is the default; an optimization may reuse expensive prior regressions only
under the following fail-closed, main-push-only policy.

### Trusted validated-tree fast path

A same-repository PR to main with all 32 balance jobs, every required full
native/Web/Android/portable gate, and the successful **Drag Engine CI** check
may record the actual Git merge commit and tree checked out by Actions. The
scope job uploads a small structured immutable receipt. On a later ordinary
main push, the trusted installed policy discovers the uniquely associated
merged PR using GitHub's authenticated API. It must verify the exact workflow
ID/path, same repository and PR/head/base, completed successful first run
attempt before merge, exact job-name/conclusion matrix including balance
coverage aggregate, and the required nonexpired matching artifacts. Receipt
ZIP size and GitHub artifact SHA-256 are checked, and the actual tested Git
commit's parent identities and full tree are independently queried from
GitHub. The pushed main tree must match that actual checked-out tree exactly
(commit hashes may differ for a squash). Main must be adjacent to its previous
commit and the installed CI/build/test policy fingerprint must be unchanged.
Evidence older than seven days, missing, expired, ambiguous, a rerun/partial
attempt, failed/cancelled/targeted PR, fork, direct/forced push, policy or
configuration change, manual dispatch, or API failure means the full original
regression runs. Never provide a manual reuse flag or accept a user-provided
run ID/receipt. The first policy merge therefore reruns everything.

A verified main run reuses the prior 32 balance suites, full Web playthrough,
large parity/UI suites and per-platform unit regression. It does not reuse
release binaries: freshly build exact main Windows EXE/ZIP, offline WASM,
Linux/Windows portable CLI, and both Android ABIs. Check the built
portable executables on the corresponding Linux/Windows CI targets;
this validates the runner's ABI, not compatibility with every older Linux
distribution/glibc. Measure actual native/Web framebuffers for title,
creation, garage and race; execute desktop and mobile Web save/reload/race
smoke; keep real Android emulator installation, archive/journal replay and
manual shift smoke. Validate the permanent signer on the exact downloaded
APK, compare same-run checksums, and publish Pages/release only after the
stable aggregate passes. The aggregate names the reused PR/run/tree, and
explicitly distinguishes reused from rerun checks. Full validation remains
unchanged for ordinary PRs, release candidates, balance branches, and any
unverified main run.

All previously required release assertions, exact journal/simulation fixtures,
artifacts and checks remain. None may be weakened to obtain a green run. The
aggregate must check all selected jobs succeeded and any omitted jobs were
intentionally skipped. The balance reusable workflow must verify exact expected
matrix artifact coverage and success; unknown scope or lost history means broad
validation; a classifier/self-test infrastructure failure runs comprehensive
fallback and must not yield a passing aggregate. Never classify a modified build
manifest, workflow, policy or shared state/physics module as documentation.

Only an actual main-branch release run can deploy Pages or publish the exact
validated EXE, portable ZIP, offline WASM and same-run signed ARM64 APK. Publishing
also requires the successful aggregate; PR builds never publish. Preserve
archive migration, exact journal replay, anti-reseed, release signing and asset
integrity gates. Technical simulation caps are observations/censors, not losses.

CI concurrency groups are workflow + ordinary PR number, cancelling only a
superseded revision of that same PR. Never cancel a different PR, main run,
release candidate or manual/release run. Protected runs use a unique run ID so a
new pending run cannot silently replace an old one.

Before adopting this policy on the protected default branch, verify that branch
protection/rulesets require the single stable **Drag Engine CI** aggregate
check. If old standalone job contexts are required, migrate them only after the
aggregate has appeared successfully in a real PR. Do not remove protection or
change required checks merely to make an unvalidated PR mergeable. Keep the
manual standalone Portable Rust and Headless gameplay balance workflows available
for intentional diagnostics; normal PR runs invoke their selected reusable jobs
rather than duplicating the same matrices.

Desktop Web smoke runs 33 existing commands across four independent shards,
with the menu capture/check and the two order scenarios kept together. Each
shard uploads uniquely named evidence and a structured receipt of actual GitHub
step outcomes, checked-out commit/tree, run attempt and offline build digest.
The existing web-smoke aggregate verifies exact scope coverage across all four,
rejecting mismatched, missing, failed, skipped-selected or extra results; short
validated-tree reuse selects only the real desktop initial save/reload test.
A partial retry can inherit a successful shard from an earlier attempt of the
same run only if authenticated GitHub job history proves that exact execution
was carried forward unchanged, and its receipt matches the current commit,
tree, run, build digest, scope and outcomes. Reject future/foreign attempts,
ambiguous or unavailable history, and any stale receipt from a rerun shard.
This does not change the first-attempt-only prior-PR reuse policy above.
The prior-PR proof requires all four shard jobs/artifacts and aggregate success.

When changing CI scope, run `python3 scripts/test_ci_scope.py`,
`python3 scripts/test_ci_release_reuse.py` and `python3 scripts/test_ci_web_smoke.py`, lint the workflows,
and check both positive/negative gate plans, fallback, selected job/artifact
coverage, publication dependencies, and concurrency behavior. Treat new paths
as comprehensive until an explicit safe category is verified. User-approved
release rules should not be altered without authorization.

Routine CI excludes macOS. For optional macOS compatibility validation, manually dispatch Portable Rust with `include_macos: true` (the manual default). This does not replace any required Windows, Linux, Android, Web, balance or release gate.
