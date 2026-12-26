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
| Release candidate (`release/*`, `release`, `main-integration-preview`), main push or ordinary manual comprehensive run | All 32 regression-depth balance suites, Windows/Linux/macOS and Android core, native/Web build, all existing desktop/mobile smoke and full-play/parity tests, real ARM64/x86_64 APK packaging, x86_64 emulator save/archive/race replay, exact APK checksum/ABI checks. Manual deep optionally expands the existing full profile. |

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
The normal feature PR uses changed-scope validation; its eventual main merge
still triggers all 32 regression-depth balance suites and the full release gate.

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
Main still independently reruns comprehensive quick validation before Pages or
release publication, using the resulting exact main commit and same-run APK.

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

When changing CI scope, run `python3 scripts/test_ci_scope.py`, lint the workflows,
and check both positive/negative gate plans, fallback, selected job/artifact
coverage, publication dependencies, and concurrency behavior. Treat new paths
as comprehensive until an explicit safe category is verified. User-approved
release rules should not be altered without authorization.
