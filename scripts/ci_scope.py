#!/usr/bin/env python3
"""Conservative changed-path gate planner; pure classification + exact git diff.

Unknown paths, malformed input and unavailable history select comprehensive
regression. Nothing here modifies gameplay, test assertions, or publication.
"""
import argparse
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys

GROUPS = (
    "core", "progression", "economy", "engine", "thermal", "drivetrain", "wheels", "braking",
    "easy-calibration", "workshop-economy", "workshop-parts", "workshop-retries", "rank-economy",
    "axle-brakes", "chassis-parts", "internal-parts", "crank-parts", "stroker-saving", "valvetrain",
    "ecu", "ignition", "intake", "airpath", "service-parts", "boost-control", "shaft-parts",
    "differential-parts", "transmission-engineering", "chassis-safety", "suspension-fitment",
    "wheelie-contact", "manual-strengthening",
)
ECONOMY = set("core progression economy easy-calibration workshop-economy workshop-parts workshop-retries rank-economy".split())
PHYSICS = {
    "brake_parts.rs": "braking axle-brakes chassis-parts suspension-fitment",
    "chassis.rs": "chassis-parts chassis-safety suspension-fitment wheels braking wheelie-contact",
    "chassis_tuning.rs": "chassis-parts suspension-fitment chassis-safety wheels wheelie-contact",
    "driveline.rs": "drivetrain wheels shaft-parts differential-parts transmission-engineering manual-strengthening",
    "powertrain_airpath.rs": "engine intake airpath boost-control service-parts",
    "powertrain_boost.rs": "engine thermal airpath boost-control service-parts",
    "powertrain_clutch.rs": "drivetrain transmission-engineering manual-strengthening",
    "powertrain_ecu.rs": "engine ecu ignition intake boost-control valvetrain",
    "powertrain_gears.rs": "drivetrain wheels transmission-engineering differential-parts manual-strengthening",
    "powertrain_internals.rs": "engine internal-parts crank-parts stroker-saving valvetrain ecu ignition intake airpath service-parts boost-control thermal",
    "powertrain_service.rs": "thermal service-parts engine boost-control",
    "powertrain_thermal.rs": "thermal engine service-parts boost-control",
    "powertrain_transmission.rs": "drivetrain transmission-engineering manual-strengthening shaft-parts differential-parts",
    "powertrain_wheels.rs": "wheels braking axle-brakes chassis-parts suspension-fitment differential-parts shaft-parts wheelie-contact",
    "f_shutdown.rs": "braking axle-brakes chassis-safety wheels",
    "wheelie.rs": "wheelie-contact chassis-safety suspension-fitment wheels",
}
ECONOMY_FILES = set("campaign.rs card_rewards.rs championship.rs driver_progress.rs f_draft.rs f_market.rs f_tree.rs progression.rs run_progression.rs vehicle_rank.rs".split())
# A rendering-only path is explicit. Mixed action/state modules also run
# economy and core checks; unknown source code is comprehensive, not UI-only.
UI_FILES = set("display_prefs.rs input.rs nav_ui.rs offscreen.rs race_fx.rs race_ui.rs mazda_sprite.rs paint_ui.rs roster_asset_shards.rs roster_sprite.rs sprite.rs touch_race.rs ui_layout.rs ui_style.rs ui_type.rs".split())
UI_ECONOMY_FILES = set("card_collection_ui.rs champ_ui.rs driver_ui.rs dyno_ui.rs ecu_ui.rs garage_ui.rs history_ui.rs parts_ui.rs preparation_ui.rs progression_ui.rs reward_ui.rs route_ui.rs".split())
UI_TESTS = set("capture-web.cjs capture-legacy.cjs check-menu-motion.py compare-parity.py frame-click.cjs m2-smoke.cjs m3-audio.cjs m5-pad.cjs m6-menu.cjs m9-layout.cjs m11-back.cjs m13-paint.cjs m15-vehicle-preview.cjs m58-touch.cjs m59-responsive.cjs m95-mobile-reward.cjs m95-named-starter.cjs roster-runtime-validation.py roster-source-capture-qa.py".split())
ECONOMY_TESTS = set("m3-rewards.cjs m4-champ.cjs m4-parts.cjs m4-session.cjs m5-fe.cjs m5-slots.cjs m6-workshop.cjs m7-edges.cjs m8-orders.cjs m8-incompatible.cjs m15-reset.cjs m18-failure-feedback.cjs m19-driver.cjs m20-campaign.cjs".split())
PROBES = {
    "airpath_probe.rs": "airpath", "boost_probe.rs": "boost-control", "brake_probe.rs": "braking axle-brakes",
    "chassis_probe.rs": "chassis-parts suspension-fitment", "clutch_probe.rs": "drivetrain",
    "converter_probe.rs": "transmission-engineering", "differential_probe.rs": "differential-parts",
    "driveline_probe.rs": "transmission-engineering", "ecu_probe.rs": "ecu", "gear_probe.rs": "drivetrain",
    "ignition_probe.rs": "ignition", "intake_probe.rs": "intake", "internal_probe.rs": "internal-parts crank-parts valvetrain",
    "price_audit.rs": "workshop-economy", "prop_shaft_probe.rs": "transmission-engineering shaft-parts",
    "service_probe.rs": "service-parts", "shaft_probe.rs": "shaft-parts", "transmission_family_probe.rs": "transmission-engineering",
    "wheel_probe.rs": "wheels", "wheelie_probe.rs": "wheelie-contact", "workshop_probe.rs": "workshop-parts workshop-economy",
}
DOCS = {"README.md", "TRANSMISSION_STATUS.md", "runtime/README.md", "runtime/PARITY.md", "runtime/UI-KIT.md", "scripts/BALANCE.md"}
VISUAL_PREFIXES = ("runtime/assets/", "art/", "web/civic-sprite/", "web/mazda3-sprite/", "web/roster-sprite/", "web/parts-art/")
VISUAL_EXTENSIONS = {".png", ".jpg", ".jpeg", ".webp", ".svg", ".json", ".bin", ".ttf", ".otf", ".wav", ".ogg", ".txt"}
VISUAL_SCRIPTS = {"art/dyno-c/export_runtime.py", "art/dyno-c/generate.py", "art/mobile-controls/atlas.py", "art/mobile-controls/render.py", "runtime/assets/extract-part-icons.py", "runtime/assets/generate-hero-font.py", "tools/build_roster_asset_pack.py", "scripts/build-civic-kit.mjs", "scripts/build-parts-kit.mjs", "scripts/prepare-civic-body.py", "web/f-sprites.js", "web/f-style.css"}


def result(kind, reason, *, deep=False, core=False, render=False, economy=False, balance=(), comprehensive=False, release=False):
    groups = [g for g in GROUPS if g in set(balance)]
    if comprehensive:
        groups = list(GROUPS)
        render = economy = True
        # Linux/Windows/macOS core covered by full portable and Windows runtime.
        core = False
    return dict(kind=kind, reason=reason, profile="full" if deep else "quick", groups=groups,
                core=core, render=render, economy=economy, web=render or economy,
                comprehensive=comprehensive, android=comprehensive, portable=comprehensive,
                release=release, healthy=True)


def broad(reason, *, deep=False, release=False):
    return result("release" if release else "broad", reason, deep=deep, comprehensive=True, release=release)


def safe_path(path):
    return (type(path) is str and bool(path) and path == str(PurePosixPath(path)) and
            not path.startswith("/") and "\\" not in path and not any(ord(c)<32 or ord(c)==127 for c in path) and
            all(part not in (".", "..", "") for part in path.split("/")))


def plan_paths(paths, *, event="pull_request", source="", ref="", deep=False):
    # Source means github.head_ref for PRs, not target branch refs/pull/*/merge.
    if type(source) is not str or type(ref) is not str or type(deep) is not bool:
        return broad("malformed branch/depth metadata")
    if event not in ("pull_request", "push", "workflow_dispatch"):
        return broad("unknown event")
    if event == "pull_request" and not source:
        return broad("missing PR source branch")
    branch = source if event == "pull_request" else ref.removeprefix("refs/heads/")
    deep = deep or branch.startswith("bal/")
    release = (event != "pull_request" and ref == "refs/heads/main") or branch.startswith("release/") or branch in ("main", "release", "main-integration-preview")
    if release:
        return broad("release branch/main: all gates and 32 balance suites", deep=deep, release=True)
    if deep or event == "workflow_dispatch":
        return broad("deep balance branch/manual dispatch" if deep else "manual comprehensive regression", deep=deep)
    if type(paths) not in (list,tuple) or not paths or not all(safe_path(p) for p in paths):
        return broad("empty, unavailable or malformed change list")
    kinds, groups = set(), set()
    unknown = []
    core = render = economy = False
    for path in sorted(set(paths)):
        p = PurePosixPath(path); name = p.name
        if path in DOCS or (path.startswith("docs/") and p.suffix.lower() in {".md", ".txt", ".rst"}) or (path.startswith(VISUAL_PREFIXES) and name == "README.md"):
            continue
        if (path.startswith(VISUAL_PREFIXES) and p.suffix.lower() in VISUAL_EXTENSIONS) or path in VISUAL_SCRIPTS or (p.parent == PurePosixPath("runtime/src") and name in UI_FILES) or (p.parent == PurePosixPath("runtime/tests") and name in UI_TESTS):
            kinds.add("render");render=True;continue
        if path == "runtime/src/audio_output.rs" or path in {"src/audio.rs", "src/audio_tire.rs", "web/audio-worklet.js", "scripts/test-model-audio.mjs"}:
            kinds.update(("render","physics"));render=core=True;groups.add("core");continue
        if p.parent == PurePosixPath("runtime/src") and name in UI_ECONOMY_FILES:
            kinds.update(("render","economy"));render=economy=core=True;groups.update(ECONOMY);continue
        if p.parent == PurePosixPath("src") and name in PHYSICS:
            kinds.add("physics");core=True;groups.update(PHYSICS[name].split());groups.update(("core","workshop-parts"));continue
        if (p.parent == PurePosixPath("src") and name in ECONOMY_FILES) or (p.parent == PurePosixPath("runtime/tests") and name in ECONOMY_TESTS):
            kinds.add("economy");core=economy=True;groups.update(ECONOMY);continue
        if p.parent == PurePosixPath("examples") and name in PROBES:
            kinds.add("physics");core=True;groups.update(PROBES[name].split());groups.add("core");continue
        if path in {"scripts/rank_matrix.py","scripts/rank_balance.py","scripts/easy_balance_guard.py","scripts/workshop_balance.py"}:
            kinds.add("economy");core=economy=True;groups.update(ECONOMY);continue
        # Cross-cutting core, unknown code, test fixtures, manifests, build and
        # workflow changes deliberately run every gate rather than guessing.
        unknown.append(path)
    if unknown:
        return broad("shared or unclassified paths: " + ", ".join(unknown[:8]) + (" …" if len(unknown)>8 else ""))
    if not kinds:
        return result("docs", "documentation only: no game build")
    return result("+".join(sorted(kinds)), "union of changed-path suites", core=core, render=render, economy=economy, balance=groups)


def git_paths(repo, base, head, *, three_dot):
    # Git revisions are from authenticated GitHub's event payload, not shell
    # input. Reject malformed/missing/all-zero hashes; no diff means broad.
    for v in (base,head):
        if type(v) is not str or not re.fullmatch(r"[0-9a-f]{40}",v) or not int(v,16):
            raise ValueError("missing or malformed git revision")
    diff = base + ("..." if three_dot else "..") + head
    data = subprocess.check_output(["git", "-C", str(repo), "diff", "--name-only", "-z", "--no-renames", diff, "--"], stderr=subprocess.PIPE)
    return [p.decode("utf-8",errors="strict") for p in data.split(b"\0") if p]


def plan_event(payload, *, event, ref, source, repo):
    try:
        if not isinstance(payload,dict): raise ValueError("event payload must be an object")
        raw_deep = (payload.get("inputs") or {}).get("deep",False)
        if type(raw_deep) is not bool and (type(raw_deep) is not str or raw_deep not in ("true","false")): raise ValueError("malformed manual deep value")
        deep = raw_deep is True or raw_deep == "true"
        # Overrides do not require a valid diff; compute these before reading git.
        override = plan_paths([],event=event,source=source,ref=ref,deep=deep)
        if override["release"] or override["profile"]=="full" or event=="workflow_dispatch": return override
        if event == "pull_request":
            pr=payload["pull_request"]
            if pr["head"]["ref"] != source: raise ValueError("head_ref mismatch")
            paths=git_paths(repo,pr["base"]["sha"],pr["head"]["sha"],three_dot=True)
        elif event == "push":
            if payload.get("ref") != ref: raise ValueError("push ref mismatch")
            paths=git_paths(repo,payload["before"],payload["after"],three_dot=False)
        else: raise ValueError("unknown event")
        return plan_paths(paths,event=event,source=source,ref=ref,deep=deep)
    except (KeyError,ValueError,TypeError,AttributeError,OSError,subprocess.CalledProcessError,UnicodeError) as exc:
        return broad("change discovery failed: " + type(exc).__name__)


def expected_jobs(plan):
    all_gates=plan["comprehensive"]
    return {"core-rust":plan["core"], "portable":plan["portable"], "balance":bool(plan["groups"]),
            "android":plan["android"], "android-release-check":plan["android"], "windows":plan["render"],
            "web":plan["web"], "windows-parity":plan["render"], "web-parity":plan["render"],
            "compare-parity":plan["render"], "mobile-touch-smoke":plan["render"], "web-smoke":plan["web"],
            "web-full-play":all_gates}


def verify_results(plan, needs):
    """No selected gate can pass by skipping; failure/cancellation anywhere fails."""
    if not plan.get("healthy") or needs.get("scope",{}).get("result") != "success": return False
    for job, required in expected_jobs(plan).items():
        actual=needs.get(job,{}).get("result")
        if actual != ("success" if required else "skipped"): return False
    return True


def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--event-file",default=os.environ.get("GITHUB_EVENT_PATH"))
    ap.add_argument("--event",default=os.environ.get("GITHUB_EVENT_NAME",""))
    ap.add_argument("--ref",default=os.environ.get("GITHUB_REF",""))
    ap.add_argument("--source",default=os.environ.get("GITHUB_HEAD_REF",""))
    ap.add_argument("--repo",default=".")
    ap.add_argument("--output",required=True)
    a=ap.parse_args()
    try:
        payload=json.loads(Path(a.event_file).read_text())
        plan=plan_event(payload,event=a.event,ref=a.ref,source=a.source,repo=a.repo)
    except (OSError,ValueError,TypeError): plan=broad("event JSON unavailable or malformed")
    Path(a.output).write_text(json.dumps(plan,ensure_ascii=True)+"\n")
    print(json.dumps(plan,ensure_ascii=True))

if __name__ == "__main__": main()
