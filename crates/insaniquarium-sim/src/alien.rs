//! Aliens (`Sexy::Alien`, type 0x16).
//! Spec: `docs/re/objects/alien-sylvester.md`, `docs/re/objects/alien-kind5.md`,
//! `docs/re/objects/alien-kind6.md`.

use sexy_core::rand::MtRand;

use crate::fish::Fish;

/// Clamp box for aliens (§3 step 4).
const MIN_X: f64 = -10.0;
const MAX_X: f64 = 490.0;
const MIN_Y: f64 = 85.0;
const MAX_Y: f64 = 290.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Alien {
    /// `+0x1ec`
    pub kind: i32,
    /// `+0x158`: warp-in counter (15 → 0).
    pub warp: i32,
    /// `+0x160`, `+0x168` (note: not Fish's offsets)
    pub x: f64,
    pub y: f64,
    /// `+0x170`, `+0x178`
    pub vx: f64,
    pub vy: f64,
    /// `+0x180`, `+0x188`: wander target velocity.
    pub tvx: f64,
    pub tvy: f64,
    /// `+0x1a0`: no eating until 0.
    pub eat_delay: i32,
    /// `+0x1b0`, `+0x1b4`, `+0x1c0`
    pub anim: i32,
    pub turn: i32,
    pub cel: i32,
    /// `+0x1b8`
    pub divisor: f64,
    /// `+0x1c8`: last non-zero vx.
    pub last_vx: f64,
    /// `+0x1d0`, `+0x1d4`, `+0x1d8`
    pub mode: i32,
    pub counter: i32,
    pub reroll: i32,
    /// `+0x1f0`, `+0x1f8`
    pub health: f64,
    pub max_health: f64,
    /// `+0x200`: hit cooldown (white flash).
    pub cooldown: i32,
    /// Kind 5 (alien-kind5.md#32): `+0x1a4` fire timer, `+0x1a8` fire
    /// interval, `+0x1ac` fire animation.
    pub fire_timer: i32,
    pub fire_interval: i32,
    pub fire_anim: i32,
    /// Kind 7: state timer (`+0x194`), period (`+0x198`), invulnerable
    /// flag (`+0x204`), has-submerged (`+0x19c`).  While invulnerable the
    /// alien wanders and laser hits heal; while normal it chases.
    pub state_timer: i32,
    pub state_period: i32,
    pub invulnerable: bool,
    /// `+0x19c`: set to 1 on the first submerge (natural or panic dive)
    /// and stays 1 forever.  The panic dive only fires while this is 0.
    pub has_submerged: bool,
    /// Kind 0x15 (boss.md#7): `+0x1dc` wave-summon and `+0x1e0`
    /// mini-summon counters (periods 300 and 75).
    pub wave_summon: i32,
    pub mini_summon: i32,
    pub widget_x: i32,
    pub widget_y: i32,
}

/// Kind 0x14: the boss's MiniSylvester (boss.md#8), list `+0xbc`.
pub const MINI: i32 = 0x14;
/// Kind 0x15: the final boss, Cyrax (boss.md#1), held in `board+0x110`.
pub const BOSS: i32 = 0x15;
/// The boss's summon periods (`+0x1e4`, `+0x1e8`; boss.md#5).
pub const WAVE_SUMMON_PERIOD: i32 = 300;
pub const MINI_SUMMON_PERIOD: i32 = 75;

/// The boss's health (boss.md#5): 5000, minus 125 for each lost fight in
/// which it took more than 1000 damage (`profile+0x54`), down to 2500.
pub fn boss_health(losses: i32) -> f64 {
    f64::from(5000 - ((losses - 1).clamp(0, 20) * 2500) / 20)
}

/// What an alien tick asks the board to do.
#[derive(Debug, Default)]
pub struct AlienOut {
    /// Index of the fish eaten this tick, in the prey list passed to
    /// `update` (guppies, then carnivores).
    pub ate: Option<usize>,
    /// Gus (kind 4) ate pellet `i` of the food list (alien-kind4.md#32).
    pub ate_food: Option<usize>,
    /// The Destructor (kind 5) fires: the board picks targets and makes
    /// missiles from these launch points (alien-kind5.md#32).
    pub volley: Option<[(i32, i32); 3]>,
    pub died: bool,
    /// Kind 7 just transitioned from invulnerable to normal.
    pub became_normal: bool,
}

/// What the firing step of kinds 5 and 6 asks of the board
/// (alien-kind5.md#32, alien-kind6.md#32).
#[derive(Debug, Clone, Copy, Default)]
pub struct FireGate {
    /// `0x004d4580`: a boss is in, or the tank has fish (`0x005392a0`).
    pub has_prey: bool,
    /// Kind 6's pre-fire check: `PickTarget` finds something.
    pub has_target: bool,
}

impl FireGate {
    /// The gate from a prey list alone (no Guppycrunchers, no shelter
    /// beyond `hidden`), for callers that don't go through the board.
    pub fn from_prey(prey: &[&Fish], hidden: &[bool]) -> Self {
        FireGate {
            has_prey: !prey.is_empty(),
            has_target: (0..prey.len())
                .any(|i| hidden.get(i) != Some(&true) && prey[i].missile.is_none()),
        }
    }
}

/// What Gus sees of a pellet (`board+0xac`, alien-kind4.md#31).
#[derive(Debug, Clone, Copy)]
pub struct FoodView {
    pub widget_x: i32,
    pub widget_y: i32,
    pub delay: i32,
    pub kind: i32,
    pub level: i32,
}

impl Alien {
    /// `Alien::Alien` (`0x004ecfa0`), kind 1: 2 app draws.
    pub fn new(x: i32, y: i32, kind: i32, rng: &mut MtRand) -> Self {
        // `Alien::Alien` (`0x004ecfa0`): kind 2 (1-3) and 3 (1-4) differ
        // from Sylvester only in speed and health.
        let (divisor, health) = match kind {
            2 => (1.6, 60.0),
            3 => (1.2, 130.0),
            4 => (1.6, 100.0),
            5 => (1.2, 150.0),
            6 => (3.5, 220.0),
            7 => (0.5, 260.0),
            MINI => (0.8, 1.0),
            BOSS => (2.0, boss_health(0)),
            _ => (2.0, 50.0),
        };
        let right = rng.next_u31() & 1 != 0;
        // The mini draws its speed between the direction and the mode
        // (boss.md#8): divisor `0.8 + rand(5) / 10`.
        let divisor = if kind == MINI {
            divisor + f64::from(rng.next_range(5)) / 10.0
        } else {
            divisor
        };
        let mode = rng.next_range(10) as i32;
        let mut a = Alien {
            kind,
            warp: 15,
            x: f64::from(x),
            y: f64::from(y),
            vx: if right { 3.0 } else { -3.0 },
            vy: 0.0,
            tvx: 0.0,
            tvy: 0.0,
            eat_delay: if kind == MINI { 40 } else { 100 },
            anim: 0,
            turn: 0,
            cel: 1,
            divisor,
            last_vx: if right { 1.0 } else { -1.0 },
            mode,
            counter: 40,
            reroll: 20,
            health,
            max_health: health,
            cooldown: if kind == MINI { 30 } else { 0 },
            fire_timer: 0,
            fire_interval: 75,
            fire_anim: 0,
            state_timer: if kind == 7 { 200 } else { 0 },
            state_period: if kind == 7 { 400 } else { 0 },
            invulnerable: false,
            has_submerged: false,
            wave_summon: 0,
            mini_summon: 0,
            widget_x: x,
            widget_y: y,
        };
        // Kinds 5 and 6 walk the floor at y 280 (alien-kind5.md#constructor).
        if matches!(kind, 5 | 6) {
            a.y = 280.0;
            a.widget_y = 280;
        }
        a
    }

    /// The boss (kind 0x15, boss.md#5): 2 ctor draws, health from the
    /// lost-fight count `profile+0x54`.
    pub fn boss(x: i32, y: i32, losses: i32, rng: &mut MtRand) -> Self {
        let mut a = Alien::new(x, y, BOSS, rng);
        a.health = boss_health(losses);
        a.max_health = a.health;
        a
    }

    /// Widget size: 80 for a mini, else 160.
    pub fn size(&self) -> i32 {
        if self.kind == MINI { 80 } else { 160 }
    }

    /// `Alien::Update` (`0x004fd560`), kind 1.
    /// `prey`: every fish the alien can eat (`alien-sylvester.md#31`):
    /// guppies, then carnivores.
    pub fn update(&mut self, guppies: &[&Fish], rng: &mut MtRand, out: &mut AlienOut) {
        self.update_preferring(guppies, None, rng, out);
    }

    /// [`Self::update`], where `prefer` (an index into `guppies`) wins
    /// distance ties and is tested first for the bite. The original walks
    /// candidates in object-address order (`alien-sylvester.md#deviations`);
    /// a replay passes the fish the capture shows it chose.
    pub fn update_preferring(
        &mut self,
        guppies: &[&Fish],
        prefer: Option<usize>,
        rng: &mut MtRand,
        out: &mut AlienOut,
    ) {
        self.update_masked(guppies, &[], prefer, rng, out);
    }

    /// [`Self::update_preferring`] with some fish protected (`hidden[i]`:
    /// Wadsworth's shelter, `0x00500ff0`): never targeted or eaten.
    pub fn update_masked(
        &mut self,
        guppies: &[&Fish],
        hidden: &[bool],
        prefer: Option<usize>,
        rng: &mut MtRand,
        out: &mut AlienOut,
    ) {
        let gate = FireGate::from_prey(guppies, hidden);
        self.update_with_food(guppies, hidden, prefer, &[], gate, rng, out);
    }

    /// [`Self::update_masked`] with the food list, which Gus (kind 4)
    /// chases and eats (alien-kind4.md#3-alienupdate-0x004fd560-kind-4).
    #[allow(clippy::too_many_arguments)]
    pub fn update_with_food(
        &mut self,
        guppies: &[&Fish],
        hidden: &[bool],
        prefer: Option<usize>,
        foods: &[FoodView],
        gate: FireGate,
        rng: &mut MtRand,
        out: &mut AlienOut,
    ) {
        if let Some(lunge) = self.chase(guppies, hidden, prefer, foods, rng, out) {
            self.finish_update(lunge, gate, rng, out);
        }
    }

    /// The first half of [`Self::update_with_food`]: the warp step, then
    /// the chase or wander and the eat test. `None` while frozen in the
    /// warp, else the lunge for [`Self::finish_update`]. The original's
    /// eat hook (`0x004d45a0`: chomp, gore, victim removal) runs here,
    /// before the kind-7 state toggle's draw (`tank_4_3`, clock 5309), so
    /// a caller that handles `out.ate` must do it before `finish_update`.
    #[allow(clippy::too_many_arguments)]
    pub fn chase(
        &mut self,
        guppies: &[&Fish],
        hidden: &[bool],
        prefer: Option<usize>,
        foods: &[FoodView],
        rng: &mut MtRand,
        out: &mut AlienOut,
    ) -> Option<f64> {
        let lunge = self.warp_step()?;
        // Chase the nearest guppy, else wander.
        // TODO(spec): candidates come from the master set in object-address
        // order; we use list order (ties are rare: equal squared distance).
        if self.kind == 4 {
            self.gus_chase(guppies, hidden, prefer, foods, rng, out);
        } else if matches!(self.kind, 5 | 6) {
            // The Destructor (5) and kind 6 never chase or eat
            // (alien-kind5.md#3, alien-kind6.md#3).
            self.wander(rng);
        } else if self.kind == 7 && self.invulnerable {
            // Kind 7 invulnerable: wander instead of chase.
            self.wander(rng);
        } else {
            let target = if guppies.is_empty() {
                None
            } else {
                self.nearest(guppies, hidden, prefer)
            };
            match target {
                Some(t) => {
                    self.steer(guppies[t]);
                    if self.eat_delay < 1 {
                        out.ate = self.eat_test(guppies, hidden, prefer);
                    }
                }
                None => self.wander(rng),
            }
        }
        Some(lunge)
    }

    /// The warp-in step of `Alien::Update`: `None` while the alien is
    /// still frozen in the warp (the rest of the update is skipped), else
    /// this tick's lunge.
    pub fn warp_step(&mut self) -> Option<f64> {
        let mut lunge = 0.0;
        if self.warp != 0 {
            if self.warp <= 10 {
                lunge = if self.vx >= 0.0 { 3.0 } else { -3.0 };
            }
            self.warp -= 1;
            if self.warp > 8 {
                return None;
            }
        }
        Some(lunge)
    }

    /// The boss's steering (boss.md#6): the chase helper runs its summons
    /// (the board does those first) and returns 0, so it always wanders.
    pub fn boss_steer(&mut self, rng: &mut MtRand) {
        self.wander(rng);
    }

    /// `Alien::Update` after the steering: timers, clamp, move, firing,
    /// animation and the death check.
    pub fn finish_update(
        &mut self,
        lunge: f64,
        gate: FireGate,
        rng: &mut MtRand,
        out: &mut AlienOut,
    ) {
        // Kind 7 state toggle: +0x194 increments each tick; at >= +0x198
        // the state flips (normal ↔ invulnerable), divisor changes, timer
        // resets to rand(100), and the fire animation plays.
        if self.kind == 7 {
            self.state_timer += 1;
            if self.state_timer >= self.state_period {
                let was_inv = self.invulnerable;
                self.invulnerable = !self.invulnerable;
                self.divisor = if self.invulnerable { 2.0 } else { 0.5 };
                if self.invulnerable {
                    self.has_submerged = true;
                }
                self.state_timer = rng.next_range(100) as i32;
                self.fire_anim = 10;
                if was_inv && !self.invulnerable {
                    out.became_normal = true;
                }
            }
        }
        // Explicit compares in the original's order (§3 step 4). The mini
        // has its own box (boss.md#8).
        let (min_x, max_x, min_y, max_y) = if self.kind == MINI {
            (10.0, 540.0, 95.0, 370.0)
        } else {
            (MIN_X, MAX_X, MIN_Y, MAX_Y)
        };
        #[allow(clippy::manual_clamp)]
        if self.x < min_x {
            self.x = min_x;
        }
        if self.x > max_x {
            self.x = max_x;
        }
        #[allow(clippy::manual_clamp)]
        if self.y < min_y {
            self.y = min_y;
        }
        if self.y > max_y {
            self.y = max_y;
        }
        // Kind 6 vx manipulation (`0x004fd560` lines 172–205): keyed on
        // cel%5 when fire_anim==0 (normal swim), or clamped to [-0.1, 0.1]
        // when fire_anim>0 (slow loop / pre-fire).
        if self.kind == 6 {
            if self.fire_anim < 1 {
                match self.cel % 5 {
                    1 | 2 => {
                        // Accelerate: push vx away from 0.
                        if self.vx > 0.0 {
                            self.vx += 0.55;
                        } else if self.vx < 0.0 {
                            self.vx -= 0.55;
                        }
                    }
                    0 | 4 => {
                        // Decelerate: nudge toward ±0.9.
                        if self.vx > 0.9 {
                            self.vx -= 0.8;
                        } else if self.vx < -0.9 {
                            self.vx += 0.8;
                        }
                    }
                    _ => {} // cel%5 == 3: no change
                }
            } else {
                // Slow loop: clamp vx to [-0.1, 0.1].
                self.vx = self.vx.clamp(-0.1, 0.1);
            }
        }
        // `(x + v/div) + lunge`: two separate adds, in this order.
        self.x = self.x + self.vx / self.divisor + lunge;
        self.y += self.vy / self.divisor;
        if self.cooldown > 0 {
            self.cooldown -= 1;
        }
        if self.eat_delay > 0 {
            self.eat_delay -= 1;
        }
        // Firing (alien-kind5.md#32, alien-kind6.md#32): while prey exists
        // (`0x004d4580`) the timer runs; past the interval a volley (the
        // board picks the targets), then a new interval `rand(50) + 150`.
        if self.kind == 5 && gate.has_prey {
            self.fire_timer += 1;
            if self.fire_timer > self.fire_interval {
                let (ix, iy) = (self.widget_x, self.widget_y);
                let (a, s) = if self.vx >= 0.0 { (90, 15) } else { (-10, -15) };
                out.volley = Some([
                    (ix.wrapping_add(a), iy.wrapping_sub(35)),
                    (ix.wrapping_add(a.wrapping_add(s)), iy.wrapping_sub(30)),
                    (ix.wrapping_add(a.wrapping_add(s * 2)), iy.wrapping_sub(25)),
                ]);
            }
        }
        // Kind 6 (alien-kind6.md#32): at interval−15, start the pre-fire
        // animation (fire_anim=40); postpone if turning. At interval+1,
        // the actual volley fires.
        if self.kind == 6 && gate.has_prey {
            self.fire_timer += 1;
            if self.fire_timer <= self.fire_interval {
                if self.fire_timer == self.fire_interval - 15 {
                    if self.turn == 0 {
                        if gate.has_target {
                            self.fire_anim = 40;
                        } else {
                            self.fire_timer = 0;
                        }
                    } else {
                        self.fire_timer -= 2;
                    }
                }
            } else {
                let (ix, iy) = (self.widget_x, self.widget_y);
                let (ox1, ox2) = if self.vx >= 0.0 { (70, 78) } else { (10, 2) };
                out.volley = Some([
                    (ix.wrapping_add(ox1), iy.wrapping_sub(24)),
                    (ix.wrapping_add(ox2), iy.wrapping_sub(16)),
                    (ix.wrapping_add(ox1), iy.wrapping_sub(24)),
                ]);
            }
        }
        self.widget_x = self.x as i32;
        self.widget_y = self.y as i32;
        if out.volley.is_none() {
            self.animate();
        }
        out.died = self.health <= 0.0;
    }

    /// Gus's chase (alien-kind4.md#30..#32): food first (list order, a
    /// −2500 bias), fish only after the eat delay; the food-branch steer
    /// dives faster; the eat test always runs. The board applies the
    /// pellet's damage (it may draw RNG).
    fn gus_chase(
        &mut self,
        guppies: &[&Fish],
        hidden: &[bool],
        prefer: Option<usize>,
        foods: &[FoodView],
        rng: &mut MtRand,
        out: &mut AlienOut,
    ) {
        if guppies.is_empty() && foods.is_empty() {
            self.wander(rng);
            return;
        }
        let (cx, cy) = self.centre();
        let mut best = 100_000_000;
        let mut food_flag = false;
        let mut target: Option<(i32, i32)> = None;
        for f in foods {
            if f.delay >= 1 || f.kind == 2 {
                continue;
            }
            let dx = cx - (f.widget_x + 20);
            let dy = cy - (f.widget_y + 20);
            let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if d < best {
                target = Some((f.widget_x + 20, f.widget_y + 20));
                food_flag = true;
                best = d - 2500;
            }
        }
        if self.eat_delay <= 0 {
            let order = prefer
                .filter(|&p| p < guppies.len())
                .into_iter()
                .chain((0..guppies.len()).filter(|&i| Some(i) != prefer));
            for i in order {
                if hidden.get(i) == Some(&true) {
                    continue;
                }
                let g = guppies[i];
                let dx = cx - (g.widget_x + 40);
                let dy = cy - (g.widget_y + 40);
                let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
                if d < best {
                    best = d;
                    // `+0x190` stays set: the food-branch steer, at the
                    // fish's corner + 20 (alien-kind4.md#31, quirk).
                    target = Some(if food_flag {
                        (g.widget_x + 20, g.widget_y + 20)
                    } else {
                        (g.widget_x + 40, g.widget_y + 40)
                    });
                }
            }
        }
        let Some((tx, ty)) = target else {
            self.wander(rng);
            return;
        };
        let (tx, ty) = (f64::from(tx), f64::from(ty));
        if self.x + 80.0 > tx {
            if self.vx > -1.8 {
                self.vx -= 0.1;
            }
        } else if self.x + 80.0 < tx && self.vx < 1.8 {
            self.vx += 0.1;
        }
        if food_flag {
            if self.y + 80.0 > ty {
                if self.vy > -1.8 {
                    self.vy -= 0.1;
                }
            } else if self.y + 80.0 < ty && self.vy < 3.0 {
                self.vy += 0.3;
            }
        } else if self.y + 80.0 > ty {
            if self.vy > -1.8 {
                self.vy -= 0.1;
            }
        } else if self.y + 80.0 < ty && self.vy < 1.8 {
            self.vy += 0.1;
        }
        // Eat test: food (the alien's double position, no kind check),
        // then fish once the eat delay is over.
        let (ax, ay) = (self.x + 80.0, self.y + 80.0);
        if self.cooldown < 6 {
            out.ate_food = foods.iter().position(|f| {
                let (fx, fy) = (f64::from(f.widget_x), f64::from(f.widget_y));
                fx - 25.0 < ax && ax < fx + 65.0 && fy - 25.0 < ay && ay < fy + 65.0 && f.delay == 0
            });
            if let Some(i) = out.ate_food {
                // Damage (alien-kind4.md#32): a star potion 20 (the board
                // adds its explosion), else 2·level + 4.
                let f = foods[i];
                self.health -= if f.level == 3 {
                    20.0
                } else {
                    f64::from(2 * f.level + 4)
                };
                self.cooldown = 10;
            }
        }
        if self.eat_delay <= 0 {
            out.ate = self.eat_test(guppies, hidden, prefer);
            // The "ate" hook (`0x004d45a0`), kind 4: the gulp and 15 HP,
            // inside this update (before its timers and death check).
            if out.ate.is_some() {
                self.cooldown = 10;
                self.health -= 15.0;
            }
        }
    }

    fn centre(&self) -> (i32, i32) {
        let h = self.size() / 2;
        (self.widget_x + h, self.widget_y + h)
    }

    /// `0x004e8b60`: nearest guppy by widget centre.
    fn nearest(&self, guppies: &[&Fish], hidden: &[bool], prefer: Option<usize>) -> Option<usize> {
        let (cx, cy) = self.centre();
        let mut best = 100_000_000;
        let mut found = None;
        let order = prefer
            .filter(|&p| p < guppies.len())
            .into_iter()
            .chain((0..guppies.len()).filter(|&i| Some(i) != prefer));
        for i in order {
            if hidden.get(i) == Some(&true) {
                continue;
            }
            let g = guppies[i];
            let (hw, hh) = g.half_size();
            let dx = cx - (g.widget_x + hw);
            let dy = cy - (g.widget_y + hh);
            let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if d < best {
                best = d;
                found = Some(i);
            }
        }
        found
    }

    /// `0x004ed460`, default branch.
    /// The mini steers from its own centre, `+40.0` (boss.md#8).
    fn steer(&mut self, t: &Fish) {
        let (tx, ty) = (f64::from(t.widget_x + 40), f64::from(t.widget_y + 40));
        let c = f64::from(self.size() / 2);
        if self.x + c > tx {
            if self.vx > -1.8 {
                self.vx -= 0.1;
            }
        } else if self.x + c < tx && self.vx < 1.8 {
            self.vx += 0.1;
        }
        if self.y + c > ty {
            if self.vy > -1.8 {
                self.vy -= 0.1;
            }
        } else if self.y + c < ty && self.vy < 1.8 {
            self.vy += 0.1;
        }
    }

    /// `0x004e8f70`: first guppy inside the 45×65 half-extent box (30×30
    /// for a mini, boss.md#8).
    fn eat_test(&self, guppies: &[&Fish], hidden: &[bool], prefer: Option<usize>) -> Option<usize> {
        let (cx, cy) = self.centre();
        let (bx, by) = if self.kind == MINI {
            (30, 30)
        } else {
            (45, 65)
        };
        let open = |i: usize| hidden.get(i) != Some(&true);
        let inside = |g: &Fish| {
            let (hw, hh) = g.half_size();
            let dx = cx - (g.widget_x + hw);
            let dy = cy - (g.widget_y + hh);
            dx.abs() < bx && dy.abs() < by
        };
        prefer
            .filter(|&p| p < guppies.len() && open(p) && inside(guppies[p]))
            .or_else(|| (0..guppies.len()).find(|&i| open(i) && inside(guppies[i])))
    }

    /// §3.3 wander.
    fn wander(&mut self, rng: &mut MtRand) {
        let floor = matches!(self.kind, 5 | 6);
        match self.mode {
            0 if floor => self.tvx = -1.0,
            2 if floor => self.tvx = -1.0,
            1 | 3 if floor => self.tvx = 1.0,
            0 => self.tvx = -1.5,
            1 => self.tvx = 1.5,
            2 => self.tvy = -1.5,
            3 => self.tvy = 1.5,
            _ => {}
        }
        if !floor {
            if self.tvy < self.vy {
                self.vy -= 0.1;
            }
            if self.vy < self.tvy {
                self.vy += 0.1;
            }
        }
        if self.tvx < self.vx {
            self.vx -= 0.1;
        }
        if self.vx < self.tvx {
            self.vx += 0.1;
        }
        self.counter += 1;
        // The re-roll timer pauses during the fire animation (kinds 5/6/7).
        if self.fire_anim == 0 {
            self.reroll += 1;
        }
        if self.reroll > 20 {
            self.reroll = 0;
            if rng.next_range(10) == 0 {
                self.mode = (rng.next_u31() & 3) as i32;
            }
        }
    }

    /// After a volley the board made: reset the timer, draw the next
    /// interval (`rand(50) + 150`), start the fire animation if any missile
    /// went out, then the animation step the update postponed.
    pub fn finish_volley(&mut self, fired: bool, rng: &mut MtRand) {
        self.fire_timer = 0;
        self.fire_interval = rng.next_range(50) as i32 + 150;
        if fired && self.fire_anim == 0 {
            self.fire_anim = 10;
        }
        self.animate();
    }

    /// §3.4 (`0x004daa00`): animation; strokes also move the alien.
    fn animate(&mut self) {
        // Kind 6 uses a 20-tick turn arc; other kinds use 10.
        let turn_mag = if self.kind == 6 { 20 } else { 10 };
        if self.last_vx > 0.0 && self.vx < 0.0 {
            self.turn = turn_mag;
        } else if self.last_vx < 0.0 && self.vx > 0.0 {
            self.turn = -turn_mag;
        }
        if self.turn > 0 {
            self.turn -= 1;
        } else if self.turn < 0 {
            self.turn += 1;
        }
        // Fire animation decrement (all kinds: `0x004daa00` line 38).
        if self.fire_anim > 0 {
            self.fire_anim -= 1;
            if self.fire_anim == 0 {
                self.anim = 0;
            }
        }
        if self.fire_anim > 0 {
            // Cel during fire animation, per kind.
            if self.kind == 6 {
                // Kind 6 ping-pong: 0→9→0 over 40 ticks.
                self.cel = if self.fire_anim > 20 {
                    9 - (self.fire_anim - 20) / 2
                } else {
                    (self.fire_anim - 1) / 2
                };
            } else if self.kind == 7 && self.invulnerable {
                self.cel = 10 - self.fire_anim;
            } else {
                self.cel = self.fire_anim;
            }
        } else if self.turn != 0 {
            // Turning, fire_anim == 0.
            if self.kind == 6 {
                // Kind 6: cel = 9 − |turn|/2 (0..9 symmetric).
                self.cel = 9 - self.turn.abs() / 2;
            } else if self.turn > 0 {
                self.cel = 9 - self.turn;
            } else {
                self.cel = self.turn + 10;
            }
        } else if self.kind == 6 {
            // Kind 6 normal swim (turn==0, fire_anim==0): simple
            // anim cycle 0..79, cel = anim/8 (0x004daa00).
            let inc = if self.vx < -8.0 || self.vx > 8.0 {
                2
            } else {
                1
            };
            self.anim = (self.anim + inc) % 80;
            self.cel = self.anim / 8;
        } else if matches!(self.kind, 5 | 7 | BOSS) || (-1.6..=1.6).contains(&self.vx) {
            self.anim += 1;
            if self.anim > 19 {
                self.anim = 0;
            }
            self.cel = self.anim / 2;
        } else {
            // Stroke (`0x004daa00`): the alien pulls back, then surges.
            self.anim += 1;
            let (sx, sy) = (self.vx / self.divisor, self.vy / self.divisor);
            let a = self.anim;
            if a < 7 {
                self.x -= sx * 0.5 * 0.5;
                self.y -= sy * 0.5 * 0.5;
                self.cel = a / 2;
            } else if a < 11 {
                self.x += sx * 0.5 * 1.5;
                self.y += sy * 0.5 * 1.5;
                self.cel = a / 2;
            } else if a < 40 {
                self.cel = 6;
                self.x += sx * 0.5;
                self.y += sy * 0.5;
            } else if a > 50 {
                self.cel = 0;
                self.anim = 0;
            } else {
                self.x += sx * 0.5;
                self.y += sy * 0.5;
                self.cel = (a - 50).abs() / 2;
            }
        }
        #[allow(clippy::float_cmp)]
        if self.vx != self.last_vx && self.vx != 0.0 && self.last_vx != 0.0 {
            self.last_vx = self.vx;
        }
    }

    /// The widget rect test (`Widget` slot 68 @ `0x0046e800`): the 160×160
    /// widget contains the point (integer, half-open).
    pub fn contains(&self, x: i32, y: i32) -> bool {
        let s = self.size();
        (self.widget_x..self.widget_x + s).contains(&x)
            && (self.widget_y..self.widget_y + s).contains(&y)
    }

    /// `Alien::Hit(cx, cy)` (`0x004fa6f0`): returns `Some(killed)` if hit.
    /// `rng` is needed for the effect shot and kind 7's panic dive.
    /// `shots` / `artifacts` are passed so the effect shot can be created
    /// at the spec-correct point (§4.2 step 4, before knockback) — this
    /// matters for kind 7 where the panic dive draws RNG after the shot.
    pub fn hit(
        &mut self,
        cx: i32,
        cy: i32,
        laser: i32,
        rng: &mut MtRand,
        shots: &mut Vec<Shot>,
        artifacts: &mut ArtifactPlan,
    ) -> Option<bool> {
        let (icx, icy) = (cx, cy);
        let (cx, cy) = (f64::from(cx), f64::from(cy));
        // The box is 160 for every kind, the 80-px mini included
        // (`DAT_005966d8`, boss.md#9, `static`).
        let size = 160.0;
        if !(self.x < cx && cx < self.x + size && self.y < cy && cy < self.y + size) {
            return None;
        }
        if self.cooldown > 0 {
            return None;
        }
        let s = self.divisor;
        // Kinds 5/6: 2·laser + 2, sideways knockback only.
        if matches!(self.kind, 5 | 6) {
            self.health -= f64::from(2 * laser + 2);
            if self.fire_anim == 0 {
                if cx < self.x + 60.0 {
                    self.vx = 3.0 * s;
                } else if cx > self.x + 100.0 {
                    self.vx = -3.0 * s;
                }
            }
            if self.health <= 0.0 {
                return Some(true);
            }
            self.cooldown = 10;
            return Some(false);
        }
        // Kind 7: 3·laser, 9-zone knockback, panic dive, heal when
        // submerged (alien-kind7.md §4.2).
        if self.kind == 7 {
            let dmg = f64::from(3 * laser);
            if self.invulnerable {
                self.health += dmg;
            } else {
                self.health -= dmg;
                // §4.2 step 4: effect shot before knockback/panic dive.
                // The RNG draw order matters — the panic dive's
                // `next_range(100)` must come after the shot's draws.
                add_effect_shot_with(shots, rng, icx - 40, icy - 40, 2, artifacts);
            }
            // 9-zone knockback with larger constants (3.5 diag, 4.0 axis).
            let (left, right) = (cx < self.x + 60.0, cx > self.x + 100.0);
            let (top, bottom) = (cy < self.y + 60.0, cy > self.y + 100.0);
            match (left, right, top, bottom) {
                (true, _, true, _) => {
                    self.vx = 3.5 * s;
                    self.vy = 3.5 * s;
                }
                (true, _, false, false) => self.vx = 4.0 * s,
                (true, _, _, true) => {
                    self.vx = 3.5 * s;
                    self.vy = -3.5 * s;
                }
                (false, false, true, _) => self.vy = 4.0 * s,
                (false, false, _, true) => self.vy = -4.0 * s,
                (_, true, true, _) => {
                    self.vx = -3.5 * s;
                    self.vy = 3.5 * s;
                }
                (_, true, false, false) => self.vx = -4.0 * s,
                (_, true, _, true) => {
                    self.vx = -3.5 * s;
                    self.vy = -3.5 * s;
                }
                _ => {}
            }
            // Panic dive (0x004fa997): if surfaced, health < 100, never
            // submerged, not VT → force submerge.  Does NOT change divisor.
            if !self.invulnerable && self.health < 100.0 && !self.has_submerged {
                self.invulnerable = true;
                self.has_submerged = true;
                self.fire_anim = 10;
                self.state_timer = rng.next_range(100) as i32;
            }
            if self.health <= 0.0 {
                return Some(true);
            }
            self.cooldown = 10;
            return Some(false);
        }
        // Kinds 1–3: 3·laser, 9-zone knockback.
        self.health -= f64::from(3 * laser);
        let (left, right) = (cx < self.x + 60.0, cx > self.x + 100.0);
        let (top, bottom) = (cy < self.y + 60.0, cy > self.y + 100.0);
        match (left, right, top, bottom) {
            (true, _, true, _) => {
                self.vx = 2.5 * s;
                self.vy = 2.5 * s;
            }
            (true, _, false, false) => self.vx = 3.0 * s,
            (true, _, _, true) => {
                self.vx = 2.5 * s;
                self.vy = -2.5 * s;
            }
            (false, false, true, _) => self.vy = 3.0 * s,
            (false, false, _, true) => self.vy = -3.0 * s,
            (_, true, true, _) => {
                self.vx = -2.5 * s;
                self.vy = 2.5 * s;
            }
            (_, true, false, false) => self.vx = -3.0 * s,
            (_, true, _, true) => {
                self.vx = -2.5 * s;
                self.vy = -2.5 * s;
            }
            _ => {}
        }
        if self.health <= 0.0 {
            return Some(true);
        }
        self.cooldown = 10;
        Some(false)
    }
}

/// A `Shot` (type 0x20, list `+0xd8`): click flashes and effect sparks.
/// Cosmetic, but its constructor draws RNG and its kind field is read
/// uninitialised in the original (see `Board::alloc_shot`).
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    /// `+0x160`
    pub kind: i32,
    /// `+0x164`: start delay.
    pub delay: i32,
    /// `+0x158`: age.
    pub age: i32,
    /// `+0x15c`: frame.
    pub frame: i32,
    /// `+0x168`: `r % 200 + 50` (or 255 for click shots).
    pub r: i32,
    pub widget_x: i32,
    pub widget_y: i32,
}

impl Shot {
    /// `Shot::Update` (`0x004f3d90`): true while alive.
    pub fn update(&mut self) -> bool {
        if self.delay != 0 {
            self.delay -= 1;
            return true;
        }
        self.age += 1;
        let limit = match self.kind {
            6 | 7 => {
                self.widget_y -= 2;
                0x27
            }
            0 => 0xe,
            2 => 0x1d,
            1 => 10,
            _ => {
                if self.r > 0x96 {
                    self.age += 1;
                }
                0x13
            }
        };
        let alive = self.age <= limit;
        self.frame = if self.kind == 0 {
            self.age
        } else {
            self.age / 2
        } - 1;
        alive
    }
}

/// `DeadAlien` (type 0x1a, list `+0x9c`): sinking corpse that spawns
/// debris bursts (RNG) for 125 ticks (`alien-sylvester.md#74-dead-alien`).
#[derive(Debug, Clone, PartialEq)]
pub struct DeadAlien {
    /// `+0x198`: lifetime (125 → 0).
    pub life: i32,
    pub widget_x: i32,
    pub widget_y: i32,
    pub kind: i32,
    /// `+0x158`: drawn mirrored (the alien faced right).
    pub facing_right: bool,
    /// `+0x188`: the alien's cel when it died.
    pub cel: i32,
    /// `+0x168`, `+0x160`: position.
    pub x: f64,
    pub y: f64,
    /// `+0x170`, `+0x178`: drift.
    pub vx: f64,
    pub vy: f64,
    /// `+0x190`: opacity, 1.0 → 0.
    pub fade: f64,
}

impl DeadAlien {
    /// `DeadAlien::DeadAlien` (`0x004eec10`). No RNG.
    pub fn new(ix: i32, iy: i32, cel: i32, kind: i32, facing_right: bool) -> Self {
        DeadAlien {
            life: 125,
            widget_x: ix,
            widget_y: iy,
            kind,
            facing_right,
            cel,
            x: f64::from(ix),
            y: f64::from(iy),
            vx: 0.0,
            vy: 0.0,
            fade: 1.0,
        }
    }

    /// The non-RNG part of `DeadAlien::Update` (`0x004f6050`), after the
    /// debris bursts: fade, drift and sink.
    pub fn drift(&mut self) {
        if self.life < 105 {
            self.fade -= 0.02;
            if self.fade < 0.0 {
                self.fade = 0.0;
            }
        }
        if self.vx <= 0.0 {
            self.vx += 0.03;
        } else {
            self.vx -= 0.03;
        }
        if self.vy < 2.0 {
            self.vy += 0.05;
        }
        // Explicit compares in the original's order.
        #[allow(clippy::manual_clamp)]
        if self.x > 490.0 {
            self.x = 490.0;
        }
        if self.x < -10.0 {
            self.x = -10.0;
        }
        // Kinds 5/6 lie on the floor: y ≤ 280 before the move
        // (alien-kind5.md#44).
        if matches!(self.kind, 5 | 6) && self.y > 280.0 {
            self.y = 280.0;
        }
        self.x += self.vx;
        self.y += self.vy;
        self.widget_x = self.x as i32;
        self.widget_y = self.y as i32;
    }
}

/// `Warp` (type 0x21, list `+0xf0`): the hole an alien arrives through.
/// Cosmetic, no RNG (`alien-sylvester.md#72-warp-hole`).
#[derive(Debug, Clone, PartialEq)]
pub struct Warp {
    /// `+0x15c`: 36 → −1.
    pub counter: i32,
    pub widget_x: i32,
    pub widget_y: i32,
}

impl Warp {
    /// `Warp::Warp(alien.ix + 30, alien.iy − 40)` (`0x004ecf00`).
    pub fn for_alien(a: &Alien) -> Self {
        Warp {
            counter: 36,
            widget_x: a.widget_x + 30,
            widget_y: a.widget_y - 40,
        }
    }

    /// `Warp::Update` (`0x004f3e70`): true while alive.
    pub fn update(&mut self) -> bool {
        if self.counter < 1 {
            return false;
        }
        self.counter -= 1;
        true
    }

    /// Animation frame (17 cels); ≥ 17 draws nothing.
    pub fn frame(&self) -> i32 {
        17 - self.counter / 2
    }
}

/// `EffectShot` (`0x005436f0`): only while fewer than 20 shots; one draw.
///
/// Deviation (implementation artifact): the original's Shot constructor
/// reads its kind field before setting it, and draws an extra `% 3` start
/// delay when the recycled heap block happened to hold kind 1 or 3+.
/// The intent is no delay (the field is set right after), so we never
/// draw it (`alien-sylvester.md#deviations`).
pub fn add_effect_shot(shots: &mut Vec<Shot>, rng: &mut MtRand, x: i32, y: i32, kind: i32) {
    add_effect_shot_with(shots, rng, x, y, kind, &mut ArtifactPlan::default());
}

/// Which effect shots of a tick get the original's stale start-delay draw.
/// The sim never makes it (see [`add_effect_shot`]); a differential harness
/// replaying a capture can, to keep everything after it in step. Empty by
/// default: no artifact draws.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArtifactPlan {
    /// One flag per effect shot made this tick, in order.
    pub delay_draws: Vec<bool>,
    /// When fish tie for an alien's attention (equal distance, or several
    /// in its eat box), the original takes the first in object-address
    /// order (`alien-sylvester.md#deviations`); the sim takes the first in
    /// list order. A replay can name the preferred fish's index in the prey
    /// list (guppies, then carnivores).
    pub eat_choice: Option<usize>,
    /// The same tie break for the boss's minis (boss.md#8): an index into
    /// the board's pet prey (pets, then fish pets).
    pub mini_choice: Option<usize>,
    /// The same tie break for a Bilaterus head's nearest-prey search
    /// (alien-kind8.md#5): on an exact distance tie, prefer this index into
    /// the board's Bilaterus prey list.
    pub worm_choice: Option<usize>,
    /// The same for a Bilaterus bite (alien-kind8.md#8): the original eats
    /// the first prey in the part's box in address order, the sim the first
    /// in list order. A replay can give, for each bite this tick whose box
    /// holds prey (in bite order), the rank within the box (sim list order)
    /// of the prey to eat; each bite uses up one entry, 0 is the sim's pick.
    pub worm_bites: Vec<usize>,
    /// Walter's glove hitting several objects in one tick walks them in
    /// heap-address order in the original (`pet-walter.md#deviations`); the
    /// sim walks guppies, carnivores, then fish pets. A replay can reverse
    /// that order (`true`) when the capture's pushes say so.
    pub glove_reversed: bool,
    /// The Destructor's PickTarget walks the master set in heap-address
    /// order, so an exact distance tie (two fish at the same spot) goes to
    /// the earlier one in address order (`alien-kind5.md#61`). The sim takes
    /// the earlier in list order; a replay can make ties go to the later.
    pub volley_ties_last: bool,
    /// Not an artifact: a recording whose recorder patched the boss's
    /// wave-summon kind (`tools/orig_mem.py summon=K`, boss.md#7). The
    /// summon still makes its `rand(6)` draw; this kind replaces the result.
    pub summon_kind: Option<i32>,
    /// Effect shots made so far this tick.
    pub made: usize,
}

/// [`add_effect_shot`] following `plan`.
pub fn add_effect_shot_with(
    shots: &mut Vec<Shot>,
    rng: &mut MtRand,
    x: i32,
    y: i32,
    kind: i32,
    plan: &mut ArtifactPlan,
) {
    if shots.len() >= 20 {
        return;
    }
    let mut delay = 0;
    if plan.delay_draws.get(plan.made).copied().unwrap_or(false) {
        delay = rng.next_range(3) as i32;
    }
    plan.made += 1;
    let r = rng.next_range(200) as i32 + 50;
    shots.push(Shot {
        kind,
        delay,
        age: 0,
        frame: 0,
        r,
        widget_x: x,
        widget_y: y,
    });
}
