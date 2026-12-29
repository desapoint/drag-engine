# Drag Engine

A standalone Rust game engine for a drag-racing incremental roguelike, plus a small playable browser cockpit. It is separate from DragLab and the live Redline Relay site.

## Play

```sh
rustup target add wasm32-unknown-unknown
sh scripts/build-web.sh
python3 -m http.server 8000 --directory dist
```

Open http://localhost:8000. Enable sound if wanted. Stage, launch on green, and shift in the yellow band with the main button or Space (when focus is outside an interactive control). Choose one reward after a win: a fitted part, extra permanent chips, or an eligible reroll refill. Four districts, 24 rounds, and seeded one-race forks within the same ladder. A loss resets the next run to rival one and removes run-only parts; chips and garage ranks carry over. Browser storage retains the draft and fork checkpoints; reloading a partially driven race restarts that race. Save export/import is explicit and versioned; there is no cloud sync.

**Alpha F/E save reset:** this build requires a new save (schema 6). Earlier slots cannot be loaded; there is no migration or legacy torque option. Race, rank estimates and dyno always use the same smooth torque envelope. Cosmetic/audio settings remain independent. During alpha development breaking changes can require new saves; backward compatibility is not promised.

## Native engine and audit tools

```sh
cargo test --locked
cargo run --locked -- check
cargo run --locked --release -- bench 48
cargo run --locked -- wav 0 i4-3000.wav
cargo run --locked -- wav 1 v8-1500.wav
```

The library uses only Rust std. Core physics advances at 120 Hz and never reads the device clock. Call `Race::step` with an action for each simulation tick; seed + build + actions reproduce the pass. The browser uses a fixed-step accumulator instead of tying race speed to render rate, and pauses while hidden. Very large foreground stalls pause instead of forcing catch-up. The browser does not yet export exact race replays; pass replay is a core API behavior tested by the bench and unit tests.

Audio is synthesized by Rust from RPM, load, slip, and race events. Crank phase times the impulses; physical firing routes, runner travel delays, and intake/boost change the spectrum without a fixed car-name EQ. The I4 and cross-plane V8 engine modes are exposed in the cockpit. Wankel and 2-stroke are DSP fixtures, not selectable career cars. The matched WAVs both have 100 pulses/s. They are real synthesis, no bundled reference recordings. Timing and spectrum differences are tested; perceptual likeness has not been validated across cars or speakers.

## Hosting and platforms

The browser adapter is static and uses relative URLs, so GitHub Pages can serve it under a project path without a server. Select **Settings → Pages → Source → GitHub Actions**, then run **Web build and Pages** from Actions. This produces a static artifact; only a manual dispatch deploys. The host can be replaced by serving the same `dist/` on any HTTPS static host. WebAssembly and AudioWorklet are served from the same origin.

The native build provides the Rust library and command-line checks/WAVs. Routine portable CI covers Windows, Linux and Android core compilation. macOS compatibility is opt-in via the Portable Rust manual workflow (`include_macos: true`, default for manual dispatch). A packaged native graphical cockpit and Android APK are not part of this first slice. No live service, package registry or account is required to play the web build once served.

## Layout

- `src/race.rs`: fixed-step race, timing tree, shift window, opponent pace and timing slip. While upshifting, the tach and engine audio follow free RPM decay and clutch synchronization over the existing torque cut; the timing rules are unchanged.
- `src/progression.rs`: career data, seeded forks, run-only rewards and portable saves.
- `src/audio.rs`: platform-independent procedural audio and tests.
- `src/audio_tire.rs`: dry tire resonance, scrub and contact release adapted from [Unity DragLab's tire synth](https://github.com/desapoint/DragLab/blob/dd99b10d7c534e68ca887c1b42d3f0b1d2681715/Game/Assets/DragLab/Scripts/Domain/TireFeedback.cs). Road speed and an audio-only split of the normalized slip signal drive the two contact voices; traction and race timing are unchanged.
- `src/bridge.rs`: small number-based Wasm adapter; `web/` is only UI, I/O and rendering.
- `tests/web-smoke.mjs`: tests the compiled Wasm ABI, including save recovery and actual PCM output.

## Local Civic EK quarter-mile and exhaust A/B

```sh
cargo run --locked --release -- civic-ab ./civic-ab-output
```

This runs a repeatable, 120 Hz quarter-mile pass with a scripted reference driver and
an EK-inspired naturally aspirated I4 fixture. The mass/drive approximation, engine
dimensions, and exhaust dimensions are prototype values, not measurements of a
particular real trim. The same RPM, load, gear, and event trace drives both 48 kHz
renders. A is a more damped factory-style exhaust; B is a less damped setup.
Only the exhaust's length, reflection, filtering, and transmission change. It is an
isolated engine/exhaust comparison, not a full race mix or a power-gain claim.

The output contains two separate WAV files, an A-then-B WAV (one-second separator),
and the common telemetry CSV. This native test does not add a Civic to the browser
career or implement a championship, vehicle art, rank thresholds, or final balance.

The first-release F rules are being built separately from the older browser career.
The new Rust controller validates a five- or six-stage tree with two forks, tracks
ordinary defeat vs. a championship setback, and scores one four-driver round robin
with two qualifying places. A genuine unresolved tie is exposed, not silently
decided by driver ID. The vehicle ranking API uses caller-supplied thresholds:
no rank thresholds, parts prices, or UI integration are final in this revision.

### Parcours F et E hors ligne (prototype)

Après `sh scripts/build-web.sh` (Rust avec la cible `wasm32-unknown-unknown`, et Node), ouvrez `dist/Drag-Engine-F-Offline.html` dans le navigateur. Ce fichier ne demande pas de serveur. Le marché, les rangs, les deux montages de Civic, l'usure et les réparations aux puits utilisent des paramètres de test, pas des spécifications constructeur ni des valeurs d'équilibrage définitives. L’interface sépare piste, carte, championnats, garage et marché. Le prototype fournit une Civic EK illustrée avec deux jeux de roues, disques et étriers séparés, et peinture par panneau.

`node tests/f-wasm-smoke.mjs` vérifie la simulation et l'économie à partir du build. Avec Playwright et Chromium, `node tests/f-browser-smoke.cjs` vérifie le même fichier hors ligne; définir `CHROMIUM_PATH` si l'exécutable n'est pas installé via Playwright.

Après validation de F, l’arbre E s’ouvre sans réinitialiser le garage ni le tirage. Une voiture E conforme peut aussi s'inscrire directement au championnat E, sans passer par F. Les championnats et seuils de ce build servent à tester la transition, pas à définir l’équilibrage du jeu final. Le build démo s’arrête après validation du championnat E.

Le master du sprite est dans `art/civic-ek/`; les calques d’exécution et leurs pivots sont dans `web/civic-sprite/`. `node tests/f-sprite-qa.cjs` vérifie les deux montages et quatre angles de roue en Chromium. Avec `SPRITE_QA_DIR`, le script écrit les compositions PNG.

Le menu principal crée et charge plusieurs sauvegardes du navigateur. La difficulté des rivaux et les aides de départ et de rapports sont indépendantes et verrouillées par sauvegarde. Les paramètres et la progression sont conservés aux points de contrôle (actions hors course et résultats). En rouvrant une sauvegarde fermée en pleine course, la passe repart depuis son départ. Passer au menu durant la même session met la simulation en pause. Ce prototype ne propose pas encore les modes de méta-progression ni les classements.

La caméra suit la voiture du joueur à l'échelle de la piste. La mini-piste au-dessus conserve les deux positions sur les 402,336 m. Le feu de départ est placé dans le décor et ses trois ambres suivent l'horloge Rust. Les traces de gomme sont décoratives; il n'y a pas encore de phase de burnout jouable.

## F/E alpha builds

- The GitHub Pages workflow builds the current F/E game from Rust/Wasm and serves it at the Pages root.
- Windows downloads are attached to the alpha prerelease for a tested commit. Use the unsigned, no-install Windows x64 executable, or extract the small offline ZIP and open the HTML in Edge or Chrome.
- Saves are local to the edition, device, and browser profile. The offline HTML should stay in the same path; no save synchronization is provided.

The race strip opens from an accepted race on the map or a championship heat.
The seven-column map runs left to right, from one start to one optional rival, with the completed branch
highlighted. The end-of-run screen explains a loss and can immediately retry
the same seed in the same save slot. Audio defaults on after the first browser
interaction; Settings retains the master and engine/exhaust levels locally.
Use W or Up Arrow for full throttle, 0–9 for partial throttle, and E or Space to stage, launch, and shift up. Standard gamepads use A for the staging prompt, analog RT for throttle, RB for launch/upshift, and B for Back.

In the F/E game, the live throttle can free-rev the engine in neutral. W and
Up Arrow use full pedal; number keys or analog RT give partial throttle.
The optional garage two-step holds a chosen RPM in neutral under sufficient
throttle, then disengages as soon as first gear is selected. It never launches
for the driver. Actual powered movement before green trips a red light; stationary gear selection
and neutral revving do not. The timing beam starts the measured pass after green. Saved input logs
without a launch-model marker replay the original dynamics.

After a pass, the paper timing slip shows beam-to-beam splits, measured player
speed traps, and a separate green-to-finish time. Rival readouts are from the
existing rival model. Continue opens the fixed 2:3 reward cards when available;
highlight to compare real tuning effects and select the card to take it.
Block mode removes the selected card from the current offer and later offers
this run without replacing it in the current offer. The test deck retains its
existing draw odds and the camera and race dynamics are unchanged.

The default race display frames both analog dials inside the unbadged wheel.
Switch to the compact dash in Réglages → Affichage en course. The preference
is independent of the save and does not affect race physics or timing.

The optional auxiliary gauge uses a fitted-instrument bitmask from the
simulation (`de_f_instrument_mask`) and a numeric channel
(`de_f_instrument(channel)`): boost in psi (0), fuel as percent (1), or
coolant in °C (2). The stock fixtures expose none of these channels and draw
no placeholder gauge.

New runs use route model 2. The map still has seven columns: one start, five
race stages, and one optional rival. The opener has one race; later stages
draw one to four and connect through a seeded, sparse graph. Unlinked nodes
are never playable, every node remains reachable by some route, and the graph
is frozen after it opens. Saves without a route version retain the old
topology, including recorded race IDs; a new attempt opts into model 2.

### F/E reward and start rule versions

New runs use family-based reward cards. At most one tune, one tire setup and
one brake setup are active per vehicle; drafting another of the same family
replaces it. The comparison uses the mounted vehicle and a standardized dry
launch; it doesn't display forecast race times or pretend the normalized
couple/traction model is calibrated to OEM units. Brake values compare the
available cold and standardized hot effort, not guaranteed stop distances.

A seeded kit offer can be banked (up to two per run). It restores all five condition categories to 100% off track or between championship
heats, with no credit, pit-window or calendar cost. Completed results are not
rewound. Older saved single-component uses keep their original effect when replayed.

Existing saves replay their original reward model. A new run adopts the current
reward model. The launch rule is recorded separately: a newly staged pass
flags actual powered motion before green while permitting stationary revving
and stationary gear selection. Previously logged passes replay under the
original start rule.


### Garage and dyno

Overview shows the active car, workshop contract and condition. Vehicles switches
between owned configurations, Paint changes three independently saved panels, and
Maintenance holds installation, orders, and launch tuning. One workshop contract
is available before or between completed passes. A stranded player can take recovery
work only while short of the cost of missing replacement parts; waiting alone does
not refresh the contract.

Dyno uses the selected car and its current wear, tuning, gearing and exhaust.
Its third-gear wheel torque is derived from the race model and scaled using the
fixture mass and tire radius; the readings are game estimates, not OEM specs.
The rollers, driven axle and chassis respond in a fixed-step bench simulation.
The same engine/exhaust audio as the race plays from idle through the pull and
coast-down. Testing does not spend money, advance days, or wear parts.

Run `node tests/f-dyno-model.cjs` after building WASM for a deterministic bench
check, and `node tests/f-garage-dyno-browser.cjs` for the actual offline game flow.

### Panel paint

The Civic exposes eight independent paint choices: both bumpers, the fixed
shell, the door, the rocker, the front fender, the hood and the spoiler.
The panel paths in `web/civic-sprite/manifest.json` follow the shut lines in
the approved body sprite; `paint-mask.png` excludes unpainted materials.
Preview, garage, dyno, map and race use the same compositor and palette.
Hover/focus highlights a panel without editing the save.

Existing three-zone saves inherit their three colors on the corresponding
panels. The first actual edit writes a separate versioned `panelPaint`
palette for each trim; a compatible legacy palette is also retained.
Paint does not change the race event log, timing, rank or vehicle performance.

Run `node tests/f-paint-saves.cjs` for save compatibility, and
`node tests/f-panel-paint-art.cjs` after building the offline HTML for
pixel-level separation checks.

### Workshop diagnosis and race suspension

The Overview reports observed symptoms rather than a replacement shopping
list. Diagnostic checks take 1/8 day for tires or engine response and 2/8
day for the static torque-transfer check. They require no run credits, do
not repair anything, and cannot be repeated until the record is stale.
An abnormal engine-response check is only a clue. A positive isolated
clutch check identifies the failing component; the player still chooses
whether to order or install a replacement. Results and confirmed condition
readouts are vehicle-specific and refreshed after wear or relevant service.
The saved event log replays diagnostic time and results.
OBD tools and expertise-driven automation remain outside this first slice.

Race chassis pitch and heave are presentation only: acceleration, release
and runout braking move the sprung body over the planted wheel centers.
The dashboard, camera and scored race dynamics are unchanged; reduced
motion turns the body animation off. The dyno keeps its existing suspension
behavior.

### Playtest alpha: tires and brakes

The three tire compounds trade longitudinal grip against wear; the three brake sets trade cold bite, heat fade, cooling and wear. These are gameplay models, not OEM ratings. New/used parts appear on the seeded rotating shelf and bought listings are consumed. Only the installed variant can be reordered, by standard or express delivery. Compatible tires can be fitted in the championship pit window; brakes require the workshop. Swapping returns the previously mounted part with its condition intact. Each car has independent fitted IDs and wear.

Official drag timing ends at the finish beam. The visible runoff uses the pre-wear tire/brake snapshot, with tire adhesion, wear, brake force, heat and fade limits. Brake wear is estimated from stopping energy (trap speed squared, with nominal wear quoted at 162 km/h); a no-launch foul has no full-stop brake wear. This is not a calibrated thermal or stopping-distance prediction. Existing alpha v1/v2 slots are left untouched but are not playable in this build. Start a fresh v3 run.

### Alpha runoff and brake cooling

The quarter-mile ET and trap are sealed at the finish beam. The board 198 m later is a driving target, not the end of the strip. The F venue has 400 m of runoff pavement (600 m in E; 800 m reserved for later tiers). Missing the board on pavement has no damage penalty. Entering the gravel bed imposes rolling resistance and reduces brake traction. Tire and chassis damage scale with entry energy, not with a fail flag. The workshop can repair observed chassis damage; the rescue kit also restores condition without cooling brakes.

The deterministic Rust model applies thermal fade, fluid-related pedal loss and wear from braking work/heat exposure once, then supplies the browser trajectory. Rotor/fluid numbers are normalized game indices, not measured degrees or a full per-pad/ABS model; tires operate below modeled lock on pavement, so this slice does not invent flat spots. Each car carries its heat. The ordinary event uses a calendar day but returns to the garage just after the stop; explicit wait/day, jobs and service cool the parked cars, while championship pit intervals apply shorter cooling once. Waiting does not restore worn components. v1–v3 save slots remain untouched and are rejected by the v4 alpha.

### Repeatable race trees (alpha v5)

Winning an optional tree rival grants its reward and automatically generates a new seeded route at the same rank. The timing slip remains visible and its Continue button opens the fresh map. Cash, calendar, car condition, inventory, installed parts, draft limits, championship medals and accumulated reputation remain intact; the next shortcut requires additional reputation earned since the route was generated. A completed route remains frozen until the rival is beaten. Rank promotion remains a separate championship action. Losses still end the run. New saves are required because the deterministic progression rules changed.

Some seeded trees contain an optional challenge branch (alpha tuning: a one-in-three generation roll where an eligible alternative exists). Every incoming route has a non-challenge choice. The opponent targets an 8% shorter ET; a win grants 25 run credits and the normal card offer. Losing retains the ordinary run-loss rule. No permanent currency is minted until the meta-progression economy exists.

### Rank selection (alpha v6)

Auto is the default, with a seeded 70% chance of the highest supported unlocked rank after a rival victory. Only previously unlocked lower ranks may be chosen manually; highest and locked ranks are rejected by the core. Selecting Auto again leaves the current tree unchanged until the next rival victory. Each unlocked rank retains its own fixed tree, completed path and reputation; garage and run resources are shared. New alpha saves are required because previous ranked-map replay actions can contradict this rule.

### M46 experimental chassis parts
The same workshop gate enables suspension kits and separate four-wheel rim sets.
All currently compatible wheels retain the 15×6 fitment; the incompatible other
diameter is rejected before ordering. Rim mass and polar inertia enter the existing
four-contact model; they do not change the engine torque curve. Adjustable suspension
kits currently expose three guided setups with paid or expertise-gated DIY adjustment;
the lumped pitch response and CG height affect transient axle load, and camber affects
longitudinal contact. This is a first chassis slice, not independent corner geometry or
a validated OEM suspension model. Stock simulation is unchanged. Individual damper/
ride-height sliders, suspension fatigue and alternate tire/brake fitments are later work.

Reproducible: `cargo run --release --example chassis_probe` and
`BALANCE_CHASSIS_PARTS=drag BALANCE_WORKSHOP_MODES=1,2 cargo run --release --example balance_campaign -- --workshop 2 33100 14,15,23`.
These are synthetic alpha profiles and prices; the balance CSV reports actual purchases,
labor, days, outcomes and ledger checks, not guaranteed wins.

### M50 experimental ECU tuning

With workshop, bottom-end and valvetrain features enabled, activate ECU
tuning in Inventory. The original controller supports paid garage presets;
mechanical expertise unlocks the same presets as DIY work. A compatible
programmable controller exposes a journaled draft for limiter, timing,
mixture and turbo boost (only with electronically adjustable turbo hardware).
The workshop shows cost/time, and expertise or a paid diagnostic exposes
potential RPM, combustion and fuel-delivery risks. A warning does not forbid
a deliberately risky tune. Race and dyno use the same absolute-RPM torque and
fuel model; the limiter cannot strengthen the engine or change gear ratios.
The model uses synthetic gameplay calibration steps rather than actual maps.
The experimental opt-in keeps prior save replay rules intact.

### Experimental front half-shaft assemblies

With workshop enabled, the cardan option adds four compatible FWD CV axle
pairs (stock, street, sport and drag) in the differential category. Torque
ratings are per side — not ring-gear torque or engine horsepower. The actual
signed torque delivered by the differential and accelerating wheel inertia
drives wear/overload. The stronger assemblies do not add torque or grip. A
failed pair interrupts a pass and prevents another start until replaced;
replacement cost, delivery, labor, vehicle identity and wear are independent
of the gearbox/differential. Full restoration repairs the fitted pair as
well, without changing its identity. These are synthetic game ratings; RWD
prop shafts and AWD transfer cases require the corresponding axle topology.
The opt-in (journaled action 70) preserves existing replay and balance.
Use `cargo run --release --example shaft_probe` and
`BALANCE_SHAFTS=drag BALANCE_WORKSHOP_MODES=1,2 cargo run --release --example balance_campaign -- --workshop 2 36400 14,23`.

### Experimental differential preparation
Enable the advanced differential alpha gate after the CV-axle gate. Existing open, helical, and plated models remain unchanged. Adjustable plated LSD uses three guided torque-bias/preload settings (1.35:1 / 15 Nm; 2.5:1 / 70 Nm; 6:1 / 240 Nm); actual coupling is bounded by the wheel contact solver rather than a horsepower multiplier. A bought drag spool locks both driven angular speeds. An existing healthy open standard or long-pont differential can be welded in the garage for 12 credits and six ticks, or DIY with seven expertise, four credits of consumables and nine ticks. It keeps its ID, condition, ring gear rating (5,000 / 6,500 Nm) and gearing; it is not purchasable as a new product, and it can be removed/sold independently later. A purchased spool is a distinct 12,000 Nm synthetic reference. The solid-lock constraint remains active under braking. Cornering dynamics are not simulated in the current straight-line FWD topology. Equal-speed dyno output retains only the installed gearing, losses, and hardware capacity; a higher locking setting cannot create horsepower. Run the matched `differential_probe` and `BALANCE_DIFFERENTIAL=weld|adjustable|spool|stock` actual workshop cohorts.

### RWD/AWD engineering foundation
The existing career still offers only the Civic FWD five-speed manual. No additional car is falsely labelled with the Civic sprite. `driveline::{CIVIC,RWD_REFERENCE,AWD_REFERENCE}` defines explicit platform and transmission-family compatibility; RWD and AWD are reproducible non-market engineering fixtures. The calibrated FWD path is unchanged. RWD/AWD use four individually integrated rotational tire contacts, front and rear load transfer, independent driven-axle torque limits and actual wheel angular positions. A transfer case has its own input-side torque/health/thermal capacity, mechanical/open/solid-lock or electronically controlled coupling, and a bounded adjustable base torque share only on compatible hardware. Solid center/axle constraints persist into runoff braking. Center torque is measured before the final drives, not erroneously at the multiplied wheel torque. AWD dyno losses include the fitted transfer case, never an invented horsepower bonus. This foundation is not yet a market vehicle, part catalogue, or completed automatic/DCT/CVT simulation. Run `cargo test --lib driveline` and `cargo run --release --example driveline_probe`.

### Automatic converter engineering milestone
The RWD automatic reference is a physical test platform, not a new career purchase. A conventional automatic now has separate engine/pump and turbine speeds, a hydrodynamic torque-ratio curve bounded by power conservation, temperature-dependent input capacity, lockup clutch and independent internal shift-clutch capacity/thermal damage. The converter does not create torque at speed ratio one, nor does its stall multiplication appear as free horsepower on the steady dyno. The TCU controls torque reduction, hydraulic clutch pressure, shift duration, and lockup; user shift assistance is a separate toggle and a manually requested shift still works. Prototype stock/street/drag converters, clutch-pack reinforcement and programmable controller have separate compatible part identities and fitting quotes, not listings on the manual Civic. Run `cargo test --lib powertrain_transmission` and `cargo run --release --example converter_probe`. DCT and CVT remain distinct families to implement, not renamed automatic or manual fixtures.

### DCT, CVT and sequential engineering milestones
Six-speed DCT engineering runs use two independently capacity-limited friction paths at different selected gear ratios during a physical overlap; they share engine/wheel angular momenta rather than applying an artificial acceleration bonus. Each clutch has its own torque, heat and wear counters, and TCU torque reduction/shift duration is independent from driver shift assistance. CVT engineering runs retain one continuous drive range: a separate launch clutch drives the primary pulley shaft, and the belt/chain coupling has finite clamp torque, thermal and mechanical durability. Pulley ratio evolves continuously within the fitted range and slew rate; a manual Shift command cannot manufacture fake discrete gears. Stock/street/drag DCT clutch kits and CVT variators have independent compatible prototypes, purchase and fitting quotes. Programmable TCU changes permitted control parameters, not pulley geometry or underlying torque rating. The sequential fixture uses a real predefined gear train and reduced shift cut. These remain engineering platforms until compatible career vehicles/sprites and market integration exist. Run `cargo test --lib powertrain_transmission` and `cargo run --release --example transmission_family_probe`.

### Rear prop shaft and independent transfer components
The longitudinal rear prop shaft now has independent pre-final-drive torque rating, condition and fatigue, separate from post-final-drive wheel halfshafts. Stock/street/sport/drag units have different masses and polar inertia. Their reflected inertia acts only on common rear rotation, using the coupled rear inertia matrix, including runoff; opposing left/right differential impulses do not rotate the prop shaft. Engineering transfer-case choices include mechanical, solid lock, automatic electronic coupling and electronically adjustable torque share. Three independent gearbox-strengthening prototypes raise gearcase torque capacity without replacing a compatible converter, clutch kit, variator or ratios. All specialist prototypes have distinct IDs 156–179 and material/fitting/time/skill quotes, and compatibility excludes the current manual Civic where applicable. No fictitious purchasable new vehicles are shown. Run `cargo run --release --example prop_shaft_probe`; CI `transmission-engineering` runs all family/prop/control physical regression probes.

### Rear-launch wheelie-bar engineering fixture
Optional rear-contact-pivot model, off by default in legacy/production cars.
Actual forward acceleration and gravitational restoring moment determine pitch;
normal load goes to zero at the lifted front axle. Adjustable bar clearance and
installed length determine first ground contact geometrically. A constrained
bar reaction removes rear-tire normal support (thus can reduce launch grip)
rather than adding traction. The model integrates inelastic angular contact,
including front-wheel landing during four-contact runoff, without simulating
vertical heave or rollover. A pass beyond its 90-degree planar domain fails
instead of continuing with an invalid time. Synthetic probe only until RWD/AWD
career chassis, fitment and renderable parts are available. Existing FWD and
disabled fixture behavior remain exact.

### Experimental chassis and competition equipment (chassis preview)
The optional journaled chassis gate adds independent installed interior, fuel tank, cage,
seat, harness, lightweight panels, parachute and wing groups. The factory fixture
includes 30 L of gasoline; mass and front-axle/vertical moments use the current
fuel quantity, tank location and the signed component masses. Gasoline consumption
uses a simplified 0.32 kg/kWh BSFC + idle term from actual racing crank output; existing
injector/pump flow continues to set combustion delivery, so refueling does not create
a torque bonus. The 45/20/12 L tanks and rear-mounted cell are synthetic gameplay
fixtures, not real vehicle fit or certification specifications. Refuel 5 L at a time.
Changing tanks clips the retained fuel to the smaller tank capacity, rather than filling
a free tank. Fuel and components remain per-car.
The game's series tech check, not an actual sanctioning organization's rule: B onward
requires race cage/seat/harness, A onward also the competition cell and S/final also
a braking parachute. The rules are visible before registration. Only after the timing
beam does the chute progressively inflate; its aerodynamic force is speed-squared,
and the layered runoff sprite shows the same deployment fraction. Cage construction
adds mass and improves resistance to chassis damage on runoff, without adding power.
Lightweight composite panel art uses the existing paint mask and a separate authored
vector wing follows the sprung body. Detailed wing downforce is deliberately deferred.
RWD wheelie bars remain gated until rear driven topology and actual wheelie contact
exist. Old journals without chassis activation retain previous mass/race behavior.

### Individual suspension tune and dimensioned wheel/brake fitment preview
On adjustable coilovers and chassis activation, each of camber, effective
spring rate, ride height, compression damping, rebound damping and preload has
three bounded player-selectable values. The modal shows the complete paid or
expert DIY job, keeps controls independent and journals the value actually
applied. Guided presets remain available. Compression/rebound affect the
directional lumped pitch response separately; preload changes static spring-set
height, not a fictional spring-rate or grip bonus. The model is longitudinal,
not a full adjustable four-corner alignment simulator.
Wheel fitment specifies real bead diameter, section width, aspect, allowed rim
width, barrel clearance and hub bolt pattern. Existing stock wheels retain
195/55 R15 and a 0.285-m effective radius; 205/50 R16 sport and 225/50 R15
drag introduce measured fixture radius/mass/inertia changes. The 300-mm front
brake conversion requires the matching pad, rotor and caliper profiles and
adequate 16-inch barrel clearance. A compatible tire/rim pair or brake trio can
be installed in one paid/DIY reservation while their part IDs and resale remain
independent. Mismatched individual installation is rejected without a charge;
kits deliver the separate parts. Rotor torque radius, heat capacity and
caliper clamp feed the physical shutdown, not acceleration or free engine power.
