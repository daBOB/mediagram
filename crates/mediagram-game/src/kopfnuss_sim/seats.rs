//! The simulated players around the table: who they are by the run's mix, when the messy ones sleep, leave
//! or arrive, and the taps each has on its way.

use rand::Rng;
use rand::rngs::StdRng;

use super::bot::{Bot, BotKind};
use super::record::Mix;
use crate::protocol::{Action, ServerTime};

const NAMES: [&str; 8] = ["Ana", "Ben", "Cem", "Dana", "Emil", "Fritzi", "Gina", "Hugo"];
const NORMAL: [BotKind; 3] = [BotKind::Sharp, BotKind::Average, BotKind::Weak];
const MESSY: [BotKind; 7] =
    [BotKind::Sharp, BotKind::Average, BotKind::Weak, BotKind::Sleepy, BotKind::Leaver, BotKind::Latecomer, BotKind::Fumbler];

/// A tap on its way: when, what, and whether it still goes when the screen changes first (the late half of a
/// double tap, a chaos tap).
pub(super) struct Pending {
    pub at: ServerTime,
    pub action: Action,
    pub sticky: bool,
}

pub(super) struct SimPlayer {
    pub name: &'static str,
    pub bot: Bot,
    /// Its seat at the table once joined.
    pub seat: Option<usize>,
    /// A Latecomer joins when the show reaches this step.
    pub joins_at_step: Option<usize>,
    /// A Leaver leaves for good when the show reaches this step.
    pub leaves_at_step: Option<usize>,
    /// A Sleepy phone's next nap, and when it wakes from the current one.
    pub naps_at: ServerTime,
    pub wakes_at: Option<ServerTime>,
    pub next_chaos: ServerTime,
    pub pending: Vec<Pending>,
    pub screen: Option<String>,
}

/// The players of one show, by `mix`; every mix has players who answer, and at least two at the start.
pub(super) fn seat_players(mix: Mix, count: usize, rng: &mut StdRng) -> Vec<SimPlayer> {
    let count = count.clamp(2, NAMES.len());
    let mut kinds: Vec<BotKind> = match mix {
        Mix::Normal => (0..count).map(|_| NORMAL[rng.random_range(0..3)]).collect(),
        Mix::Messy => (0..count).map(|_| MESSY[rng.random_range(0..MESSY.len())]).collect(),
        Mix::Chaos => {
            let mut kinds: Vec<BotKind> = (0..count).map(|_| NORMAL[rng.random_range(0..3)]).collect();
            let odd = if count >= 4 { vec![BotKind::Chaos, BotKind::Silent] } else { vec![[BotKind::Chaos, BotKind::Silent][rng.random_range(0..2)]] };
            for (i, kind) in odd.into_iter().enumerate() {
                kinds[count - 1 - i] = kind;
            }
            kinds
        }
    };
    if !kinds.iter().any(|k| NORMAL.contains(k)) {
        kinds[0] = BotKind::Average;
    }
    while kinds.iter().filter(|&&k| k != BotKind::Latecomer).count() < 2 {
        let late = kinds.iter().position(|&k| k == BotKind::Latecomer).expect("someone is late");
        kinds[late] = BotKind::Average;
    }
    kinds
        .into_iter()
        .zip(NAMES)
        .map(|(kind, name)| SimPlayer {
            name,
            joins_at_step: (kind == BotKind::Latecomer).then(|| rng.random_range(2..=6)),
            leaves_at_step: (kind == BotKind::Leaver).then(|| rng.random_range(3..=11)),
            naps_at: if kind == BotKind::Sleepy { rng.random_range(15.0..=25.0) * 60_000.0 } else { f64::INFINITY },
            wakes_at: None,
            next_chaos: 0.0,
            pending: Vec::new(),
            screen: None,
            bot: Bot::new(kind, rng.random()),
            seat: None,
        })
        .collect()
}

impl SimPlayer {
    /// Taps due by `now`, in order, leaving the rest on their way.
    pub(super) fn due(&mut self, now: ServerTime) -> Vec<Action> {
        self.pending.sort_by(|a, b| a.at.total_cmp(&b.at));
        let split = self.pending.iter().position(|p| p.at > now).unwrap_or(self.pending.len());
        self.pending.drain(..split).map(|p| p.action).collect()
    }

    /// The screen changed: taps meant for the old one are dropped, the sticky ones still go.
    pub(super) fn screen_changed(&mut self) {
        self.pending.retain(|p| p.sticky);
    }
}
