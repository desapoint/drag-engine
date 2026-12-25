# Transmission catalogue and vehicle integration status (M65)

## Current career car
The current career has two slots that use the existing Civic EK fixture. Both
share one manual/front-drive fitment family. Legacy journals intentionally
retain the historical six ratio indices in the race solver: these are game
fixture ratios, not a verified OEM Honda five-speed gearset. A true
vehicle-specific five-speed needs a versioned new-save baseline and balance
revalidation; do not silently replace the existing ratios.

Current compatible whole boxes: stock (600 Nm), reinforced with stock ratios
(1050 Nm), close-ratio (950 Nm), drag (1800 Nm). The existing market carries
these with paid orders and installation; a separate final-drive choice uses
stock, helical, plated, short, long, adjustable LSD, spool or welded conversion.
The ratio recommendation is advisory, comparing the actual packaged ratios;
the catalogue displays fifth-gear limiter speed for the selected final drive,
not achievable terminal speed or an invented individual gear.

M65 adds a 42-credit internal-strengthening material package, plus 12-credit
professional installation (10 ticks) or DIY (15 ticks, mechanical expertise
10). Existing stock, close and reinforced manual boxes can be strengthened
to the same 1800 Nm nominal input rating as the existing drag box. The
physical gearbox's identity, installed gear train, efficiency, shift delay,
condition and final drive are retained; no automatic repair or horsepower
bonus. Duplicate and incompatible conversions are refused; converted boxes
are preserved on removal/reinstallation and cannot be directly ordered.
The derived references 210–212 are produced only by that paid workshop
operation (81–82), with journal replay and per-vehicle downtime.

## Future vehicle release requirements
M61–M64 establish actual RWD/AWD two-axle, converter, DCT, CVT, sequential,
transfer case and rear prop shaft simulation and independent engineering
catalogue quotes. These are tested synthetic physical configurations; none
is falsely advertised as a compatible Civic upgrade.

To make a specific new-car family genuinely purchasable and playable:
1. Add specific model/platform records with real engine/gearbox mount,
   drive topology, ratio count/range, differential placement, shaft lengths,
   wheel/tire/brake geometry, mass/inertia and default parts. Bind those data
   to each acquired vehicle, not to the current boolean modified-Civic slot.
2. Replace the current two Civic loadouts and static STOCK build path with
   per-vehicle fleet inventory/matching and a versioned journal purchase /
   switch identity. Preserve legacy replay and default Civic physical values.
3. Add suitable sprite layers and rig per model; render actual driven wheels,
   ratios, shift controls and dyno hardware. Retain separate assistant/manual
   shift settings; CVT must not expose artificial gears.
4. Convert engineering IDs 156–179 into persistent vehicle-scoped orderable
   parts and services (converter, gear clutch packs, TCU, CVT variator,
   ratio packages/strengthening, transfer case, prop shaft), with explicit
   platform fitment, separate inventory IDs, condition and temperature,
   order/express/delivery costs, workshop timing/expertise, tuning and UI.
   Add realistic family-specific default items, not universally compatible
   parts, and reserve absent families as absent so a Civic cannot order them.
5. Bind race/dyno/maintenance/repair/diagnosis, save replay and balance
   metrics to each vehicle's actual fitted parts. Validate automatic,
   DCT, CVT, sequential, RWD and AWD controls and purchases in packaged
   game with matched-seed careers and high-torque/full-chain checks.

## M68 model catalogue foundation (not yet listed in the game)
The next vehicle integration begins with a stable `ModelId` and data-driven
catalogue in `src/vehicle_platform.rs`. The six new original game fixtures
cover rear-drive 5MT and 5AT, AWD 6MT, front-drive DCT and CVT, and rear-drive
sequential. Each has a distinct body/fitment key, mount and gearcase, mass,
weight distribution, wheel geometry, tank, price and exact geared ratios
(or continuous CVT pulley range). The Civic legacy fixture is unchanged.
The numbers are initial synthetic game values, not measured production-car
specifications. The catalogue exposes model-qualified specialist part
compatibility and retains per-vehicle transmission, axle, prop-shaft and
transfer-case condition and thermal state. Installing a new specialist part
does not repair unrelated hardware or change final-drive geometry.

Headless test: `cargo test --lib vehicle_platform -- --nocapture` exercises
each new factory model on three matched seeds with manual and assisted
shifting, and verifies torque reaches only the driven axles and CVT remains
continuous. It also checks exact ratios, hardware bounds, incompatible
part rejection and independent wear. This is a foundation, not a claim that
these models can be bought in the career today. The next increment must
bind the models to the actual journaled fleet, use per-model inventory
fitment instead of Civic-only parts, add real service/delivery/repair and
pricing, then connect their individual artwork, audio, race, dyno and UI.
Keep the original Civic/save path unchanged while adding these new paths.

The core fleet now uses unique instance IDs and the existing Garage wallet for
paid acquisitions and event-gated switching. These methods are not yet exposed
through the career journal or UI; their direct regression tests verify atomic
insufficient-credit rejection and independent state even for duplicate models.

The model-qualified specialist workshop now uses the existing wallet and
calendar quotes for deliveries and fitting. Each part gets an independent
serial ID, preserves its own state when removed, and cannot be fitted to a
different model merely because its product category matches. Professional
work belongs to the selected vehicle's stable ID and allows another car to
race; DIY requires expertise and blocks racing until the service is complete.
The core ownership/workshop path is tested but not yet wired to the career
screen or serialized action journal. Reinforcement services, generic
model-specific engine/chassis parts and asset integration remain next.

M70 extends each acquired platform's physical condition. Real completed passes
now record fuel consumption, static mass/axle moment, temperature, manual
clutch condition, tire condition/temperature, six separate brake condition
values, axle brake heat, and the existing specialist drivetrain wear. The
runoff uses the actual four-wheel shutdown solver and measured race slip;
fuel purchase uses the shared wallet and calendar. Repair resets condition
and thermal state without replacing hardware or adding fuel. All six
platforms are regression-tested over 36 actual passes including wear,
shutdown and restoration, with incompatible model results rejected.
This remains an isolated simulation/fleet path until the career action
journal, full model-qualified engine/chassis components and visuals are wired.
