//! The Breeder (`Sexy::Breeder`, type `0x0a`, board list `+0xc0`). Spec:
//! `docs/re/objects/breeder.md`.
//!
//! A direct `GameObject` subclass (like `Starcatcher` and `Guppycruncher`),
//! **not** a `Fish`. Eats food pellets and spawns baby guppies periodically.
//! Replaces the guppy buy for the tank 4 economy.

use sexy_core::rand::MtRand;

use crate::food::Food;

#[derive(Debug, Clone, PartialEq)]
pub struct Breeder {
    /// `+0x158`, `+0x160`, `+0x168`, `+0x170`
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    /// `+0x180`: speed divisor (2.0).
    pub divisor: f64,
    /// `+0x9c`: hunger (decrements by 1 per tick when no aliens present).
    pub hunger: i32,
    /// `+0xa0`: colour fade counter.
    pub fade: i32,
    /// Whether fading toward hungry (true) or recovering (false).
    pub fade_to_hungry: bool,
    /// `+0x178`: patrol direction (1 or -1). Used by modes 5–9 (patrol).
    pub patrol_dir: i32,
    /// `+0x1b0`: swim mode (0–9).
    pub mode: i32,
    /// `+0x1b8`: mode-reroll timer (fires when > 20, 21-tick cycle).
    pub reroll_timer: i32,
    /// `+0x1c0`: animation frame (cosmetic, but affects modes 3/4 branching).
    pub anim: i32,
    /// `+0x1a0`: stage (dead fish kind = stage + 10).
    pub stage: i32,
    /// `+0x1a4`: growth counter (preset to 2 at level start).
    pub growth: i32,
    /// `+0x1a8`: growth threshold (pellets needed per stage, [4..8]).
    /// Re-drawn from app RNG on each stage advance.
    pub growth_needed: i32,
    /// `+0x1ac`: stage-advance pulse timer (cosmetic, 9→0).
    pub pulse_timer: i32,
    /// Spawn interval (offset uncertain, `static`).
    pub spawn_interval: i32,
    /// Spawn counter (offset uncertain, `static`).
    pub spawn_counter: i32,
    /// `+0x1d8`: vy-damp timer (Rhubarb sets to 50).
    pub damp_timer: i32,
    /// `+0x1b4`: mode timer (0→40 cycle, resets in swim_modes).
    pub mode_timer: i32,
    /// `+0x1bc`: animation sub-counter (cosmetic).
    pub anim_c: i32,
    /// `+0x1c4`: animation cel (cosmetic).
    pub cel: i32,
    /// `+0x1c8`: turn timer, ±20 → 0 (cosmetic).
    pub turn: i32,
    /// `+0x1cc`: eat animation countdown (cosmetic).
    pub eat: i32,
    /// `+0x188`: the last non-zero vx (cosmetic: picks the mirror).
    pub facing: f64,
    /// `+0x90`: the crosshair counter (0..19) while a missile is on it.
    pub crosshair: i32,
    pub widget_x: i32,
    pub widget_y: i32,
    /// The shadow's floor y (cosmetic).
    pub shadow_y: i32,
    /// `+0x94` set: it has a shadow. `Board::AddShadow` (`0x00544370`)
    /// makes none while the board holds 40 (`sim/board.md#shadows`).
    pub shadow: bool,
    /// `+0x98`: the id of the missile homing on this Breeder.
    pub missile: Option<u32>,
}

/// What a Breeder's update asks the board to do.
#[derive(Debug, Default)]
pub struct BreederOut {
    /// Ate food `i` (removed).
    pub ate_food: Option<usize>,
    /// Starved: die (sound, corpse).
    pub died: bool,
    /// Position and vx when it died.
    pub died_at: (f64, f64, f64),
    /// Stage advance happened; value is the new stage (1 or 2).
    pub stage_up: Option<i32>,
}

impl Breeder {
    /// `Board::BuyBreeder` (`0x005470a0`, breeder.md#shop-purchase): x
    /// `r % 520 + 20`, a y draw `r % 265 + 105` that is then overwritten,
    /// the 6 ctor draws, then the drop-in: vy `r % 5 + 18`, y 30.0 and the
    /// vy-damp timer `r % 10 + 45`. The shadow draw follows (in the board).
    pub fn bought(rng: &mut MtRand) -> Self {
        let x = rng.next_range(520) as i32 + 20;
        rng.next_range(265);
        let b = Self::init(rng);
        let vy = f64::from(rng.next_range(5) + 18);
        let damp_timer = rng.next_range(10) as i32 + 45;
        Breeder {
            x: f64::from(x),
            y: 30.0,
            vy,
            damp_timer,
            widget_x: x,
            widget_y: 30,
            growth: 0,
            ..b
        }
    }

    /// The 6 ctor draws shared by level_start and bought.
    ///
    /// `Breeder::Init` (`0x004dcbf0`): 5 app-RNG draws, then
    /// `Breeder::Breeder` (`0x004ee530`): 1 app-RNG draw.
    /// See `breeder.md#constructor-rng-draws`.  `confirmed`.
    fn init(rng: &mut MtRand) -> Self {
        let b = Self::init_draws(rng);
        // Breeder::Breeder (5-param) — 1 draw:
        let spawn_interval = rng.next_range(400) as i32 + 1000; // #6: r%400+1000
        Breeder {
            spawn_interval,
            ..b
        }
    }

    /// `Breeder::Init` (`0x004dcbf0`): 5 app-RNG draws.
    fn init_draws(rng: &mut MtRand) -> Self {
        let facing = rng.next_u31() & 1; // #1: r & 1 → vx dir
        let div_idx = rng.next_range(3) as usize; // #2: r % 3 → divisor
        let hunger = rng.next_range(200) as i32 + 400; // #3: r % 200 + 400
        let growth_needed = (rng.next_u31() & 1) as i32 + 4; // #4: (r&1)+4
        let mode = rng.next_range(10) as i32; // #5: r % 10

        let divisor = [2.0, 1.8, 1.6][div_idx];
        // Draw #1 sets vx direction: 0 → left (by analogy with
        // Fish::Init). `static` (the facing convention is from Die decomp,
        // but the initial vx magnitude is a guess).
        let vx = if facing == 0 { -0.1 } else { 0.0 };

        Breeder {
            x: 0.0,
            y: 0.0,
            vx,
            vy: 0.0,
            divisor,
            hunger,
            fade: 0,
            fade_to_hungry: false,
            patrol_dir: 1,
            mode,
            reroll_timer: 0,
            anim: 0,
            stage: 0,
            growth: 0,
            growth_needed,
            pulse_timer: 0,
            spawn_interval: 0,
            spawn_counter: 0,
            damp_timer: 0,
            // `Breeder::Init` presets the mode timer to 40, so a patrol mode
            // steps on the first update (breeder.md#constructor-rng-draws).
            mode_timer: 40,
            anim_c: 0,
            cel: 0,
            turn: 0,
            eat: 0,
            // `Breeder::Init` sets `+0x188` to ±1.0 by draw #1.
            facing: if facing == 0 { -1.0 } else { 1.0 },
            crosshair: 0,
            widget_x: 0,
            widget_y: 0,
            shadow_y: 410,
            shadow: true,
            missile: None,
        }
    }

    /// Angie's revival (`0x00547270` → 4-arg ctor `0x004ee5c0`,
    /// breeder.md#revival): `Breeder::Init` (5 draws), vx and facing ±1.0,
    /// the stage, then the spawn interval `r % 400 + 1000` (stages 0, 1)
    /// or `r % 200 + 800` (stage 2). The shadow draw follows (in the board).
    pub fn revived(x: i32, y: i32, stage: i32, right: bool, rng: &mut MtRand) -> Self {
        let b = Self::init_draws(rng);
        let spawn_interval = if stage <= 1 {
            rng.next_range(400) as i32 + 1000
        } else {
            rng.next_range(200) as i32 + 800
        };
        Breeder {
            x: f64::from(x),
            y: f64::from(y),
            vx: if right { 1.0 } else { -1.0 },
            facing: if right { 1.0 } else { -1.0 },
            stage,
            spawn_interval,
            widget_x: x,
            widget_y: y,
            ..b
        }
    }

    /// Level start (`0x005471e0`): one breeder at a random position (2 draws),
    /// then 6 ctor draws, then shadow. `confirmed` (breeder.md, PE analysis).
    pub fn level_start(rng: &mut MtRand) -> Self {
        let x = rng.next_range(520) as i32 + 20;
        let y = rng.next_range(265) as i32 + 105;
        let b = Self::init(rng);
        let mut b = Breeder {
            x: f64::from(x),
            y: f64::from(y),
            widget_x: x,
            widget_y: y,
            growth: 2,
            ..b
        };
        // Shadow draw.
        b.shadow_y = rng.next_range(5) as i32 + 410;
        b
    }

    /// `Breeder::Update` (`0x004f4180`, ~3780 bytes to `0x4f5043`), first
    /// part: hunger, then the food chase / Gumbo lure / swim modes.
    ///
    /// The board then runs the eat handler's draws (slurp, stage advance),
    /// [`Breeder::timers`] (re-roll and spawn counter), the spawn itself,
    /// and [`Breeder::motion`], in that order (breeder.md#guppy-spawning).
    ///
    /// Food chase and swim modes are mutually exclusive (same as guppy):
    /// when hungry (hunger < 500) with food present (and no Gus), the
    /// breeder chases food (steer_to with mode_timer >= 3 threshold + eat
    /// check every tick). Otherwise, swim modes run (guppy-identical:
    /// modes 0–4 and patrol 5–9, 40-tick mode_timer threshold).
    ///
    /// `traced` (tank4-1_full_01).
    pub fn behave(
        &mut self,
        has_aliens: bool,
        food_blocked: bool,
        lure: Option<(i32, i32)>,
        foods: &[Food],
    ) -> BreederOut {
        let mut out = BreederOut::default();

        // Hunger fade.
        if self.fade > 0 {
            if self.fade_to_hungry {
                self.fade += 1;
                if self.fade > 5 {
                    self.fade = 0;
                }
            } else {
                self.fade -= 1;
            }
        }
        // Hunger countdown (no aliens gate).
        if !has_aliens {
            self.hunger -= 1;
            if self.hunger == 304 {
                self.fade_to_hungry = true;
                self.fade = 1;
            } else if self.hunger < -1000 {
                self.hunger = -1000;
            }
        }

        // Starving check.
        if self.hunger <= 0 {
            out.died = true;
            out.died_at = (self.x, self.y, self.vx);
        }

        // Pulse timer (cosmetic, +0x1ac): 9→0 after a stage advance.
        if self.pulse_timer > 0 {
            self.pulse_timer -= 1;
        }

        // Food chase or swim modes (mutually exclusive, like guppy).
        // With Gus first in the alien list, breeders leave food to him
        // (`0x004f13e5`, same gate as guppies). `traced` (tank4-1_full_01).
        // With only a Bilaterus in, no chase either (`0x004f13cb`: empty
        // `+0xb8`). `traced` (tank_4_pets).
        let chasing = if self.hunger < 500 && !food_blocked {
            self.chase_food(foods, &mut out)
        } else {
            false
        };
        // Gumbo's lure (`0x4f4376`, breeder.md#gumbo): with an alien in,
        // a breeder that isn't chasing food heads for his lantern instead
        // of swimming its mode. `static`.
        match lure {
            Some((gx, gy)) if !chasing && has_aliens => self.steer_to_lantern(gx, gy),
            _ if !chasing => self.swim_modes(),
            _ => {}
        }

        out
    }

    /// Timer increments (`0x4f4c5f`), the 21-tick re-roll, then the guppy
    /// spawn routine's counter (`0x004f4030`, breeder.md#guppy-spawning):
    /// returns where to spawn a guppy this tick. Stage 0 never counts; the
    /// advance to stage 1 set the counter to 900 earlier in the same update,
    /// so this tick's increment makes it 901. With an alien or a Bilaterus
    /// in, the counter doesn't move. The counter is reset before the
    /// checker `0x004d6bd0`, which always passes in Adventure.
    /// `traced` (`tank4_1_guppy_spawn`).
    pub fn timers(&mut self, has_aliens: bool, rng: &mut MtRand) -> Option<(i32, i32)> {
        self.mode_timer += 1;
        self.reroll(rng);
        if has_aliens || self.stage < 1 {
            return None;
        }
        self.spawn_counter += 1;
        if self.spawn_counter < self.spawn_interval {
            return None;
        }
        self.spawn_counter = 0;
        // The integer widget position (`+0x30`/`+0x34`), not the doubles.
        Some((self.widget_x + 5, self.widget_y + 10))
    }

    /// The rest of `Breeder::Update` after the spawn: damp, drift, clamps,
    /// sinking bubbles, wall deceleration, animation, integrate.
    pub fn motion(&mut self, rng: &mut MtRand) {
        // Damp timer (Rhubarb fling: vy decays, `0x4f4d0e`).
        if self.damp_timer > 0 {
            self.vy *= 0.9;
            self.damp_timer -= 1;
        }

        // Drift by vx bucket (same as guppy, `0x4f4d30`).
        self.drift_by_vx_bucket();

        // Y clamp: floor (`0x4f4dd8`, field `+0x190`).
        // 370.0 — same as the fish floor (bounds[3]).
        // `traced` (tank4-1_full_01, tick 2478: y settles at 371.75 = 370 + 3.5/2).
        if self.y > 370.0 {
            self.y = 370.0;
        }
        // Sinking in after a drop (`0x4f4e49`): while the damp timer is
        // above 30 and vy > 0, bubbles (`r % 1` above 40, else `r % 2`;
        // on 0 two `r % 30` positions). The ceiling clamp only applies
        // when not sinking (breeder.md#per-tick-update).
        if self.damp_timer > 0 && self.vy > 0.0 {
            if self.damp_timer > 30 {
                let n = if self.damp_timer > 40 { 1 } else { 2 };
                if rng.next_u31().is_multiple_of(n) {
                    rng.next_range(30);
                    rng.next_range(30);
                }
            }
        } else if self.y < 95.0 {
            self.y = 95.0;
        }

        // X clamp (`0x4f4df8`, fields `+0x194`/`+0x19c`).
        self.x = self.x.clamp(10.0, 540.0);

        // Wall deceleration (`0x4f4f60`–`0x4f4fd1`): two separate checks on
        // the clamped, not yet integrated `x`, 5 px inside the clamp.
        // No floor step (breeder.md#wall-deceleration).
        if self.x > 535.0 && self.vx > 0.1 {
            self.vx -= 0.1;
        }
        if self.x < 15.0 && self.vx < -0.1 {
            self.vx += 0.1;
        }

        self.animate();

        // Integrate (`0x4f4fda`).
        self.x += self.vx / self.divisor;
        self.y += self.vy / self.divisor;
        self.widget_x = self.x as i32;
        self.widget_y = self.y as i32;
    }

    /// Animation (`0x004dd000`, breeder.md#drawing), cosmetic: the fish
    /// turn/eat/swim cel picker on `turn`, `eat`, `anim_c` and `cel`, the
    /// facing update and the crosshair counter. The pulse countdown in the
    /// same function is done earlier in `update`. `static`.
    fn animate(&mut self) {
        if self.facing > 0.0 && self.vx < 0.0 {
            self.turn = 20;
        } else if self.facing < 0.0 && self.vx > 0.0 {
            self.turn = -20;
        }
        if self.turn != 0 {
            self.turn -= self.turn.signum();
            if self.eat != 0 {
                self.eat -= 1;
            }
        }
        if self.turn > 0 {
            self.cel = 9 - self.turn / 2;
        } else if self.turn < 0 {
            self.cel = self.turn / 2 + 9;
        } else if self.eat > 0 {
            self.eat -= 1;
            self.cel = 9 - self.eat / 2;
        } else {
            self.anim_c += if self.anim < 2 { 1 } else { 2 };
            if self.anim_c > 19 {
                self.anim_c = 0;
            }
            self.cel = self.anim_c / 2;
        }
        #[allow(clippy::float_cmp)]
        if self.vx != self.facing && self.vx != 0.0 && self.facing != 0.0 {
            self.facing = self.vx;
        }
        if self.missile.is_some() {
            self.crosshair = (self.crosshair + 1) % 20;
        }
    }

    /// Steer toward Gumbo's widget `(gx, gy)`: the guppy's lure rule
    /// (`fish.rs`), centre `(x + 40, y + 40)`, ceiling `+0x198` = 95, speed
    /// bucket `+0x1c0` (breeder.md#gumbo).
    fn steer_to_lantern(&mut self, gx: i32, gy: i32) {
        let (cx, cy) = (self.x + 40.0, self.y + 40.0);
        let (gx, gy) = (f64::from(gx), f64::from(gy));
        for (hi, lo, step) in [(50.0, 30.0, 1.3), (45.0, 35.0, 0.2), (40.0, 40.0, 0.05)] {
            if cx > gx + hi {
                if self.vx > -4.0 {
                    self.vx -= step;
                }
                break;
            } else if cx < gx + lo {
                if self.vx < 4.0 {
                    self.vx += step;
                }
                break;
            }
        }
        if cy > gy + 25.0 {
            if self.vy > -3.0 {
                self.vy -= 1.0;
            }
        } else if cy < gy + 15.0 {
            if self.vy < 4.0 {
                self.vy += 1.3;
            }
        } else if cy > gy + 20.0 {
            if self.vy > -3.0 {
                self.vy -= 0.5;
            }
        } else if cy < gy + 20.0 && self.vy < 4.0 {
            self.vy += 0.7;
        }
        if self.widget_y <= 95 && self.vy < 0.0 {
            self.vy = 0.0;
        }
        if self.anim < 5 {
            self.anim += 1;
        }
    }

    /// Swim-mode reroll (`0x4f4c5d`, in Update before the damp step): every
    /// 21 ticks `r % 10`; on 0, or with mode −1, a new mode `r % 9 + 1`.
    /// `traced` (tank4-1_full_01, tank4-4_pairs_01).
    fn reroll(&mut self, rng: &mut MtRand) {
        self.reroll_timer += 1;
        if self.reroll_timer > 20 {
            self.reroll_timer = 0;
            if rng.next_range(10) == 0 || self.mode == -1 {
                self.mode = rng.next_range(9) as i32 + 1;
            }
        }
    }

    /// Food chase (same structure as `Fish::chase_food`): steer toward the
    /// nearest edible food every 3 ticks, eat check every tick. Returns
    /// true when a food target exists. `traced` (tank4-1_full_01).
    fn chase_food(&mut self, foods: &[Food], out: &mut BreederOut) -> bool {
        let target = self.find_food(foods);
        if target.is_none() {
            return false;
        }
        // The steering centre is `(x + 40, y + 45)`, against the food's
        // `widget + 20` (`0x004f0880`, breeder.md#food-chase).
        let fx = (self.x + 40.0) as i32;
        let fy = (self.y + 45.0) as i32;
        if self.mode_timer >= 3 {
            self.mode_timer = 0;
            let f = &foods[target.unwrap()];
            let (tx, ty) = (f.widget_x + 20, f.widget_y + 20);
            self.steer_to(fx, fy, tx, ty);
        }
        self.eat_check(foods, out);
        true
    }

    /// Find the nearest edible food pellet. `traced` (tank4-1_full_01).
    fn find_food(&self, foods: &[Food]) -> Option<usize> {
        let mut best = 100_000_000;
        let mut found = None;
        for (i, f) in foods.iter().enumerate() {
            if f.delay > 0 || f.kind == 2 {
                continue;
            }
            let dx = (f64::from(f.widget_x + 20) - (self.x + 40.0)) as i32;
            let dy = (f64::from(f.widget_y + 20) - (self.y + 40.0)) as i32;
            let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if d < best {
                best = d;
                found = Some(i);
            }
        }
        found
    }

    /// Steer toward (tx, ty). Same hunger-dependent constants and bands
    /// as `Fish::steer_to` (`0x004f0880`).
    fn steer_to(&mut self, fx: i32, fy: i32, tx: i32, ty: i32) {
        let hungry = self.hunger <= 300;
        let (big, mid, cap) = if hungry {
            (1.3, 0.2, 4.0)
        } else {
            (1.0, 0.1, 3.0)
        };
        let (fd, nd, dcap, fu, nu, ucap) = if hungry {
            (1.0, 0.5, -3.0, 1.3, 0.7, 4.0)
        } else {
            (0.6, 0.3, -2.0, 1.0, 0.5, 3.0)
        };
        let (dec, inc) = if fx > tx + 8 {
            (Some(big), None)
        } else if fx < tx - 8 {
            (None, Some(big))
        } else if fx > tx + 4 {
            (Some(mid), None)
        } else if fx < tx - 4 {
            (None, Some(mid))
        } else if fx > tx {
            (Some(0.05), None)
        } else if fx < tx {
            (None, Some(0.05))
        } else {
            (None, None)
        };
        if let Some(d) = dec
            && -cap < self.vx
        {
            self.vx -= d;
        }
        if let Some(i) = inc
            && cap > self.vx
        {
            self.vx += i;
        }
        // Y bands 6 / 6 / 0 / 0, as for the guppy.
        if fy > ty + 6 {
            if dcap < self.vy {
                self.vy -= fd;
            }
        } else if fy < ty - 6 {
            if ucap > self.vy {
                self.vy += fu;
            }
        } else if fy > ty {
            if dcap < self.vy {
                self.vy -= nd;
            }
        } else if fy < ty && ucap > self.vy {
            self.vy += nu;
        }
    }

    /// Eat check: eat the first edible food whose bite box contains the
    /// breeder's float centre (`x + 40`, `y + 40`).  The box uses the
    /// food's **widget position** (after inline sync in `Food::Update`).
    /// `traced` (tank4-1_full_01, tick 2298: boundary).
    fn eat_check(&mut self, foods: &[Food], out: &mut BreederOut) {
        let cx = self.x + 40.0;
        let cy = self.y + 40.0;
        let bite_idx = foods.iter().position(|f| {
            if f.delay > 0 || f.kind == 2 {
                return false;
            }
            let (wx, wy) = (f64::from(f.widget_x), f64::from(f.widget_y));
            wx < cx && cx < wx + 40.0 && wy + 5.0 < cy && cy < wy + 40.0
        });
        if let Some(i) = bite_idx {
            let was_hungry = self.hunger < 301 && self.fade == 0;
            // Food-level table (same as guppies): level 0 +500 cap 800
            // growth 1; level 1 +700 cap 1000 growth 2; level 2 +1100
            // cap 1400 growth 3. `traced` (tank4-1_full_01).
            let (gain, cap, growth) = match foods[i].level {
                0 => (500, 800, 1),
                1 => (700, 1000, 2),
                _ => (1100, 1400, 3),
            };
            self.hunger = (self.hunger + gain).min(cap);
            self.growth += growth;
            // Stage advance (`0x004e4600`): growth reaches the threshold
            // and the stage is below 2. The board makes the RNG draws for
            // the new stage after the slurp draw (`stage_up`).
            if self.growth >= self.growth_needed && self.stage < 2 {
                self.stage += 1;
                self.growth = 0;
                self.pulse_timer = 9;
                out.stage_up = Some(self.stage);
            }
            if was_hungry && !(self.hunger < 301 && self.fade == 0) {
                self.fade_to_hungry = false;
                self.fade = 5;
            }
            out.ate_food = Some(i);
            if self.eat == 0 {
                self.eat = 8;
            }
            return;
        }
        // Mouth open near a pellet (`0x004ee850`, cosmetic): the centre
        // within (wx − 15, wx + 55) × (wy, wy + 45). `static`.
        if self.eat == 0
            && foods.iter().any(|f| {
                let (wx, wy) = (f64::from(f.widget_x), f64::from(f.widget_y));
                f.delay == 0 && wx - 15.0 < cx && cx < wx + 55.0 && wy < cy && cy < wy + 45.0
            })
        {
            self.eat = 20;
        }
    }

    /// Swim modes 0–9: identical to guppy (`Fish::swim_modes`).
    /// `0x4f47bb`–`0x4f4c59` in `Breeder::Update`.
    fn swim_modes(&mut self) {
        match self.mode {
            m if m > 4 => self.patrol(),
            0 => {
                if self.damp_timer == 0 {
                    self.vy = 0.5;
                }
                if self.mode_timer >= 40 {
                    self.mode_timer = 0;
                    if self.vx > 0.5 {
                        self.vx -= 0.5;
                    } else if self.vx < -0.5 {
                        self.vx += 0.5;
                    }
                    self.anim = self.vx.abs() as i32;
                }
                self.y -= 0.25 / self.divisor;
            }
            1 | 2 => {
                if self.damp_timer == 0 {
                    self.vy = -0.5;
                }
                if self.mode_timer >= 40 {
                    self.mode_timer = 0;
                    let target = if self.mode == 1 { 1.0 } else { -1.0 };
                    if self.vx > target {
                        self.vx -= 1.0;
                    } else if self.vx < target {
                        self.vx += 1.0;
                    }
                    self.anim = self.vx.abs() as i32;
                }
                self.y -= 0.5 / self.divisor;
            }
            3 | 4 => {
                if self.mode_timer >= 40 {
                    self.mode_timer = 0;
                    let target = if self.mode == 3 { -1.0 } else { 1.0 };
                    if self.vx > target {
                        self.vx -= 1.0;
                    } else if self.vx < target {
                        self.vx += 1.0;
                    }
                    if self.vy > 3.0 {
                        self.vy -= 1.0;
                    } else if self.vy < 3.0 {
                        self.vy += 1.0;
                    }
                    if self.anim > 4 {
                        self.anim -= 1;
                    } else if self.vy < 4.0 {
                        self.anim += 1;
                    }
                }
                if self.y > 240.0 {
                    self.mode = 0;
                }
            }
            _ => {}
        }
    }

    /// Patrol (modes 5–9), identical to guppy.
    fn patrol(&mut self) {
        if self.damp_timer == 0 {
            self.vy = if self.y < 115.0 { -0.1 } else { -0.5 };
        }
        if self.mode_timer < 40 {
            return;
        }
        self.mode_timer = 0;
        match self.patrol_dir {
            1 => {
                self.vx += if self.vx < 0.0 { 2.0 } else { 1.0 };
                self.anim = self.vx.abs() as i32;
                if self.x > 250.0 {
                    self.patrol_dir = -1;
                    self.vx -= 2.0;
                }
            }
            -1 => {
                self.vx -= if self.vx > 0.0 { 2.0 } else { 1.0 };
                self.anim = self.vx.abs() as i32;
                if self.x < 175.0 {
                    self.patrol_dir = 1;
                    self.vx += 2.0;
                }
            }
            _ => {}
        }
    }

    /// Exact-equality buckets on `vx` (reproduced deliberately, same as guppy).
    fn drift_by_vx_bucket(&mut self) {
        #[allow(clippy::float_cmp)]
        {
            if self.vx == 0.0 {
                self.y += 1.0 / self.divisor;
            }
            if self.vx == 1.0 {
                self.y += 0.75 / self.divisor;
            }
            if self.vx == 2.0 {
                self.y += 0.5 / self.divisor;
            }
            if self.vx == 3.0 {
                self.y += 0.25 / self.divisor;
            }
        }
    }
}
