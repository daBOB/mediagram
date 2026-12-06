//! Plays one whole game with bots for the simulator: setup (R7, R25–R27), then turns until one player is left
//! or the round limit. Time is counted from assumed think times per decision, so game length can be compared.

use std::collections::BTreeSet;
use std::sync::Arc;

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::bots::{Bot, Style, STYLES};
use super::numbers::Rules;
use super::shape::region_order;
use super::{table::Table, world::World, Seat};

/// Seconds a player takes per decision, assumed until a test night measures them.
#[derive(Debug, Clone, Copy)]
pub struct Think {
    /// Claiming a territory in setup.
    pub claim: f64,
    /// Placing armies on one territory, or trading a set.
    pub place: f64,
    /// Picking a new attack: from where, to where.
    pub attack: f64,
    /// One roll of the dice, shown on the TV.
    pub roll: f64,
    /// Moving into a captured territory.
    pub occupy: f64,
    /// The fortify move, or passing it.
    pub fortify: f64,
}

/// The assumed think times.
pub const THINK: Think = Think { claim: 4.0, place: 4.0, attack: 5.0, roll: 2.5, occupy: 3.0, fortify: 5.0 };

/// A game that runs this many rounds is stopped and counted as one with no end.
pub const MAX_ROUNDS: u32 = 300;

/// What one game came to.
#[derive(Debug, Clone)]
pub struct Record {
    /// Each player's style, by seat.
    pub styles: Vec<Style>,
    /// Full rounds played.
    pub rounds: u32,
    /// Minutes until the first turn.
    pub setup_minutes: f64,
    /// Minutes in all, setup included.
    pub minutes: f64,
    /// `None` when the round limit stopped the game.
    pub winner: Option<Seat>,
    /// Who took the first turn.
    pub first: Seat,
    /// Per region, in the order of the shape table: the first player to hold all of it after a turn, and the round.
    pub first_holder: Vec<Option<(Seat, u32)>>,
    /// Per region, in the same order: rounds that began with someone holding all of it.
    pub held_rounds: Vec<u32>,
    /// Per player: the minute it lost its last territory.
    pub out_at_minute: Vec<Option<f64>>,
    /// Sets traded by everyone.
    pub sets_traded: u16,
    /// The most armies seen on one territory.
    pub most_armies: u16,
}

struct Game {
    t: Table,
    bots: Vec<Bot>,
    rng: StdRng,
    /// Seconds played.
    clock: f64,
    rec: Record,
    regions: Vec<usize>,
}

/// Plays a game for `players` seats, one bot each with a style drawn from `seed`.
pub fn play(seed: u64, players: usize, world: Arc<World>, rules: Rules) -> Record {
    let mut rng = StdRng::seed_from_u64(seed);
    let bots: Vec<Bot> = (0..players).map(|_| Bot { style: STYLES[rng.random_range(0..STYLES.len())], house: false }).collect();
    let t = Table::new(world, players, rules, &mut rng);
    let regions = region_order(&t.world);
    let rec = Record {
        styles: bots.iter().map(|b| b.style).collect(),
        rounds: 0, setup_minutes: 0.0, minutes: 0.0, winner: None, first: 0,
        first_holder: vec![None; regions.len()], held_rounds: vec![0; regions.len()],
        out_at_minute: vec![None; players], sets_traded: 0, most_armies: 0,
    };
    let mut g = Game { t, bots, rng, clock: 0.0, rec, regions };
    let mut seat = g.setup();
    g.rec.first = seat;
    g.rec.setup_minutes = g.clock / 60.0;
    while g.t.winner().is_none() && g.rec.rounds < MAX_ROUNDS {
        g.turn(seat);
        g.watch_regions();
        let next = g.t.next_seat(seat);
        if next <= seat {
            g.rec.rounds += 1;
            for (i, &r) in g.regions.iter().enumerate() {
                g.rec.held_rounds[i] += u32::from(g.holder(r).is_some());
            }
        }
        seat = next;
    }
    (g.rec.winner, g.rec.minutes, g.rec.sets_traded) = (g.t.winner(), g.clock / 60.0, g.t.sets_traded);
    g.rec
}

impl Game {
    /// Claims and first armies; returns who takes the first turn (R7–R8, R26–R27).
    fn setup(&mut self) -> Seat {
        let players = self.bots.len();
        let first = self.rng.random_range(0..players) as Seat;
        let order: Vec<Seat> = (0..players).map(|i| ((usize::from(first) + i) % players) as Seat).collect();
        if self.t.neutral.is_none() {
            for &s in order.iter().cycle() {
                if self.t.all_claimed() {
                    break;
                }
                let land = self.bots[usize::from(s)].claim(&self.t, s, &mut self.rng);
                self.t.claim(s, land).expect("a bot claims a free territory");
                self.clock += THINK.claim;
            }
        }
        while order.iter().any(|&s| self.t.reserve[usize::from(s)] > 0) {
            for &s in &order {
                let bot = self.bots[usize::from(s)];
                let own = if self.t.neutral.is_some() { 2 } else { 1 };
                for _ in 0..own.min(self.t.reserve[usize::from(s)]) {
                    self.t.place(s, bot.place(&self.t, s), 1).expect("a bot places on its own territory");
                    self.clock += THINK.place;
                }
                if let Some(land) = bot.neutral(&self.t, s).filter(|_| self.t.reserve[2] > 0) {
                    self.t.place_neutral(s, land).expect("a bot places on a neutral territory");
                    self.clock += THINK.place;
                }
            }
        }
        first
    }

    fn turn(&mut self, seat: Seat) {
        let bot = self.bots[usize::from(seat)];
        self.t.begin_turn(seat);
        self.trade_and_place(seat, bot);
        let mut picked = None;
        while let Some((from, to, dice)) = bot.attack(&self.t, seat) {
            self.clock += THINK.roll + if picked == Some((from, to)) { 0.0 } else { THINK.attack };
            picked = Some((from, to));
            let b = self.t.attack(seat, from, to, dice, &mut self.rng).expect("a bot attacks legally");
            if b.captured {
                self.t.occupy(bot.occupy(&self.t)).expect("a bot moves in legally");
                self.clock += THINK.occupy;
                picked = None;
            }
            if let Some(out) = b.eliminated.filter(|&o| Some(o) != self.t.neutral) {
                self.rec.out_at_minute[usize::from(out)] = Some(self.clock / 60.0);
            }
            self.trade_and_place(seat, bot);
            if self.t.winner().is_some() {
                return;
            }
        }
        self.clock += THINK.fortify;
        if let Some((from, to, armies)) = bot.fortify(&self.t, seat) {
            self.t.fortify(seat, from, to, armies).expect("a bot fortifies legally");
        }
        self.t.end_turn(seat, &mut self.rng).expect("a bot ends its turn legally");
        self.rec.most_armies = self.rec.most_armies.max(self.t.armies.iter().copied().max().unwrap_or(0));
    }

    /// Sets the bot trades, then every army in the reserve, one decision per territory it goes to.
    fn trade_and_place(&mut self, seat: Seat, bot: Bot) {
        while let Some(picks) = bot.trade(&self.t, seat) {
            self.t.trade(seat, picks).expect("a bot trades a set");
            self.clock += THINK.place;
        }
        let mut lands = BTreeSet::new();
        while self.t.reserve[usize::from(seat)] > 0 {
            let land = bot.place(&self.t, seat);
            self.t.place(seat, land, 1).expect("a bot places on its own territory");
            lands.insert(land);
        }
        self.clock += THINK.place * lands.len() as f64;
    }

    fn holder(&self, region: usize) -> Option<Seat> {
        let mut lands = self.t.world.lands_in(region as u8);
        let first = self.t.owner[usize::from(lands.next()?)]?;
        lands.all(|l| self.t.owner[usize::from(l)] == Some(first)).then_some(first).filter(|&s| Some(s) != self.t.neutral)
    }

    fn watch_regions(&mut self) {
        for (i, &r) in self.regions.iter().enumerate() {
            if self.rec.first_holder[i].is_none() {
                self.rec.first_holder[i] = self.holder(r).map(|s| (s, self.rec.rounds));
            }
        }
    }
}
