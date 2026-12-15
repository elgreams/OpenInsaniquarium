#!/usr/bin/env python3
"""RE tooling only: play tank 1-1 / 1-2 of the *original* game by clicking with
xdotool, driven by the board state `tools/ce_capture.lua` publishes to
CAPTURE_GPOS. Used to record full-level traces for the differential harness.

Usage: autoplay_tank11.py /tmp/gpos [--max-seconds N]

Priorities each step: resume if paused; buy an egg piece when affordable;
buy a second guppy early; collect the lowest uncollected coin; feed the
hungriest guppy. Shop button rects come from docs/re/sim/shop-bar.md.
"""
import os
import subprocess
import sys
import time

GPOS = sys.argv[1] if len(sys.argv) > 1 else "/tmp/gpos"
MAX_S = float(sys.argv[sys.argv.index("--max-seconds") + 1]) if "--max-seconds" in sys.argv else 900

BTN_X = [18, 87, 144, 217, 290, 363, 436]
GUPPY_BTN = (BTN_X[0] + 29, 33)
QUALITY_BTN = (BTN_X[1] + 29, 33)
QUANTITY_BTN = (BTN_X[2] + 29, 33)
CARNIVORE_BTN = (BTN_X[3] + 29, 33)
# Later levels (1-3+): how many guppies to buy, and whether to buy a
# carnivore once rich (`--guppies N`, `--carnivore`).
MAX_GUPPIES = int(sys.argv[sys.argv.index("--guppies") + 1]) if "--guppies" in sys.argv else 1
BUY_CARNIVORE = "--carnivore" in sys.argv
# Guppies needed before the carnivore is bought (`--carnivore-min N`).
MIN_GUPPIES_FOR_CARNIVORE = (int(sys.argv[sys.argv.index("--carnivore-min") + 1])
                             if "--carnivore-min" in sys.argv else 4)
# Feed the carnivore: once one is up, keep buying guppies (small ones are
# its food) whenever affordable (`--feed-carnivore`).
FEED_CARNIVORE = "--feed-carnivore" in sys.argv
# Feed hungry guppies before collecting coins (`--feed-first`).
FEED_FIRST = "--feed-first" in sys.argv
EGG_BTN = (BTN_X[6] + 29, 33)
WEAPON_BTN = (BTN_X[5] + 29, 33)
# Buy weapon upgrades (up to N) once revealed and affordable (`--weapon N`).
MAX_WEAPON = int(sys.argv[sys.argv.index("--weapon") + 1]) if "--weapon" in sys.argv else 0
# Keep at least N live guppies, buying replacements (`--keep N`).
KEEP_GUPPIES = int(sys.argv[sys.argv.index("--keep") + 1]) if "--keep" in sys.argv else 0
# Buy food quantity upgrades (up to N) once revealed (`--quantity N`).
MAX_QUANTITY = int(sys.argv[sys.argv.index("--quantity") + 1]) if "--quantity" in sys.argv else 0
RESUME = (312, 258)
# Egg price by level (shop-bar.md): 1-1 150, 1-2 500.
EGG_PRICE = int(sys.argv[sys.argv.index("--egg") + 1]) if "--egg" in sys.argv else 150
# Never buy egg pieces (`--no-egg`): for recordings that must not end the
# level (pet zoos on 1-2, where the egg costs 500, not the 1-1 default).
NO_EGG = "--no-egg" in sys.argv
# Leave coins alone (`--no-coins`): pets that move coins (Nimbus) need them.
NO_COINS = "--no-coins" in sys.argv
# Drop food near the floor (`--feed-low`): guppies follow it down, where
# floor pets (Rhubarb) can reach them.
FEED_LOW = "--feed-low" in sys.argv
# Click a charged Amp three times once N guppies are in (`--zap-amp N`).
ZAP_AMP = int(sys.argv[sys.argv.index("--zap-amp") + 1]) if "--zap-amp" in sys.argv else 0
# Presto (`--presto 0,11,C,19`): right-click the Presto pet once it is
# recharged and pick these pets in turn in the PRESTO CHANGE-O dialog ("C"
# = CANCEL). After each change, one early right-click (BUZZER).
PRESTO = (sys.argv[sys.argv.index("--presto") + 1].split(",")
          if "--presto" in sys.argv else [])
PET_DIALOG = 0x1f
# GAME OVER (all fish died); Game Paused is 0x12 (framework/dialog.md).
GAME_OVER = 0x11
# Feed only when the hungriest guppy is below N (`--hunger N`, default 450):
# low values keep guppies hungry enough to drink Nostradamus's potions.
HUNGER = int(sys.argv[sys.argv.index("--hunger") + 1]) if "--hunger" in sys.argv else 450
# Leave aliens alone (`--no-shoot`): pets that fight them (Stanley) do it.
NO_SHOOT = "--no-shoot" in sys.argv
# Walter (`--walter N`): click him N times, ~2 s apart, preferring moments
# with a guppy beside him (pet-walter.md#clicks-slot-54-0x004fbe20--0x004fb680).
WALTER = int(sys.argv[sys.argv.index("--walter") + 1]) if "--walter" in sys.argv else 0
# ... and with `--walter-ultra`, while an Ultravore is in, punch only when
# its centre is in glove reach (pet-walter.md#the-boxing-glove); no punches
# before the first Ultravore.
WALTER_ULTRA = "--walter-ultra" in sys.argv
# ... and with `--walter-move PID`, teleport Walter onto the Ultravore first
# (orig_mem.py walter_ultra) when it isn't in reach.
WALTER_PID = int(sys.argv[sys.argv.index("--walter-move") + 1]) if "--walter-move" in sys.argv else 0
# Shrapnel (`--bomb-breeder PID N`): up to N times, when he is right above a
# Breeder, push his bomb clock (orig_mem.py PID bomb) so the bomb lands on it
# (pet-shrapnel.md#contact).
BOMB_PID = int(sys.argv[sys.argv.index("--bomb-breeder") + 1]) if "--bomb-breeder" in sys.argv else 0
BOMB_MAX = int(sys.argv[sys.argv.index("--bomb-breeder") + 2]) if "--bomb-breeder" in sys.argv else 0
# `--bomb-gekko PID N`: the same, over a Beetlemuncher (gpos "K" lines).
BOMB_KEY = "breeders"
if "--bomb-gekko" in sys.argv:
    BOMB_PID = int(sys.argv[sys.argv.index("--bomb-gekko") + 1])
    BOMB_MAX = int(sys.argv[sys.argv.index("--bomb-gekko") + 2])
    BOMB_KEY = "gekkos"
# Tank 2 (`--star N`): buy N star potions (slot 5, position 3) once revealed
# and drop each just above a large guppy, which turns it into a star guppy
# (food.md, level 3). The first one goes to a small guppy instead if there
# is no large one after a while, so the explosion is covered too.
STAR = int(sys.argv[sys.argv.index("--star") + 1]) if "--star" in sys.argv else 0
STAR_BTN = (BTN_X[3] + 29, 33)
# Buy one Starcatcher (slot 6, position 4) once revealed and affordable
# (`--starcatcher`): it lives on stars (starcatcher.md).
STARCATCHER = "--starcatcher" in sys.argv
STARCATCHER_BTN = (BTN_X[4] + 29, 33)
# Shoot every other missile once it can be shot (`--shoot-missiles`):
# 15 ticks after launch, a click on its centre (alien-kind5.md#64).
SHOOT_MISSILES = "--shoot-missiles" in sys.argv
# Redirect the kind-6 alien's energy balls (`--redirect`): a click on a
# launched kind-1 missile's centre bounces it away (alien-kind6.md#64).
MISSILE_KIND = 1 if "--redirect" in sys.argv else 0
SHOOT_MISSILES = SHOOT_MISSILES or bool(MISSILE_KIND)
# Gus (alien kind 4, `--feed-gus`): with an alien in, drop pellets just
# above him instead of shooting (alien-kind4.md#41).
FEED_GUS = "--feed-gus" in sys.argv
# Leave stars (coin kinds 3, 10) for the Starcatcher (`--no-stars`).
NO_STARS = "--no-stars" in sys.argv
# While Gus is in (with `--feed-gus`): from 1 s on arm and drop N star
# potions above him, one at a time when no pellet is out (`--gus-star N`),
# then buy the second food quality upgrade (`--gus-quality`): he eats
# potions and pellets of two food levels (alien-kind4.md#32).
GUS_QUALITY = "--gus-quality" in sys.argv
# Hold the `--star` potions until S seconds after the Starcatcher was bought
# (`--star-delay S`), so it starves first (no star guppies, no stars).
STAR_DELAY = float(sys.argv[sys.argv.index("--star-delay") + 1]) if "--star-delay" in sys.argv else 0
GUS_STAR = int(sys.argv[sys.argv.index("--gus-star") + 1]) if "--gus-star" in sys.argv else 0
# Click Nostradamus's potions (food kind 2) for $1 (`--potion-click`).
POTION_CLICK = "--potion-click" in sys.argv
# Tank 3 (`--grubber N`): buy N Guppycrunchers (slot 7, position 3, $750)
# once revealed and affordable.
MAX_GRUBBER = int(sys.argv[sys.argv.index("--grubber") + 1]) if "--grubber" in sys.argv else 0
GRUBBER_BTN = (BTN_X[3] + 29, 33)
# ... and N Beetlemunchers (`--gekko N`: slot 8, position 4, $2000) once
# revealed (by the Guppycruncher buy on 3-2+) and affordable.
MAX_GEKKO = int(sys.argv[sys.argv.index("--gekko") + 1]) if "--gekko" in sys.argv else 0
GEKKO_BTN = (BTN_X[4] + 29, 33)
# Tank 4 (`--breeders N`): keep N Breeders (slot 1, position 0, $200) and
# feed them like guppies.
KEEP_BREEDERS = int(sys.argv[sys.argv.index("--breeders") + 1]) if "--breeders" in sys.argv else 0
BREEDER_BTN = (BTN_X[0] + 29, 33)
# Tank 4-2+ (`--ultravore N`): buy N Ultravores (slot 9, position 4, $10000)
# once revealed (by the carnivore buy) and affordable.
MAX_ULTRAVORE = int(sys.argv[sys.argv.index("--ultravore") + 1]) if "--ultravore" in sys.argv else 0
ULTRAVORE_BTN = (BTN_X[4] + 29, 33)
# Bilaterus (`--worm-delay S`): leave the worm alone for S seconds after it
# appears (no clicks in the tank, so it moves, eats and flips), then shoot
# its lead head (alien-kind8.md#10).
WORM_DELAY = float(sys.argv[sys.argv.index("--worm-delay") + 1]) if "--worm-delay" in sys.argv else 0
# ... or until its 1000-tick flip clock has wrapped N times (`--worm-flips N`).
WORM_FLIPS = int(sys.argv[sys.argv.index("--worm-flips") + 1]) if "--worm-flips" in sys.argv else 0
# 5-1 boss (`--boss`): shoot the boss's centre in bursts while it lives
# (minis spawn there too), then buy the revealed $0 egg (boss.md#9, #12).
# Nothing else: no feeding, no coins (tank 5 has no fish and no food).
BOSS = "--boss" in sys.argv
# Losing 5-1 (`--boss-damage D`): shoot only the boss's centre until it has
# lost more than D HP, then click nothing at all: the minis eat the pets and
# the "all your pets have died" dialog stays up (boss.md#10).
BOSS_DAMAGE = int(sys.argv[sys.argv.index("--boss-damage") + 1]) if "--boss-damage" in sys.argv else 0
# Wait S seconds after the boss dies before buying the egg (`--egg-delay S`),
# to watch what the cleanup left (a summoned Bilaterus, boss.md#11).
EGG_DELAY = float(sys.argv[sys.argv.index("--egg-delay") + 1]) if "--egg-delay" in sys.argv else 0
# Tank 3 Larvae (`--larva`): act on each new Larva in turn by LARVA_PLAN:
# "early" clicks it while still mouse-invisible (below y 320, no effect; it
# then escapes at the top), "single" catches it once revealed, "double"
# double-clicks it, "skip" leaves it to escape (larva.md#mouse-down).
LARVA = "--larva" in sys.argv
LARVA_PLAN = ["early", "single", "double", "skip", "single", "double", "early", "single"]
WORM_ZONES = [(15, 15), (15, 40), (15, 65), (40, 15), (65, 65), (65, 15), (65, 40), (40, 65), (40, 40)]


def window():
    out = subprocess.run(["xdotool", "search", "--name", "Insaniquarium Deluxe 1.1"],
                         capture_output=True, text=True).stdout.split()
    for w in out:
        info = subprocess.run(["xwininfo", "-id", w], capture_output=True, text=True).stdout
        if "Width: 640" in info:
            x = int(info.split("Absolute upper-left X:")[1].split()[0])
            y = int(info.split("Absolute upper-left Y:")[1].split()[0])
            return w, x, y
    raise SystemExit("game window not found")


def click(win, gx, gy, button=1):
    w, ox, oy = win
    subprocess.run(["xdotool", "windowactivate", "--sync", w])
    subprocess.run(["xdotool", "mousemove", str(ox + gx), str(oy + gy)])
    time.sleep(0.05)
    subprocess.run(["xdotool", "click", str(button)])
    # Park the cursor outside the window so it can't hover-trigger anything.
    subprocess.run(["xdotool", "mousemove", str(ox - 200), str(oy + 100)])


def read_state():
    try:
        lines = open(GPOS).read().splitlines()
    except OSError:
        return None
    st = {"guppies": [], "coins": [], "aliens": [], "revealed": [0] * 12, "dialogs": [],
          "oscars": [], "worms": [], "breeders": [], "gekkos": []}
    for ln in lines:
        p = ln.split()
        if not p:
            continue
        if p[0] == "S" and len(p) >= 7:
            st.update(paused=int(p[1]), money=int(p[2]), eggs=int(p[3]),
                      rev_guppy=int(p[4]), rev_egg=int(p[5]), foods=int(p[6]))
        elif p[0] == "G":
            st["guppies"].append(tuple(map(int, p[1:4])))
            st.setdefault("stages", []).append(int(p[4]) if len(p) > 4 else 0)
        elif p[0] == "C":
            if NO_STARS and len(p) > 4 and int(p[4]) in (3, 10):
                continue
            # Never collect bombs (kind 17 = 0x11): they need to fall and kill.
            if len(p) > 4 and int(p[4]) == 17:
                continue
            st["coins"].append(tuple(map(int, p[1:4])))
        elif p[0] == "P":
            st.setdefault("pets", []).append(tuple(map(int, p[1:6])))
            if len(p) >= 8 and int(p[6]):
                st["presto"] = (int(p[2]), int(p[3]), int(p[7]), int(p[1]))
        elif p[0] == "Q" and len(p) >= 6 and int(p[4]) and "presto" not in st:
            st["presto"] = (int(p[2]), int(p[3]), int(p[5]), int(p[1]))
        elif p[0] == "F" and len(p) >= 5:
            st.setdefault("food_items", []).append(tuple(map(int, p[1:5])))
        elif p[0] == "O":
            st["oscars"].append(tuple(map(int, p[1:4])))
        elif p[0] == "A":
            st["aliens"].append(tuple(map(int, p[1:3])))
        elif p[0] == "X" and len(p) >= 5:
            st["boss"] = tuple(map(int, p[1:5]))
        elif p[0] == "N" and len(p) >= 4:
            st.setdefault("minis", []).append(tuple(map(int, p[1:4])))
        elif p[0] == "W" and len(p) >= 4:
            st["worms"].append(tuple(map(int, p[1:5])) if len(p) >= 5 else tuple(map(int, p[1:4])) + (0,))
        elif p[0] == "U" and len(p) >= 4:
            st.setdefault("ultras", []).append(tuple(map(int, p[1:4])))
        elif p[0] == "L" and len(p) >= 5:
            st.setdefault("larvae", []).append(tuple(map(int, p[1:5])))
        elif p[0] == "B" and len(p) >= 4:
            st["breeders"].append(tuple(map(int, p[1:4])))
        elif p[0] == "K" and len(p) >= 4:
            st["gekkos"].append(tuple(map(int, p[1:4])))
        elif p[0] == "M" and len(p) >= 5:
            st.setdefault("missiles", []).append(tuple(map(int, p[1:5])))
        elif p[0] == "D" and len(p) >= 6:
            st["dialogs"].append(tuple(map(int, p[1:6])))
        elif p[0] == "R" and len(p) > 1:
            st["revealed"] = [int(p[1][i:i + 2], 16) for i in range(0, 24, 2)]
    return st if "paused" in st else None


def main():
    win = window()
    start = time.time()
    last_feed = 0.0
    bought_guppies = 0
    bought_quality = False
    bought_carnivore = False
    bought_grubber = 0
    bought_gekko = 0
    bought_ultravore = 0
    bought_weapon = 0
    bought_quantity = 0
    picks = list(PRESTO)
    presto_at = time.time() + 5  # next right-click on the Presto pet
    buzzed = True
    punches = 0
    punch_at = time.time() + 4
    bombs = 0
    bomb_at = time.time() + 15
    stars = 0
    armed = False
    missile_clicks = 0
    missile_pause = 0.0
    bought_starcatcher = False
    gus_at = 0.0
    starcatcher_at = 0.0
    gus_quality = False
    gus_stars = 0
    gus_star_at = 0.0
    worm_at = 0.0
    worm_clock = 0
    worm_flips = 0
    worm_shots = 0
    boss_hp0 = 0
    boss_gone_at = 0.0
    larvae = []
    larva_n = 0
    while time.time() - start < MAX_S:
        st = read_state()
        if st is None:
            time.sleep(0.3)
            continue
        if st["eggs"] >= 4:
            print("level complete")
            return
        now = time.time()
        if any(d[0] == GAME_OVER for d in st["dialogs"]):
            # Its button leaves to the main menu (framework/dialog.md#game-over-button);
            # leave it up so the board stays on screen. `record.sh quit` clicks it.
            print("game over: all fish died", flush=True)
            return
        if any(d[0] == PET_DIALOG for d in st["dialogs"]):
            # PRESTO CHANGE-O: pick the next pet (pet-presto.md#the-petdialog-0x005355c0).
            pick = picks.pop(0) if picks else "C"
            if pick == "C":
                click(win, 320, 46)
            else:
                i = int(pick)
                bx, by = ((10, 120 + 50 * i) if i <= 6 else
                          (62 + 52 * (i - 7), 420) if i <= 17 else (582, 370 - 50 * (i - 18)))
                click(win, bx + 25, by + 25)
            print("presto pick", pick, flush=True)
            presto_at = now + 3
            buzzed = pick == "C"
            time.sleep(0.6)
            continue
        if picks and "presto" in st and now >= presto_at and not st["aliens"] and not st["dialogs"]:
            px, py, recharge, pid = st["presto"]
            w = 160 if pid == 16 else 80
            if recharge == 0 or not buzzed:
                # Early once (BUZZER, "Recharging..."), then when ready.
                click(win, px + w // 2, py + 40, button=3)
                print("presto right-click", pid, "recharge", recharge, flush=True)
                buzzed = True
                presto_at = now + (2 if recharge == 0 else 4)
                time.sleep(0.35)
                continue
        shrap = [q for q in st.get("pets", []) if q[0] == 11]
        if (BOMB_PID and shrap and st[BOMB_KEY] and not st["aliens"] and not st["worms"]
                and now >= bomb_at and bombs < BOMB_MAX):
            _, sx, sy, sc, si = shrap[0]
            # A breeder right below him: the bomb falls from (sx+15, sy+10).
            # (> 110 so the push is a jump of more than 100, which the
            # replay adopts.)
            if si - sc > 110 and any(-10 < b[0] - sx < 30 and b[1] - sy > 20
                                    for b in st[BOMB_KEY]):
                subprocess.run(["sudo", "python3", "tools/orig_mem.py", str(BOMB_PID), "bomb"],
                               capture_output=True)
                bombs += 1
                bomb_at = now + 12
                print("shrapnel bomb pushed", bombs, flush=True)
        walter = [q for q in st.get("pets", []) if q[0] == 23]
        if (WALTER and punches < WALTER and walter and now >= punch_at and not picks and not st["dialogs"]
                and (st.get("ultras") or not WALTER_ULTRA)):
            _, wx, wy, _, _ = walter[0]
            near = any(abs(g[0] - wx) < 120 and abs(g[1] - wy) < 60 for g in st["guppies"])
            # Presto-flagged pet in glove range (~100 px x, ~40 px y).
            presto_near = False
            if "presto" in st:
                px, py = st["presto"][0], st["presto"][1]
                presto_near = abs(px - wx) < 100 and abs(py - wy) < 40
                near = near or presto_near
            ultras = st.get("ultras", [])
            if WALTER_ULTRA and ultras:
                # Fist at wx+60+e / wx+20-e (e 0..60), wy+40; hit within 40.
                near = any(abs(u[0] + 80 - (wx + 40)) < 110 and abs(u[1] + 80 - (wy + 40)) < 30
                           for u in ultras)
                presto_near = False
                late = now >= punch_at + 20
                if WALTER_PID and not near:
                    # Move Walter onto the Ultravore (orig_mem.py walter_ultra),
                    # then click where he now is.
                    out = subprocess.run(["sudo", "python3", "tools/orig_mem.py", str(WALTER_PID),
                                          "walter_ultra", "ultra_hunger=1200", "quiet"],
                                         capture_output=True, text=True).stdout.splitlines()[-1:]
                    out = out[0] if out else ""
                    if out.startswith("walter "):
                        wx, wy = map(int, out.split()[1:3])
                        near = True
            else:
                late = now >= punch_at + 8
            if presto_near or near or late:
                click(win, wx + 40, min(max(wy + 35, 70), 470))
                print("walter click", punches, "near" if near else "", flush=True)
                punches += 1
                punch_at = now + 2.2
                time.sleep(0.35)
                continue
        # Click a Nostradamus potion (food kind 2, not carried) for $1.
        potions = [fi for fi in st.get("food_items", []) if fi[2] == 2 and fi[3] == 0]
        if POTION_CLICK and potions and not st["dialogs"]:
            px, py = potions[0][0], potions[0][1]
            # Potions are 40x40 widgets; click their centre.
            click(win, min(max(px + 20, 10), 630), min(max(py + 20, 45), 470))
            print("potion click", flush=True)
            time.sleep(0.35)
            continue
        if BOSS_DAMAGE:
            boss_hp0 = max(boss_hp0, st["boss"][2]) if "boss" in st else boss_hp0
            target = None
            if "boss" in st and boss_hp0 - st["boss"][2] <= BOSS_DAMAGE:
                target = (st["boss"][0] + 80, st["boss"][1] + 80)
            if target and not st["dialogs"]:
                if st["paused"]:
                    click(win, *RESUME)
                    continue
                w, ox, oy = win
                subprocess.run(["xdotool", "mousemove", str(ox + min(max(target[0], 10), 630)),
                                str(oy + min(max(target[1], 45), 470)), "click", "1"])
                time.sleep(0.06)
            else:
                if st["paused"] and not st["dialogs"]:
                    click(win, *RESUME)
                time.sleep(0.3)
            continue
        if st["dialogs"]:
            # A board dialog (DANGER!, ...): click its button, centred along
            # the bottom (framework/dialog.md: inset 36, button 33 high).
            _, dx, dy, dw, dh = st["dialogs"][0]
            click(win, dx + dw // 2, dy + dh - 36 - 16)
            time.sleep(0.4)
            continue
        if LARVA and not st["paused"]:
            # Match each Larva to a tracked one: same x (rising), or the
            # tracked one is caught (flying) and the list order is kept.
            # The list keeps board order; entries are [x, y, action, clicked,
            # visible, caught]. A new Larva is one that no old entry matches.
            tracked = []
            for lx, ly, vis, caught in st.get("larvae", []):
                m = next((t for t in larvae if not any(t is u for u in tracked)
                          and ly <= t[1] + 2 and (abs(t[0] - lx) <= 2 or caught)), None)
                if m is None and ly < 328:
                    # Born high (a jumping Guppycruncher): too late for "early".
                    m = [lx, ly, "skip", False, 0, 0]
                    print("larva (high) skip at", lx, ly, flush=True)
                elif m is None:
                    m = [lx, ly, LARVA_PLAN[larva_n % len(LARVA_PLAN)], False, 0, 0]
                    print("larva", larva_n, m[2], "at", lx, ly, flush=True)
                    larva_n += 1
                m[0], m[1], m[4], m[5] = lx, ly, vis, caught
                tracked.append(m)
            larvae = tracked
            act = None
            for t in tracked:
                lx, ly, what, done, vis, caught = t
                if done or caught:
                    continue
                if what == "early" and not vis and 330 <= ly <= 352:
                    act = (t, 1)
                elif what in ("single", "double") and vis and ly < 290:
                    act = (t, 2 if what == "double" else 1)
                if act:
                    break
            if act:
                t, n = act
                w, ox, oy = win
                subprocess.run(["xdotool", "windowactivate", "--sync", w])
                subprocess.run(["xdotool", "mousemove", str(ox + t[0] + 36), str(oy + t[1] + 30),
                                "click", "--repeat", str(n), "--delay", "90", "1"])
                subprocess.run(["xdotool", "mousemove", str(ox - 200), str(oy + 100)])
                t[3] = True
                print("larva click", t[2], t[0], t[1], flush=True)
                time.sleep(0.2)
                continue
        if BOSS:
            if "boss" in st:
                boss_gone_at = now
            if st["paused"]:
                click(win, *RESUME)
            elif "boss" in st:
                # Minis first (they eat the pets; hittable once their
                # 30-tick cooldown is out), then summoned aliens, else the
                # boss's centre. A click on a mini also hits the boss when
                # it lands in the boss's box.
                minis = [m for m in st.get("minis", []) if m[2] <= 0]
                if minis:
                    tx, ty = minis[0][0] + 40, minis[0][1] + 40
                elif st["aliens"]:
                    tx, ty = st["aliens"][0][0] + 60, st["aliens"][0][1] + 60
                else:
                    tx, ty = st["boss"][0] + 80, st["boss"][1] + 80
                w, ox, oy = win
                subprocess.run(["xdotool", "mousemove", str(ox + min(max(tx, 10), 630)),
                                str(oy + min(max(ty, 45), 470)), "click", "1"])
                time.sleep(0.06)
                continue
            elif st["revealed"][11] and now - boss_gone_at >= EGG_DELAY:
                click(win, *EGG_BTN)
                print("boss: egg bought", flush=True)
                time.sleep(1.0)
            time.sleep(0.2)
            continue
        amp = [q for q in st.get("pets", []) if q[0] == 16 and q[3] >= q[4]]
        if st["worms"]:
            worm_at = worm_at or now
            if st["worms"][0][3] < worm_clock:
                worm_flips += 1
                print("worm flipped", worm_flips, flush=True)
            worm_clock = st["worms"][0][3]
        else:
            worm_at = 0.0
            worm_clock = worm_flips = 0
        if st["paused"]:
            click(win, *RESUME)
        elif (KEEP_BREEDERS and st["revealed"][1] and len(st["breeders"]) < KEEP_BREEDERS
              and st["money"] >= 200):
            click(win, *BREEDER_BTN)
            print("breeder bought", flush=True)
        elif st["worms"] and (now - worm_at < WORM_DELAY or worm_flips < WORM_FLIPS):
            pass
        elif st["worms"]:
            # Cycle through the knockback zones of the 80x80 head
            # (30/50 thresholds, alien-kind8.md#10).
            wx, wy = st["worms"][0][:2]
            zx, zy = WORM_ZONES[worm_shots % len(WORM_ZONES)]
            worm_shots += 1
            w, ox, oy = win
            subprocess.run(["xdotool", "mousemove", str(ox + min(max(wx + zx, 10), 630)),
                            str(oy + min(max(wy + zy, 45), 470)),
                            "click", "--repeat", "2", "--delay", "110", "1"])
            continue
        elif ZAP_AMP and amp and not st["aliens"] and len(st["guppies"]) >= ZAP_AMP:
            # A charged Amp (`--zap-amp N`, once N guppies are in): three
            # clicks on his middle zap the tank (pet-amp.md#clicks).
            _, ax, ay, _, _ = amp[0]
            for _ in range(3):
                click(win, min(max(ax + 80, 10), 630), min(max(ay + 40, 70), 470))
                time.sleep(0.3)
        elif (SHOOT_MISSILES and now >= missile_pause
              and any(m[2] < 1 and m[3] == MISSILE_KIND for m in st.get("missiles", []))):
            # Shoot one missile, then leave the rest alone for 4 s so some
            # reach their fish.
            m = [m for m in st["missiles"] if m[2] < 1 and m[3] == MISSILE_KIND][0]
            click(win, min(max(m[0] + 40, 10), 630), min(max(m[1] + 40, 45), 470))
            missile_clicks += 1
            missile_pause = now + 4
        elif st["aliens"] and FEED_GUS:
            # A pellet 90 px above his centre: outside the 20-tick delay box
            # (centre within 35..75 of the click), clamped to the food area.
            ax, ay = st["aliens"][0]
            x = min(max(ax + 80, 40), 580)
            y = min(max(ay + 80 - 90, 70), 370)
            gus_at = gus_at or now
            if (GUS_QUALITY and not gus_quality and gus_stars >= GUS_STAR and not armed
                    and st["money"] >= 300):
                click(win, *QUALITY_BTN)
                print("gus: quality bought", flush=True)
                gus_quality = True
            elif (gus_stars < GUS_STAR and not armed and now - gus_at > 1 and st["revealed"][5]
                  and st["money"] >= 300 and now - gus_star_at > 1.2):
                click(win, *STAR_BTN)
                print("gus: star potion bought", flush=True)
                armed = True
            elif armed and st["foods"] == 0:
                click(win, x, y)
                print("gus: star potion dropped", flush=True)
                armed = False
                gus_stars += 1
                last_feed = gus_star_at = now
            elif armed:
                pass
            elif now - last_feed > 0.25:
                click(win, x, y)
                last_feed = now
        elif st["aliens"] and not NO_SHOOT:
            # Shoot the alien: click its centre (160x160 widget).
            # A burst of quick clicks (one hit lands per 10-tick cooldown;
            # alien-sylvester.md#hits), then re-read its position.
            ax, ay = st["aliens"][0]
            w, ox, oy = win
            subprocess.run(["xdotool", "mousemove", str(ox + min(max(ax + 80, 10), 630)),
                            str(oy + min(max(ay + 80, 45), 470)),
                            "click", "--repeat", "4", "--delay", "70", "1"])
            continue
        elif (BUY_CARNIVORE and not bought_carnivore and st["revealed"][4]
              and st["money"] >= 1100 and len(st["guppies"]) >= MIN_GUPPIES_FOR_CARNIVORE):
            # First: on 1-3+ the carnivore reveals the weapon and egg buttons.
            click(win, *CARNIVORE_BTN)
            bought_carnivore = True
        elif (MAX_ULTRAVORE and bought_ultravore < MAX_ULTRAVORE and st["revealed"][9]
              and st["money"] >= 10000):
            click(win, *ULTRAVORE_BTN)
            bought_ultravore += 1
            print(f"ultravore bought ({bought_ultravore})", flush=True)
        elif (MAX_GRUBBER and bought_grubber < MAX_GRUBBER and st["revealed"][7]
              and st["money"] >= 800):
            click(win, *GRUBBER_BTN)
            bought_grubber += 1
            print(f"grubber bought ({bought_grubber})", flush=True)
        elif (MAX_GEKKO and bought_gekko < MAX_GEKKO and st["revealed"][8]
              and st["money"] >= 2050):
            click(win, *GEKKO_BTN)
            bought_gekko += 1
            print(f"gekko bought ({bought_gekko})", flush=True)
        elif (KEEP_GUPPIES and st["rev_guppy"] and len(st["guppies"]) < KEEP_GUPPIES
              and st["money"] >= 120):
            # Replace guppies lost to aliens.
            click(win, *GUPPY_BTN)
        elif st["revealed"][10] and bought_weapon < MAX_WEAPON and st["money"] >= 1100:
            click(win, *WEAPON_BTN)
            bought_weapon += 1
        elif st["revealed"][2] and not bought_quality and st["money"] >= 220:
            click(win, *QUALITY_BTN)
            bought_quality = True
        elif st["revealed"][3] and bought_quantity < MAX_QUANTITY and st["money"] >= 400:
            click(win, *QUANTITY_BTN)
            bought_quantity += 1
        elif (STARCATCHER and not bought_starcatcher and st["revealed"][6] and st["money"] >= 750
              and not armed):
            click(win, *STARCATCHER_BTN)
            print("starcatcher bought", flush=True)
            bought_starcatcher = True
            starcatcher_at = now
        elif (STAR and stars < STAR and not armed and st["revealed"][5] and st["money"] >= 250
              and (not STAR_DELAY or (bought_starcatcher and now - starcatcher_at > STAR_DELAY))
              and any(s >= 2 for s in st.get("stages", []))):
            click(win, *STAR_BTN)
            print("star potion bought", flush=True)
            armed = True
        elif armed and not st["aliens"]:
            # Drop it just above the largest guppy.
            gs = list(zip(st["guppies"], st.get("stages", [])))
            big = [g for g, s in gs if s == 2] or [g for g, s in gs]
            if big:
                g = big[0]
                click(win, min(max(g[0] + 40, 40), 580), min(max(g[1] + 10, 75), 390))
                print("star potion dropped", flush=True)
                armed = False
                stars += 1
                last_feed = now
        elif not NO_EGG and st["rev_egg"] and st["money"] >= EGG_PRICE:
            click(win, *EGG_BTN)
        elif (st["rev_guppy"] and bought_guppies < MAX_GUPPIES and st["money"] >= 120
              and (not st["rev_egg"] or MAX_GUPPIES > 1)):
            click(win, *GUPPY_BTN)
            bought_guppies += 1
        elif (FEED_CARNIVORE and st["oscars"] and st["money"] >= 300
              and min(o[2] for o in st["oscars"]) < 700):
            # A hungry carnivore: drop a fresh (small) guppy in for it.
            click(win, *GUPPY_BTN)
        elif (FEED_FIRST and st["guppies"] and st["foods"] <= bought_quantity
              and now - last_feed > 0.8 and st["money"] >= 5
              and min(g[2] for g in st["guppies"]) < HUNGER):
            # Pets that move coins (Nimbus) can keep the coin branch busy
            # forever: feed hungry guppies first.
            g = min(st["guppies"], key=lambda g: g[2])
            y = 385 if FEED_LOW else min(max(g[1] - 20, 75), 390)
            click(win, min(max(g[0] + 40, 40), 580), y)
            last_feed = now
        elif not NO_COINS and any(c[2] == 0 for c in st["coins"]):
            c = max((c for c in st["coins"] if c[2] == 0), key=lambda c: c[1])
            click(win, c[0] + 36, min(c[1] + 36, 440))
        elif (st["guppies"] + st["breeders"] and st["foods"] <= bought_quantity
              and now - last_feed > 0.8 and st["money"] >= 5):
            g = min(st["guppies"] + st["breeders"], key=lambda g: g[2])
            if g[2] < HUNGER:
                x = min(max(g[0] + 40, 40), 580)
                y = min(max(g[1] - 20, 75), 390)
                click(win, x, y)
                last_feed = now
        time.sleep(0.35)
    print("timed out")


if __name__ == "__main__":
    main()
