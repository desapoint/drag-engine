# First everyday-roster tranche (M86)
Nine new factory-market trims; **not yet the complete roster**, and not yet economically balanced. Stable IDs 1–7 and all six opening trims remain unchanged. IDs 8–16 are distinct trim identities grouped under Mazda3 BP and Kia Forte BD. No artwork added; existing placeholder rendering uses model name.

## Verified source data
- [2025 Mazda3 Canada sedan](https://prod.mazda.ca/globalassets/mazda-canada/en/pdf/brochures/vehicles/mazda3/2025-mazda-mazda3-specs-en.pdf) and [2025 Mazda3 Sport Canada](https://www.mazda.ca/globalassets/mazda-canada/en/pdf/brochures/vehicles/mazda3-sport/2025-mazda-mazda3-sport-specs-en.pdf): trim availability, drivetrain, 6AT/6MT, engine displacement, peak torque and power, curb mass, 2725 mm wheelbase, tire and brake sizes, tank volume. Regular fuel torque/power figures used for turbo (227 hp / 310 lb-ft), not premium figures.
- [2019 Mazda3 US manufacturer technical deck](https://news.mazdausa.com/download/2019-Mazda-3-Vehicle-Spec-Deck-3.pdf): representative same-generation 6AT/6MT and final-drive ratios, **assumed carry-over**, not asserted exact MY2025 gearbox spec. Turbo-specific gear ratio differences may remain.
- [2024 Forte Canadian brochure](https://www.kia.ca/content/dam/marketing/content/vehicles/brochures/2024/forte/MY24_Forte_ENG.pdf): LX, EX, GT-Line 2.0 MPI IVT, engine anchors, FWD, 53 L, wheel sizes. GT-Line is not turbo.
- [2024 Kia America Forte technical data](https://www.kiamedia.com/us/en/models/forte/2024/specifications) supplies IVT continuous ratio range (0.385–2.680) and final drive (4.892), tire dimensions, wheel widths, engine displacement, curb mass range (1256–1319 kg), and brake dimensions. [2022 same-generation source](https://www.kiamedia.com/us/en/media/specifications/20027/2022-kia-forte-specifications) gives 106.3-inch wheelbase. Canadian individual curb masses are estimated within manufacturer's US range.

## Calibration rather than OEM facts
OEM anchors are interpolated into a continuous approximate torque curve; no dynamometer trace claimed. Existing drivetrain losses, boosts, coupling, wear, fuel consumption and heat still act. Boost pressure, redline, rolling inertia, tire grip, CG, axle split, torque capacities, prices and trim-specific Forte mass are initial game fixtures; tire radius is computed from nominal dimensions (not measured loaded radius), wheel bolt data/rim widths provisional where not specified in Canadian brochure. Mazda AWD uses front-biased electronically controlled coupling, not proprietary OEM controller code. Kia IVT presently uses the continuous-ratio solver (not physical reproduction of its separate torque-converter launch); no fake 7/8 stepped gears. No simulated premium-fuel mode added.

The existing staged career gates apply: all non-turbo daily trims are class 2, Mazda turbo trims class 3. Existing prize distribution stays unchanged while data is reviewed. No new starter trims yet. The M86 tranche originally left Forte GT Limited pending; M87 adds its genuine seven-speed gearbox below. Future work still includes the Forte5 GT, more trims/families and wider market/fleet economy. Do not substitute a six-speed DCT for the real seven-speed car, or call the resulting roster balanced.

## M87 seven-speed extension
Forte GT Limited becomes stable trim ID 17, using the Canadian brochure's 1.6 turbo (201 hp, 195 lb-ft from 1500–4500 RPM), dry seven-speed DCT, FWD and 18-inch wheel. The official [2024 Kia US technical table](https://www.kiamedia.com/us/en/models/forte/2024/specifications) records internal ratios 3.643, 2.174, 1.826, 1.024, 0.809, 0.854, 0.717 and two separate final reductions (4.643 on gears 1/2/4/5 and 3.611 on gears 3/6/7). Both paths enter the physical effective ratios, so sixth is taller despite its higher internal ratio. The source model's specific curb mass, drag grip, front rotor diameter, boost pressure and capacities remain game estimates. It is a class-3 factory market purchase, not an initial starter. The previous six-speed model and old journals retain their original ratios. The exact seven-ratio path is only used for the new FWD DCT. Touch swipes use the platform's real maximum gear; DCT and other nonmanual gearboxes use a separate simple upper paddle while retaining the approved H gate for manuals. No new car sprite or false 7-slot gate.

## Wave 2 — modern Honda, Nissan, and previous-generation Toyota

Append-only IDs 18–25: Canadian 2024 Honda Civic FE sedan LX-B, EX, Sport,
Touring and Si, Canadian 2024 Nissan Sentra B18 SV and SR (CVT), Canadian
2019 Toyota Corolla E170 SE **Upgrade** CVT (rear discs, not base SE).
All remain factory market cars; classes and credit costs are preliminary
game design, not MSRP. Rectangle placeholder art is unchanged.

Primary references:

- [Honda Canada 2024 Civic sedan specs](https://hondanews.ca/en-CA/hci-automobiles/releases/release-1128768177ab00a73471b1938c154799-2024-honda-civic-sedan-specifications)
  for Canadian trim engines, tires, mass, wheelbase, tank.
- [Honda US 2024 Civic sedan specs](https://hondanews.com/en-US/releases/release-5003aaa39c009393f5d06d620f091c7d-2024-honda-civic-sedan-specifications-features)
  for matching 2.0 and 1.5T powertrain ranges, final drives, engine speed,
  front/rear disc dimensions and representative axle weight distribution.
  Canadian EX keeps the naturally aspirated engine, **not** US EX turbo.
- [Honda Canada Civic Si specs](https://hondanews.ca/en-CA/releases/release-1128768177ab00a73471b1938c15637f-2024-civic-si-specifications)
  and [Honda US Si specs](https://hondanews.com/en-US/releases/release-5003aaa39c009393f5d06d620f0936fc-2024-honda-civic-si-specifications-features)
  for 200 hp, 192 lb-ft torque plateau, ratios, final drive, helical LSD,
  dimensions and curb weight. LSD bias 2.5 and boost 18 psi are game estimates;
  estimated turbo packages for these two new models raise stock pressure by
  2 or 5 psi rather than using a lower-than-stock generic value.
- [Nissan Canada 2024 Sentra specifications](https://canada.nissannews.com/en-CA/releases/2024-nissan-sentra-specifications)
  for 149 hp/146 lb-ft, CVT ratios, tires, mass, brakes and capacities.
  Sentra S has rear drums; omit it until supported. Canadian SR 6MT is real
  but official gearset numbers have not been established in this tranche.
- [Toyota Canada 2019 Corolla CVT](https://media.toyota.ca/content/dam/media-toyota/general/unassigned/20145/2019_Toyota_Corolla__CVT_Transmission.pdf)
  for SE base specifications and Upgrade package 17-inch tires/rear discs.
  [Toyota US same-generation launch](https://pressroom.toyota.com/toyota-reveals-next-generation-corolla-june6/)
  provides CVTi-S pulley range and final drive and same-generation brake
  dimensions. SE Upgrade mass estimated 1315 kg (10 kg above base).
  Newer K120 launch-gear CVT requires actual launch-gear support; not faked.

CG height, grip/inertia, component torque capacities, pricing, Toyota boost
zero/redline and estimated physical tuning values are game calibrations, not
unpublished manufacturer measurements. Torque curves use published anchors,
not an assertion of measured OEM dyno traces. Stock replacement restores
model-specific CVT ranges; upgrades preserve model final drive. No parts
interchange based only on a marketing name.

## Wave 3 — Hyundai's actual IVT/DCT and Honda midsize sedans

IDs 26–33: Canada MY2024 Elantra Essential, Preferred, Luxury and
N Line Ultimate; MY2018 Accord LX 6MT, Sport 1.5T 6MT, Sport 2.0T 6MT;
MY2024 Accord EX CVT. Distinct physical model keys and cost/fitment remain
model-scoped. No artwork or opening-budget/prize changes.

- [Hyundai Canada 2024 Elantra Product Guide](https://tadvantagealpha-com.cdn-convertus.com/uploads/sites/66/2023/12/2024-Elantra.pdf)
  (manufacturer document mirrored on dealer CDN, pp. 59–62, 78): trim tires,
  brakes, displacement, factory CVT range and final drive, N Line actual
  7DCT internal gears and two final drives, fuel capacity, wheelbase, curb
  mass range. [Canadian brochure](https://www.hyundaicanada.com/-/media/hyundai/showroom/2024/elantra/product_card/2024-hyundai-elantra-product-card-fr.pdf)
  confirms 201 hp/195 lb-ft N Line. Peak RPM and plateau on N Line are
  estimates because the product guide marks them TBC; its exact gearbox
  is confirmed independently of the Forte, and physical fit is kept separate.
  Est. individual 2.0 trim masses within 1275–1340 kg; N Line mass 1370 kg.
- [Honda Canada 2018 Accord sedan](https://hondanews.ca/en-CA/releases/release-2345ddb00a38db39e5a4a49e2a0218a5-2018-accord-sedan-specifications)
  provides Canadian manual trim availability, weights, tank, engine output.
  [Honda US 2018 powertrain](https://hondanews.com/en-US/releases/2018-honda-accord-press-kit-powertrain)
  provides published six-speed ratios, final drive; [full US press kit](https://hondanews.com/en-US/releases/2018-honda-accord-press-kit-overview)
  provides redline, 20.2/20.8 psi factory pressure, brake dimensions.
- [Honda Canada 2024 Accord](https://hondanews.ca/en-CA/releases/release-1128768177ab00a73471b1938c1511b3-2024-honda-accord-specifications)
  and [Honda US 2024 Accord](https://hondanews.com/en-US/honda-automobiles/releases/2024-honda-accord-specifications-features)
  for EX mass, crank output, CVT range/final drive, redline and brakes.
  2024 EX boost 18 psi is an estimate, not a published value.

All non-OEM-calibrated values (grip, wheel inertia, CG, exact part torque
ratings, costs, boost and engine speeds where unavailable) remain game
parameters. Old 18-psi cap now remains for unmapped and ordinary engines,
but high-boost mapped factory models get bounded additional headroom to
match their published baseline and avoid silently clipping card/ECU changes.
No automatic 10AT, 8DCT, hybrid electric e-CVT, or launch-gear Toyota CVT
is being mislabeled as a currently supported transmission. Hyundai Elantra N
6MT requires confirmation of its true effective gearset and paired final
drives; 8DCT still needs eight-speed support.

## Wave 4 — Volkswagen, Ford Focus and Mazda6

IDs 34–42: 2019 Canadian VW Jetta Comfortline and Golf Comfortline 6MT,
Golf GTI Rabbit 6MT and Golf R AWD 6MT; MY2016 US Ford Focus SE Sport
package hatch 5MT, Titanium hatch 6DCT; MY2018 US Mazda6 Sport 6MT,
Touring 6AT and Grand Touring 2.5T 6AT. This adds four new vehicle
families, not nine new independent families. GTI and R belong to Golf Mk7.

- [VW US technical sheets: Jetta](https://newspress-vwusamedia.s3.amazonaws.com/documents%2Foriginal%2F8191-2019JettaTechnicalSpecifications.pdf),
  [Golf](https://s3-us-west-2.amazonaws.com/hoyvolkswagen/2019Models/2019golf/golf/2019_Golf_Technical_Specifications--9069.pdf),
  [GTI](https://newspress-vwusamedia.s3.amazonaws.com/documents%2Foriginal%2F8726-2019GolfGTITechnicalSpecifications.pdf),
  [R](https://newspress-vwusamedia.s3.amazonaws.com/documents%2Foriginal%2F8730-2019GolfRTechnicalSpecifications.pdf)
  establish crank ratings, gearbox ratios, final reductions, geometry, base
  masses, tire sizes. [Canadian Golf](https://www.vw.ca/idhub/content/dam/onehub_pkw/importers/ca/fr_2020/showroom/golf/Guide_dachat_Golf2019.pdf),
  [Jetta](https://www.volkswagen.de/idhub/content/dam/onehub_pkw/importers/ca/2020/showroom/jetta/BuyersGuide_2019_Jetta.pdf),
  [GTI](https://www.vw.ca/idhub/content/dam/onehub_pkw/importers/ca/2020/showroom/gti/BuyersGuide_2019_GolfGTI.pdf)
  establish selected Canadian trims, rims, rear discs, GTI 340/310 mm brakes
  and stock front differential lock. Jetta Canadian guide lists an impossible
  381-mm front disc for its 16-inch rim; use consistent US OEM 11.5-in.
  Exact GTI/R manual final-drive groups (gears 1–4 and 5–6) follow the
  [VW 02Q gearbox workshop manual](https://passatworld.ru/othr/b7/mt02q.pdf).
  Preserve a genuine six-speed limit, with exact separate final reductions.
  VW published GTI/R stock hp ratings are based on premium fuel, so current
  generic fuel simulation cannot yet model octane-driven derate. Boost,
  redlines, plateau lengths, grip, axle weights and VAQ bias are estimates,
  not manufacturer measurements. Golf R center is electronically
  coupled AWD; actual Haldex control map is not claimed.
- [Ford 2016 Focus technical data](https://media.ford.com/content/dam/fordmedia/North%20America/US/product/2016/focus/2016-Ford-Focus-Tech-Specs-FINAL.pdf)
  and [Ford 2016 brochure](https://cdn.dealereprocess.org/cdn/brochures/ford/2016-focus.pdf)
  establish the 2.0L power, 5MT and PowerShift DCT gearing, selected Sport
  package and Titanium rear discs, dimensions and capacities. Curb base
  mass for Sport package remains estimated around Ford's hatch manual mass.
  Rear-drum S and base SE excluded; Sport Package is explicitly four-disc.
- [Mazda US 2018 Mazda6 press kit](https://news.mazdausa.com/download/2018-Mazda6-Press-Kit_Version-3.pdf)
  establishes 187 hp NA, 227 hp turbo on regular fuel, three confirmed
  six-speed gearsets, dimensions, mass, tire/brake geometry and rated RPM.

Unmodeled transmissions remain unimplemented: Golf/Jetta eight-speed
converter automatics, GTI/R DSG until correct 7-speed final-shaft mapping,
Ford Focus ST dual-final manual until complete second-final data is found.
The exact six-speed extension leaves legacy and seven-speed validation intact.

## Model-linked acoustic foundation

Native and browser runtime now construct the same Rust DSP from the active
model ID and exhaust variant; switching cars is no longer silently routed
to Civic sound, even if the exhaust selector is unchanged. The legacy
Civic and placeholder IDs 1–7 remain precisely the old renderer, verified
sample-for-sample. All actual source-backed production trims currently
have inline-four engine data. Their true displacement, cylinder cadence
and physical cylinder order determine pulse generation; header/collector
lengths and downstream line length are transparent game estimates based
on architecture, displacement, turbo and wheelbase, not claims of measured
OEM exhaust traces. Induction sound follows real pressure data and does
not make turbo noise without requested pressure.

The profile contract validates explicit number of cylinders, physical
firing order, balanced bank routing, positive path lengths and displacement.
It supports inline four, flat/boxer four, even-fire V6 and cross-plane V8
pulse counts in deterministic tests. New non-I4 models still need their
individual OEM engine geometry, crank output maps, firing order, bank
routing and fitment data (no fictitious I4 substitution). The engine core
remains a lumped torque-envelope model rather than measured cylinder
pressure/crank torsional dynamics. More advanced model-specific exhaust
dimensions and crank inertias are separate calibration inputs.

### M92: actual RWD sport models and boxer/AWD architecture (wave 5)
Eleven additional factory trims (46 named trims total, excluding legacy fixtures):
- Mazda MX-5 ND, 2019 Sport 6MT, Club 6MT and RF Grand Touring 6AT, US [OEM specifications](https://news.mazdausa.com/download/2019-Mazda-MX-5-Spec-Deck.pdf). Actual short internal 6MT ratios / long 2.866 final drive, not an invented seventh or a normalized/clamped first ratio; Club manual has torque-sensing LSD and Sport/RF AT use an open differential. Curb for Club estimated within the range; combined rotating inertia estimates reflect the [low-inertia flywheel](https://news.mazdausa.com/download/2019-Mazda-MX-5-Press-Kit_Version-21.pdf).
- Subaru BRZ tS 2024 (US [OEM specification](https://s3.amazonaws.com/subarumedia.iconicweb.com/mediasite/attachments/24MY_BRZ_tS_-_Specs_-FINAL.pdf)); Toyota GR86 2024 Base 6MT and Premium 6AT (US [OEM brochure](https://www.toyota.com/content/dam/toyota/brochures/pdf/2024/gr86_ebrochure.pdf)). FA24, separate model/gearcase fitments, actual RWD LSD, ratios, wheel sizes, and BRZ tS upgraded brakes. GR86 trim curb masses treated as provisional. BRZ and GR86 share the engine's OEM torque/power anchors; their completed fitments do not imply unrestricted interchangeable inventory.
- Subaru Impreza 2024 Base, Sport and RS (US [OEM specifications](https://s3.amazonaws.com/subarumedia.iconicweb.com/mediasite/attachments/24MY_Impreza_-Specs_-FINAL.pdf)); Base/Sport FB20, RS FB25. AWD CVT range 4.066–0.503 with 3.700 final drive; continuous limits confirmed in [Subaru Australian market MY24 specification](https://static1.squarespace.com/static/51297e5de4b01fa6748bc904/t/656dae9ec7c3046ff8aec631/1701686951658/MY24%2BImpreza%2BSpecs%2B%26%2BFeatures-c97fa12d20c54c0ab63865d7e55675fa.pdf), virtual low ratio and final drive cross-checked against US specification. No invented 7-speed physical gearset. Base vs Sport/RS tires and brakes differ. Electronic coupling's nominal 60:40 split is an approximation, not the proprietary control map. Center hardware receives actual gearbox output torque (estimated rated crank coupling × maximum CVT ratio × transient reserve) rather than deriving a zero capacity from absent fixed gears. Center capacity is finite and remains independent of variator upgrades.
- Subaru WRX VA 2021 Base/Premium 6MT (US [OEM specifications](https://s3.amazonaws.com/subarumedia.iconicweb.com/mediasite/specs/2021_WRX_Specs-FINAL2.pdf)); FA20 direct-injection twin-scroll turbo at factory 15.9 psi, actual mechanical viscous center with nominal 50:50, unlike electronic AWD CVT. M/T ratios, axle/final drive and tires distinguish it from Impreza; no false STI or CVT substitution.

New horizontally opposed four-cylinder acoustic layouts use firing order 1–3–2–4 with cylinder banks 1/3 and 2/4, explicitly separate from inline-four layout; [2024 Impreza manual](https://cdn.dealereprocess.org/cdn/servicemanuals/subaru/2024-impreza.pdf#page=491) and corresponding Subaru FA-family manuals document the order. Header paths are physically motivated estimates rather than measured sound assets. WRX pulse paths approximate twin-scroll stock geometry, not the classic unequal-length EJ sound. Engine rotational inertia is estimated per architecture/trim and passed into the active race clutch solver; the actual curb mass includes engine mass (no added mass twice). Redlines not published in the referenced tables, CG positions, tire grip/inertia, strength/heat ratings, and price are marked game calibration values. No OEM component fracture thresholds or recorded acoustic accuracy are implied. All cars still use the agreed rectangle placeholders. Starter availability, vehicle-class eligibility, and prior save IDs are preserved.

### M93: mainstream and American performance, first six/eight-cylinder engines (wave 6)
Nine production trims, four additional families: 55 named trims / 20 families (plus 7 legacy fixtures). Not a final balanced roster.
* [Ford 2015 Mustang specification](https://media.ford.com/content/dam/fordmedia/North%20America/US/2015_Specs/2015_Mustang_Specs.pdf), V6/EcoBoost/GT 6MT fastbacks. Each engine has distinct displacement, curve, rotating inertia estimate, fitment/gearbox and brake geometry; square standard wheel setups only. The [Ford owner manual](https://www.fordservicecontent.com/Ford_Content/Catalog/owner_information/2015-Mustang-Owners-Manual-version-3_om_EN-US_03_2015.pdf#page=271) establishes actual firing orders (3.7 V6 1-4-2-5-3-6; Coyote 1-5-4-8-6-3-7-2), with consecutive numbering per bank. The 2.3 EcoBoost stock pressure and redline are estimates.
* [Dodge 2015 Challenger specification](https://s3.amazonaws.com/chryslermedia.iconicweb.com/mediasite/specs/2015_DG_Challenger_SP.pdf), R/T 5.7 and Scat Pack 6.4 manuals, real TR6060 and final 3.90, square 245/45R20 tires, independent brake sizes. HEMI firing order 1-8-4-3-6-5-7-2 across odd/even banks per [Mopar service document](https://starparts.chrysler.com/info/default/K6862232AB.pdf#page=134). Scat Pack curb mass estimate pending exact OEM trim weigh sheet, different grip/rotational inertia. Do not substitute a six-speed for the real 8AT.
* [GM 16-NA-053 Gen II Cruze](https://static.nhtsa.gov/odi/tsbs/2017/SB-10108622-9340.pdf) and [Canadian 2016 brochure](https://cdn.dealereprocess.org/cdn/brochures/chevrolet/ca/2016-cruze.pdf), L 6MT and LS 6AT. Valid LE2 153 HP engine, actual M32 and 6T35 ratios from service bulletin. 6T35 manufacturer engine torque capacity 250 Nm; stock clutch/converter and shaft ratings are independent. This is the new 2016 model, not Cruze Limited. The 15-inch square wheel package and four disc brakes are the Canadian model. Curb masses and stock boost estimates, no diesel substitution.
* [GM 2016 Camaro service bulletin](https://static.nhtsa.gov/odi/tsbs/2016/MC-10135252-9999.pdf) and [GM Canada brochure](https://autocatalogarchive.com/wp-content/uploads/2018/02/Chevrolet-Camaro-2016-CA.pdf), Camaro LT 2.0T and LT V6 6MT. Real TR3160 ratios, square 18-inch wheels and limited-slip manual driveline. LGX actual 1-2-3-4-5-6 firing order per [GM service bulletin](https://static.nhtsa.gov/odi/tsbs/2018/MC-10154999-9999.pdf#page=9). Manual mass and boost estimates; SS staggered wheels and 8AT pending independent axle wheel sizing and eight-ratio support. Z/28 carbon-ceramic brake behavior not replaced by an ordinary rotor.

First-gear prop shaft torque on the new powerful RWD models now has an independently rated factory coupling envelope and matching proportional specialist grades; it is not implicitly limited by the low-output 850 Nm legacy prop. Physical test checks zero stock overload and factory restoration while preserving unchanged old journals. Real 3000 RPM firing cadence: six-cylinder 150 events/sec, cross-plane V8 200, four-cylinder 100; no application of a pitch-only V8 effect. The actual audio renderer remains shared native/WASM, and Civic is unchanged. Engine mass is included in curb mass, inertia is a separately estimated rotating assembly property. Physical quarter-mile fixtures are game-engine results, not homologated acceleration predictions; they are deliberately not used to claim final balance. Stock fuel consumption reflects crank power and not a free mass bonus. High boost component capacities, tire grip, cooling and final game ET/price are still calibration targets.

### M94: approved roster coverage (wave 7)
Nine additional verified production trims complete 64 named trims across 25 recognizable vehicle families / 26 platform generations (Accord CV and CY counted once as a model line), plus seven original game fixtures.
* 2011 BMW 323i / 328i manual sedans: [BMW Canada product guide](https://www.press.bmwgroup.com/canada/article/attachment/T0081855EN/123793), N52 2.5 and 3.0, actual distinct six-speed ratios, mass, axle fractions, square base wheels and open rear differential. A physical inline-six has one cylinder bank, three firings per crank revolution and real 1-5-3-6-2-4 sequence per [BMW training documentation](https://bmwtechinfo.bmwgroup.com/tech_training_manual/ST605%20E70%20Complete%20Vehicle.pdf#page=70). Single-bank renderer uses estimated manifold paths; it does not yet model dual collector manifolds on inline-six engines independently. Sport and 335i staggered wheel variants deferred, not silently shortened.
* 2017 Toyota Camry LE 2.5 and XLE 3.5 V6: [Toyota's submitted product specification](https://downloads.regulations.gov/NHTSA-2018-0067-12568/attachment_12.pdf) contains both real six-speed ratios and different 3.634/3.458 finals, respective 2AR-FE/2GR-FE engine anchors, curb masses, 16/17 inch wheels. The [Canadian OEM brochure](https://media.toyota.ca/content/dam/media-toyota/general/specifications/17-camry-brochure-en.pdf) confirms variants. 2GR-FE 1-2-3-4-5-6 firing and odd/even physical banks from [Toyota service manual](https://www.jdmfsm.info/Auto/Japan/Toyota/Camry/XV50%20Camry%20Aurion%20%282011-2017%29/2012-2016%20Camry%20Aurion%20GSV50%20Service%20Manual%20Australia%20%28N00036%29/N00036/manual/ncf/contents/NM10000000078D3.html); distinct estimated acoustics versus the Nissan V6. No hybrid powertrain substitution.
* 2016 Nissan Altima 2.5 S / 3.5 SL: [US OEM specifications](https://usa.nissannews.com/en-US/releases/2016-nissan-altima-specifications), QR25DE and VQ35DE engines, continuous 2.631–0.378 / 2.413–0.383 CVT range, distinct finals and curb mass/wheel sizes. [Official owner's manual](https://www.nissanusa.com/content/dam/Nissan/us/manuals-and-guides/altima/2016/2016-nissan-altima-owner-manual.pdf#page=455) documents 1-3-4-2 and 1-2-3-4-5-6 firing orders. No fake virtual physical gears or interchangeable V6/I4 gearcases.
* 2017 Mitsubishi Lancer ES 2.0 5MT and CVT: [Mitsubishi model-year TSB](https://static.nhtsa.gov/odi/tsbs/2016/MC-10091419-0335.pdf), actual 4B11 power/torque, front/rear discs, wheelbase, masses and 5MT ratios and CVT 2.631–0.378 with 6.026 final (finite upper bound widened only enough to retain this source value). AWC selectable 2WD/AUTO/LOCK and Evo active vectoring are deferred, not approximated with the wrong topology.
* 2017 Subaru Legacy 2.5i Canadian manual: [Subaru Canada exact model data](https://www.subaru.ca/Print/Specifications.aspx?CarIds=963,965,966,968,970,969,971,972,973,974&GroupID=5&WebSiteID=282&t=1500941015002), [Canadian OEM brochure](https://www.subaru.ca/content/7907/media/en-ca/download/2017leg_25i_hotsheet_en.pdf), [US brake/engine spec](https://subarumedia.iconicweb.com/mediasite/specs/2017_Legacy_specs-official.pdf). Actual Canadian 6MT 4.111 final, 50:50 mechanical AWD as per Subaru's prior [technical description](https://www.subaru.ca/Content/7907/media/en-ca/download/Legacy2010_Brochure.pdf#page=15). CVT variants not added until actual continuous limit is confirmed. No fake boxer-six substitution.

Class matrix (named / legacy non-starter definitions): class 1: 0/1; class 2: 41/3; class 3: 19/2; class 4: 4/1 (named Golf R, Mustang GT, Challenger R/T, Challenger Scat Pack). Factory race-only drag roster remains a distinct pending architecture milestone, not falsely labeled: class 4 production cars are high-output street models; COPO/Cobra Jet/Drag Pak will require supported race-only geometry, safety equipment, 3-speed/high-output automatic and applicable supercharging. At this exact roster milestone, all 6 original used starter offers classify as class 1 with 109-credit initial budget, 65–96 price / 13–44 leftover; new production models are not yet used starter offers. Class 2 purchase requires any medal, class 3 a C-or-higher medal and ownership of class 2, class 4 a B-or-higher medal and class 3; final S requires active class 3 or better, not a modified class-1 starter. Current first-place E/B vehicle prizes are legacy models only; the named acquisition expansion is a separate next milestone. All 64 production models use placeholder rectangles, not final sprites. Real purchase/race/replay integration applies to each model; provisional prices, redlines where no source documented, grip, rotating inertia and component strength remain calibration parameters. No economy rebalance is claimed.

### M95: acquisition coverage without economy rebalance
The 25-family/64-trim production roster is unchanged. A new seeded, six-slot starter market always includes Civic plus five actual named daily-driver offers drawn from six transmission/layout roles. The 13 curated used candidates are Lancer ES 5MT, Cruze L 6MT, Forte EX IVT, Sentra SV CVT, Corolla SE Upgrade CVT, Civic LX-B CVT, Mazda3 GX 6AT, Camry LE 6AT, Cruze LS 6AT, Impreza Base AWD CVT, Legacy 2.5i AWD 6MT, BMW 323i 6MT, Focus Titanium DCT. All are F-rated on the measured healthy reference, class 1 as used starter offers, and from actual class-2 factory definitions; no class-3/4 factory model is offered in the new starter market. The 109-credit wallet pays one starter exactly once; prices 68–97 for named cars, reserve 12–41, plus original Civic 85/24. Seed stream is independent of race/tree RNG; same seed gives same six unique IDs. No artificial detuning of factory engines: actual wear reduces current performance, and the Cruze/Focus can come with a real partially worn Street converter/DCT. Garage stock registration uses actual installed catalogs. Old six starter records remain valid without changing their IDs or costs. The old 6-row screen geometry is retained.

Historical M95 baseline: the original E/B winner prize policy remains for any journal without opt-in action 104. A newly created/reset career journals this action after 102 (Civic still journals 45 and 77 first). In that baseline E winners receive a seeded actual class 2 model; B winners receive a seeded actual class 3. The later unpublished rank-scaled experiment is documented below. Prize pools exclude already owned model IDs including the selected starter, freeze the shown prize on entry, and use exact one-time entitlement (128-bit mask accommodates all stable IDs). If the player owns every model in the pool, no duplicate is offered; no alternate compensation is fabricated. Claim adds exactly one factory vehicle, charges zero, never grants again; class ownership prerequisites are still enforced. No changes to route RNG, initial budget, rival pacing, prices of ordinary factory cars or permanent economy.

Validation: 128 seeds (six unique offers and all 13 variants encountered), all 13 actual F-rated reference measurements (healthy 16.177–18.584 seconds, used 16.476–19.062 seconds in the game's calibration), actual first race, one-car wallet, condition and used-part catalogs. An actual three-heat E championship exercised stable preview/entry/payout and free one-time claim, with slower test-fixture opponents to isolate reward semantics rather than claim competitive balance. B grant/claim and legacy policy covered separately. Native save round-trip includes initial action104, actual first race and stable named prize preview, plus pre-M95 staged journal without action104. No new dedicated drag-only cars or three-tier economy mechanics are part of this milestone.

## Stock specification fidelity audit (current roster, December 2026)
The current named roster is 64 OEM trims plus the intentionally approximate
EK-inspired Civic. Six older generic drivetrain/career topology fixtures
are retained for old save compatibility (71 stable internal IDs). They are
not named production cars and must not be assigned fictitious OEM data.
The new stock_roster_audit example records a reproducible assisted full
pass without cards for every named model, including the original Civic
fixture, plus the actual used starter variants. Output includes speed,
quarter mile, gear/axle/shaft overload, coolant/oil/intake temperature,
peak live crank output and consumption. OEM rated horsepower means crank
output; trap and ET are gameplay measurements, not manufacturer claims.

MY2025 actual [Mazda US specification deck](https://filecache.mediaroom.com/mr5mr_mazdausa2/224117/download/2025%20Mazda3%20Spec%20Deck%20.pdf#page=15)
now replaces the older 2019 representative gearing: 3.422 FWD NA automatic
final drive, 3.626 AWD NA, 3.583 turbo AWD. The Sport manual remains 3.850;
turbo has different internal ratios (3.487 / 1.992 / 1.449 / 1 / .707 / .600)
and 6300-rpm stock redline. Canadian trim masses, dimensions, regular-fuel
output and equipment remain sourced from the Canadian brochures.
[BMW Canada's 2011 product guide](https://www.press.bmwgroup.com/canada/article/attachment/T0081855EN/123793#page=6)
confirms 323i 16x7 205/55 tires and 328i 17x8 225/45 tires; these are the
standard square fitments, not an optional staggered sport package.
328i rolling inertia remains estimated; its nominal tire radius and rim
fitment now use the actual standard size. Both retain the published
engine/gear ratios, masses, and axle split.

A physical output audit previously sampled only OEM peak torque and rated
power RPM; a full RPM sweep identifies interpolation artifacts between
anchors (e.g. 228-hp GTI map yielded roughly 249 hp near its redline).
The stock reference torque curve is now bounded by the published crank
power envelope. This is not a modified-engine power cap: boost, internals,
fuel, temperatures, wear and cards still modify actual output after the
reference normalization. A regression checks actual uncapped crank output
over every OEM trim's operating band, not merely the two interpolation
anchors. It also locks the corrected source-backed Mazda and BMW facts.

Open fidelity limitations: manufacturer data in earlier sections does not
establish every exact stock dyno curve, measured rolling radius, tire
traction on a prepared drag strip, component fatigue capacities, aero drag
area, or thermal curve. The present simulation uses game estimates. Curb
mass is currently normalized to the 30-litre gameplay reference; a
manufacturer-specific fuel/driver weighing convention and actual strip
time calibration need their own verified data and balance pass. The EK
fixture remains unchanged until an exact engine/trim choice is approved.

The campaign harness additionally exposes policy 13, a budget-aware
staged preparation strategy. It uses the same public actions, actual
prices, purchase gates, worn components, earned prizes and lower-rank
regeneration as players. It prioritizes saving for vehicle progression
over replacing merely moderately worn starter components. This is a
benchmark policy, not a game bonus, forced win or automatic game rule.

The actual unmodified turbo quarter-mile logs uncovered stock charge
temperature reaching 89–133 C in a single pass on generic NA thermal hardware.
This caused, for example, the higher-output Civic Touring to be slower than
its naturally aspirated LX-B counterpart. Named production turbo models
now estimate their factory charge cooler from ideal compression heating,
72% compressor efficiency and 72% intercooler effectiveness at ambient.
This is an explicit estimation of already-installed hardware, not an
increase in advertised output. Stress, airflow, actual temperature,
cooling upgrades and wear still interact. The generic aftermarket engine
maintenance surcharge applies above factory rated boost, not merely because
a production model happens to have a turbocharger. Real heat/overload wear
remains. No undocumented OEM thermal measurement is claimed.

Stock converter automatics also exposed early upshift during launch
slippage: on the Cruze LS, 5,600 rpm converter/turbine speed at about
13 km/h incorrectly commanded second gear, leaving the car in fifth at
69 km/h. The named-model assisted shift uses turbine and equivalent road
RPM, permitting realistic converter slip but not an upshift from an
uncoupled flare. Manual commands remain legal. The original fictional
converter fixture and DCT criteria are preserved. A regression checks
the Cruze actually shifts above 35 km/h and completes its quarter-mile.

Policy 14 additionally measures a competent fast strategy: no
intentional lower-rank farming, immediate eligible championships,
risk-aware route choice in the active automatic tree, maintenance of
materially worn components, and actual fleet acquisition. The historical
blind and reckless rush policies are preserved separately.

Routine-service experiment: the earlier base condition decrease
(7/5/12/8/6 points for engine/gearbox/clutch/tires/fluids), plus independently
simulated heat, slip and wear, made service expenditure dominate career
income in multiple matched traces. The current roster rule (acquisition
opt-in) uses a smaller positive routine floor (5/3/7/6/4), leaving the
actual solver-derived wear, component limits and prices intact. Legacy
unopted rule retains its historical cadence. This is game economy
calibration, not a claim that 400 m of real driving causes 5% engine wear.
Journal-based saves under changed race/economy rules must not silently
replay as if unchanged; the runtime rules version/archive decision must
be made before release.

### Separate first-place prize and hardware candidates (unpublished)
Current E/B championship prize pacing uses fixed absolute total ET for the
fastest opponent: E16.15/16.02/15.90 and B14.45/14.26/14.12 seconds across
Easy/Normal/Hard, before persistent-mode multiplier. No other championship
opponent, ordinary tree or final is changed. Actual first-place witness
races validate the claim path; an underprepared B car loses. The proposed
current E prize pool consists of twelve source-backed class2 models with
measured stock E-or-better reference, and B pool four actual class4 models.
B entitlement remains pending until actual class3 ownership, with no
duplicate award, pending-model purchase or failed-claim consumption.
The previous unopted prize rule and IDs remain. Current Fleet has no car
resale; prize paid_price is zero, never a cash award.

Paid TCU presets now use the actual fitted programmable controller on
DCT, CVT and conventional automatic models. Current acquisition-mode
journal action 105 selects Stock/Sport/Drag; paid garage costs 12 credits
and two existing calendar units, DIY requires expertise8 and takes three.
No tune during racing, no repeated identical preset and no repeated
expertise from changing presets. The preset affects physical pressure,
shift time/torque reduction and torque converter lockup/CVT target RPM;
the driver assist selecting gear commands is independent. Full custom TCU
maps are not yet implemented. Existing user interfaces expose the paid
preset service and its requirements.

Named factory-turbo upgrade packages now use their identity's actual
positive stock boost as base, with the existing +2/+5 psi Sport/Drag
increments instead of a brittle model whitelist. This corrects packages
which previously charged for a nominal upgrade yet commanded no extra
boost. Stock specifications are unchanged. A paid new induction package
does not grant fuel delivery, charge cooling, clutch or gearbox capacity:
those must be purchased separately to sustain any new load. An explicitly
installed compatible NA conversion keeps its previous range; stock NA
vehicles obtain no boost.

All above changes alter deterministic race/journal outcomes or accepted
actions: release requires an explicit ruleset bump and prior-save archive
decision. Version28 is not silently migrated by this review branch.
