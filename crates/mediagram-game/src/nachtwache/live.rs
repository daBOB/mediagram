//! Live Spieltisch `Game` driver for **Nachtwache** (TV 3D scene + private phone views).
//!
//! Bridges the pure deterministic rule engine (`rules.rs`) and Host Director
//! (`host_director.rs`) to Spieltisch's `Game` trait:
//! - Opening 1-tap Edition Choice for the leader (Spuknacht 12+ vs. Blutnacht 18+)
//! - Real-time never-pausing countdown clock driven purely from `ctx.now`
//! - `Ask` + `HOUSE_GRACE_MS` absent-phone fallback via cautious bot (`bots.rs`)
//! - Strict privacy: key racks & card hands go ONLY to each player's own phone

use rand::Rng;

use super::board::{TileId, TileKind, Zone};
use super::bots::{decide, BotStyle};
use super::cards::{Edition, TimeTrigger, DECK};
use super::host_director::HostEvent;
use super::live_config::NachtwacheConfig;
use super::rules::{
    Decision, GameEvent, GameOutcome, GameState, PenaltyVariant, PendingDecision, TargetReason,
};
use crate::ask::Ask;
use crate::game::{name, unasked, ActionError, Game, GameCtx, ViewCtx};
use crate::protocol::{
    Action, AnswerColor, Buzz, ChoiceOption, NachtwacheBanner, NachtwacheDiceRoll, NachtwachePhone,
    NachtwachePhoneCard, NachtwacheScene, NachtwacheStage, NachtwacheTvSeat, PhoneScreen, PlayerId,
    Ranking, ServerTime, TvScene,
};
use crate::room_seats::Player;

const REALM_HEX: [&str; 6] = [
    "#8b5cf6", "#f97316", "#3b82f6", "#eab308", "#ef4444", "#22c55e",
];

fn fmt_mmss(secs: u32) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

fn format_time_trigger(trigger: TimeTrigger, total_secs: u32) -> String {
    match trigger {
        TimeTrigger::Anytime => "Jederzeit".into(),
        TimeTrigger::AtPct { pct } => {
            let target = (total_secs * u32::from(pct)) / 100;
            format!("Bei {}", fmt_mmss(target))
        }
        TimeTrigger::WindowPct { high, low } => {
            let hi = (total_secs * u32::from(high)) / 100;
            let lo = (total_secs * u32::from(low)) / 100;
            format!("{} – {}", fmt_mmss(hi), fmt_mmss(lo))
        }
    }
}

fn tile_label(state: &GameState, id: TileId, edition: Edition) -> String {
    let t = state.board.tile(id);
    if t.kind == TileKind::GateThreshold {
        return "Stein vor der Pforte".into();
    }
    let realm_str = t
        .realm
        .map(|r| DECK.realms[r.index()].skin(edition).realm_name.as_str())
        .unwrap_or("");
    let kind_str = match t.kind {
        TileKind::Blank => match t.zone {
            Zone::Spoke(_) => "Brücke nach innen",
            Zone::InnerRing => "Innerer Ring",
            _ => "Leerer Stein",
        },
        TileKind::Gravestone => "Grabstein",
        TileKind::Key => "Schlüsselstein",
        TileKind::Time => "Zeitkarte",
        TileKind::Fate => "Schicksal",
        TileKind::Duel => "Duell",
        TileKind::Fly => "Fliegen",
        TileKind::BlackHole => "Schwarzes Loch",
        TileKind::BlackKey => "Schwarzer Schlüssel",
        TileKind::GateThreshold => "Pforte",
    };
    if realm_str.is_empty() {
        kind_str.into()
    } else {
        format!("{kind_str} ({realm_str})")
    }
}

pub struct NachtwacheGame {
    cfg: NachtwacheConfig,
    /// PlayerIds in seat order (`0..seat_count`).
    seat_players: Vec<PlayerId>,
    /// Leader player id (picks edition on Turn 0).
    leader: PlayerId,
    choosing_edition: bool,
    edition_ask: Option<Ask>,
    state: GameState,
    /// Last `ctx.now` timestamp at which 1 second was ticked off `state.remaining_secs`.
    last_clock_tick_ms: ServerTime,
    /// Per-seat previous tile & movement timestamp for smooth 3D piece hops.
    prev_tiles: Vec<TileId>,
    moved_at: Vec<ServerTime>,
    /// Active single-player ask (or shared obedience deadline).
    ask: Option<Ask>,
    obedience_closes_at: Option<ServerTime>,
    obedience_opened_at: ServerTime,
    /// Latest dice roll for 3D dice animation.
    last_dice: Option<NachtwacheDiceRoll>,
    /// Latest Host interruption currently visible in the central portal.
    active_host_event: Option<(HostEvent, ServerTime)>,
    /// Latest TV event banner (card draw, duel, key steal, fear draw).
    banner: Option<(NachtwacheBanner, ServerTime)>,
    /// Ranking computed once `state.outcome` becomes `Some`.
    ranking: Option<Ranking>,
}

impl NachtwacheGame {
    pub fn new(cfg: NachtwacheConfig, players: &[Player], now: ServerTime) -> Self {
        let seat_players: Vec<PlayerId> = players.iter().take(6).map(|p| p.id).collect();
        let leader = seat_players[0];
        let seed = cfg.seed.unwrap_or_else(|| rand::rng().random());
        let state = GameState::new(seed, seat_players.len(), cfg.rules.clone());
        let prev_tiles: Vec<TileId> = state.seats.iter().map(|s| s.tile).collect();
        let moved_at = vec![now; state.seats.len()];

        let choosing_edition = !cfg.skip_edition_pick;
        let edition_ask = if choosing_edition {
            Some(Ask::open(leader, now, Some(cfg.edition_pick_ms)))
        } else {
            None
        };

        let mut g = Self {
            cfg,
            seat_players,
            leader,
            choosing_edition,
            edition_ask,
            state,
            last_clock_tick_ms: now,
            prev_tiles,
            moved_at,
            ask: None,
            obedience_closes_at: None,
            obedience_opened_at: now,
            last_dice: None,
            active_host_event: None,
            banner: None,
            ranking: None,
        };
        if !g.choosing_edition {
            g.sync_ask(now);
        }
        g
    }

    fn seat_of(&self, player: PlayerId) -> Option<usize> {
        self.seat_players.iter().position(|&id| id == player)
    }

    fn player_of(&self, seat: usize) -> PlayerId {
        self.seat_players[seat]
    }

    fn acting_seat(&self) -> Option<usize> {
        match self.state.pending.as_ref()? {
            PendingDecision::RollOrEscape { seat, .. }
            | PendingDecision::ChooseMove { seat, .. }
            | PendingDecision::ChooseFlyTarget { seat, .. }
            | PendingDecision::ChooseDuelTarget { seat, .. }
            | PendingDecision::ChooseTargetPlayer { seat, .. }
            | PendingDecision::ChoosePenalty { seat, .. } => Some(*seat),
            PendingDecision::ChooseRouletteNumber { picker, .. } => Some(*picker),
            PendingDecision::HostObedience { .. } => None,
        }
    }

    fn sync_ask(&mut self, open_at: ServerTime) {
        if self.state.is_over() {
            self.ask = None;
            self.obedience_closes_at = None;
            return;
        }
        if matches!(self.state.pending, Some(PendingDecision::HostObedience { .. })) {
            self.ask = None;
            if self.obedience_closes_at.is_none() {
                self.obedience_opened_at = open_at;
                self.obedience_closes_at = Some(open_at + self.cfg.obedience_ms);
            }
        } else {
            self.obedience_closes_at = None;
            self.ask = self
                .acting_seat()
                .map(|s| Ask::open(self.player_of(s), open_at, Some(self.cfg.ask_ms)));
        }
    }

    fn ingest_events(&mut self, now: ServerTime, players: &[Player]) {
        let ed = self.state.config.edition;
        for ev in self.state.drain_events() {
            match ev {
                GameEvent::DiceRolled { seat, dice, total } => {
                    self.last_dice = Some(NachtwacheDiceRoll {
                        player: self.player_of(seat),
                        dice,
                        total,
                        rolled_at: now,
                    });
                }
                GameEvent::Moved { seat, from, .. } => {
                    self.prev_tiles[seat] = from;
                    self.moved_at[seat] = now;
                }
                GameEvent::KeyGained { seat, realm } => {
                    let pname = name(players, self.player_of(seat));
                    let rname = &DECK.realms[realm.index()].skin(ed).realm_name;
                    self.set_banner(
                        now,
                        "Schlüssel errungen!".into(),
                        format!("{pname} nimmt einen Schlüssel aus {rname}."),
                        REALM_HEX[realm.index()].into(),
                        None,
                    );
                }
                GameEvent::BlackKeyTaken { seat } => {
                    let pname = name(players, self.player_of(seat));
                    self.set_banner(
                        now,
                        "Der Schwarze Schlüssel!".into(),
                        format!("{pname} trägt den Fluch – ohne ihn loszuwerden, gibt es keinen Sieg!"),
                        "#dc2626".into(),
                        None,
                    );
                }
                GameEvent::BlackKeyPassed { from, to } => {
                    let a = name(players, self.player_of(from));
                    let b = name(players, self.player_of(to));
                    self.set_banner(
                        now,
                        "Fluch weitergegeben!".into(),
                        format!("{a} schiebt den Schwarzen Schlüssel an {b} ab!"),
                        "#dc2626".into(),
                        None,
                    );
                }
                GameEvent::DuelResolved { attacker, defender, roll_a, roll_d, winner } => {
                    let pa = name(players, self.player_of(attacker));
                    let pd = name(players, self.player_of(defender));
                    let pw = name(players, self.player_of(winner));
                    self.set_banner(
                        now,
                        "Duell!".into(),
                        format!("{pa} ({roll_a}) gegen {pd} ({roll_d}) – {pw} gewinnt und stiehlt einen Schlüssel!"),
                        "#f59e0b".into(),
                        None,
                    );
                }
                GameEvent::CounterStealTriggered { defender, attacker } => {
                    let pd = name(players, self.player_of(defender));
                    let pa = name(players, self.player_of(attacker));
                    self.set_banner(
                        now,
                        "Falle zugeschnappt!".into(),
                        format!("{pd} dreht den Spieß um und stiehlt stattdessen von {pa}!"),
                        "#a855f7".into(),
                        None,
                    );
                }
                GameEvent::Banished { seat, .. } => {
                    let pname = name(players, self.player_of(seat));
                    self.set_banner(
                        now,
                        "Schwarzes Loch!".into(),
                        format!("{pname} wurde ins Schwarze Loch verbannt!"),
                        "#7c3aed".into(),
                        None,
                    );
                }
                GameEvent::FateDrawn { seat, card_id } => {
                    let pname = name(players, self.player_of(seat));
                    if let Some(card) = DECK.fate_cards.iter().find(|c| c.id == card_id) {
                        if !card.secret {
                            let skin = card.skin(ed);
                            self.set_banner(
                                now,
                                format!("Schicksal · {}", skin.title),
                                format!("{pname}: {}", skin.text),
                                "#ef4444".into(),
                                Some(card_id),
                            );
                        }
                    }
                }
                GameEvent::TimePlayed { seat, card_id } => {
                    let pname = name(players, self.player_of(seat));
                    if let Some(card) = DECK.time_cards.iter().find(|c| c.id == card_id) {
                        let skin = card.skin(ed);
                        self.set_banner(
                            now,
                            format!("Zeitkarte · {}", skin.title),
                            format!("{pname}: {}", skin.text),
                            "#eab308".into(),
                            Some(card_id),
                        );
                    }
                }
                GameEvent::HostAppeared(he) => {
                    let until = if he.requires_obedience {
                        now + self.cfg.obedience_ms
                    } else {
                        now + self.cfg.host_show_ms
                    };
                    self.active_host_event = Some((he, until));
                }
                GameEvent::FearDrawn { seat, drew_own, owner_seat } => {
                    let pname = name(players, self.player_of(seat));
                    let fear = &self.state.seats[owner_seat].fear_text;
                    if drew_own {
                        self.set_banner(
                            now,
                            "DIE PFORTE ÖFFNET SICH!".into(),
                            format!("{pname} zieht die eigene Angst („{fear}“) und besiegt den Nachtwächter!"),
                            "#22c55e".into(),
                            None,
                        );
                    } else {
                        self.set_banner(
                            now,
                            "Falsche Angst!".into(),
                            format!("{pname} zieht „{fear}“ – zurück zum Grabstein!"),
                            "#ef4444".into(),
                            None,
                        );
                    }
                }
                GameEvent::GameEnded(outcome) => {
                    if matches!(outcome, GameOutcome::HostWon) {
                        self.set_banner(
                            now,
                            "DIE ZEIT IST UM!".into(),
                            "00:00 – Der Nachtwächter verschlingt alle Seelen!".into(),
                            "#dc2626".into(),
                            None,
                        );
                    }
                    self.finalize_ranking(outcome);
                }
                _ => {}
            }
        }
    }

    fn set_banner(&mut self, now: ServerTime, title: String, text: String, accent: String, card_id: Option<String>) {
        self.banner = Some((
            NachtwacheBanner { title, text, accent, shown_at: now, card_id },
            now + self.cfg.banner_ms,
        ));
    }

    fn finalize_ranking(&mut self, outcome: GameOutcome) {
        let mut order: Vec<(usize, u8, u8, u8)> = self
            .state
            .seats
            .iter()
            .map(|s| {
                let won = matches!(outcome, GameOutcome::PlayerWon { seat, .. } if seat as usize == s.seat);
                (s.seat, u8::from(won), s.distinct_key_colors(), s.total_keys())
            })
            .collect();
        order.sort_by(|a, b| (b.1, b.2, b.3).cmp(&(a.1, a.2, a.3)));
        self.ranking = Some(Ranking::in_order(
            order.into_iter().map(|(s, _, _, _)| self.player_of(s)),
        ));
    }

    fn apply_edition_choice(&mut self, edition: Edition, now: ServerTime) {
        self.choosing_edition = false;
        self.edition_ask = None;
        self.state.config.edition = edition;
        self.last_clock_tick_ms = now;
        self.sync_ask(now + self.cfg.chain_ms);
    }

    fn build_options_for(&self, seat: usize, players: &[Player]) -> (Option<String>, Vec<ChoiceOption>, bool) {
        if self.choosing_edition {
            if self.player_of(seat) == self.leader {
                return (
                    Some("Welche Edition spielt ihr heute Nacht?".into()),
                    vec![
                        ChoiceOption { label: "Spuknacht (12+ · Gothic-Gruft)".into(), color: AnswerColor::Blue },
                        ChoiceOption { label: "Blutnacht (18+ · H.R. Giger Gore)".into(), color: AnswerColor::Orange },
                    ],
                    false,
                );
            }
            return (Some("Die Spielleitung wählt die Edition …".into()), Vec::new(), false);
        }

        let Some(pending) = &self.state.pending else {
            return (None, Vec::new(), false);
        };
        let ed = self.state.config.edition;

        match pending {
            PendingDecision::HostObedience { event, pending_seats, .. } => {
                if pending_seats.contains(&seat) {
                    (
                        Some(event.line.clone()),
                        vec![ChoiceOption {
                            label: "JA, MEIN WÄCHTER!".into(),
                            color: AnswerColor::Orange,
                        }],
                        true,
                    )
                } else {
                    (Some("Du hast geantwortet – warte auf die anderen …".into()), Vec::new(), false)
                }
            }
            PendingDecision::RollOrEscape {
                seat: s,
                in_black_hole,
                max_dice,
                can_use_escape_card,
            } if *s == seat => {
                if *in_black_hole {
                    let mut opts = vec![ChoiceOption {
                        label: format!("Ausbruch würfeln (du brauchst eine {})", self.state.seats[seat].number),
                        color: AnswerColor::Blue,
                    }];
                    if *can_use_escape_card {
                        opts.push(ChoiceOption {
                            label: "Flucht-Schicksalkarte einsetzen".into(),
                            color: AnswerColor::Yellow,
                        });
                    }
                    (Some("Du steckst im Schwarzen Loch!".into()), opts, false)
                } else {
                    let mut opts = vec![ChoiceOption { label: "1 Würfel".into(), color: AnswerColor::Blue }];
                    if *max_dice >= 2 {
                        opts.push(ChoiceOption { label: "2 Würfel".into(), color: AnswerColor::Orange });
                    }
                    let prompt = if self.state.seats[seat].can_enter_gate() {
                        "Alle 6 Schlüssel! Lauf zur Pforte!"
                    } else {
                        "Du bist dran – wie viele Würfel?"
                    };
                    (Some(prompt.into()), opts, false)
                }
            }
            PendingDecision::ChooseMove { seat: s, roll, options } if *s == seat => {
                let opts = options
                    .iter()
                    .enumerate()
                    .map(|(i, &tid)| ChoiceOption {
                        label: tile_label(&self.state, tid, ed),
                        color: AnswerColor::ALL[i % 4],
                    })
                    .collect();
                (Some(format!("Gewürfelt: {roll} – wohin ziehst du?")), opts, false)
            }
            PendingDecision::ChooseFlyTarget { seat: s, targets } if *s == seat => {
                let opts = targets
                    .iter()
                    .enumerate()
                    .map(|(i, &tid)| ChoiceOption {
                        label: tile_label(&self.state, tid, ed),
                        color: AnswerColor::ALL[i % 4],
                    })
                    .collect();
                (Some("Fliegen! Zu welchem Reich springst du?".into()), opts, false)
            }
            PendingDecision::ChooseDuelTarget { seat: s, targets } if *s == seat => {
                let opts = targets
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| ChoiceOption {
                        label: format!("{} (#{})", name(players, self.player_of(t)), self.state.seats[t].number),
                        color: AnswerColor::ALL[i % 4],
                    })
                    .collect();
                (Some("Duell! Wen forderst du heraus?".into()), opts, false)
            }
            PendingDecision::ChooseTargetPlayer { seat: s, reason, targets } if *s == seat => {
                let prompt = match reason {
                    TargetReason::BanishToBlackHole | TargetReason::ChosenOneBanish => "Wen verbannst du ins Schwarze Loch?",
                    TargetReason::ReturnOneKey => "Wer muss einen Schlüssel zurücklegen?",
                    TargetReason::BountyMark => "Wen belegst du mit dem Kopfgeld?",
                    TargetReason::PassBlackKeyInner => "Wem schiebst du den Schwarzen Schlüssel zu?",
                };
                let opts = targets
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| ChoiceOption {
                        label: format!("{} (#{})", name(players, self.player_of(t)), self.state.seats[t].number),
                        color: AnswerColor::ALL[i % 4],
                    })
                    .collect();
                (Some(prompt.into()), opts, false)
            }
            PendingDecision::ChoosePenalty { seat: s, variant, .. } if *s == seat => {
                let opts = match variant {
                    PenaltyVariant::GravestoneOrKey => vec![
                        ChoiceOption { label: "Zurück zum Grabstein & 1× aussetzen".into(), color: AnswerColor::Blue },
                        ChoiceOption { label: "1 Schlüssel zurücklegen".into(), color: AnswerColor::Orange },
                    ],
                    PenaltyVariant::RevealOrRollKeys => vec![
                        ChoiceOption { label: "Schlüsselhalter dauerhaft aufdecken".into(), color: AnswerColor::Blue },
                        ChoiceOption { label: "Würfeln & so viele Schlüssel abgeben".into(), color: AnswerColor::Orange },
                    ],
                };
                (Some("Qual der Wahl – wähle deine Strafe!".into()), opts, false)
            }
            PendingDecision::ChooseRouletteNumber { picker, variant } if *picker == seat => {
                let prompt = if *variant == 3 {
                    "Glücks-Roulette! Nenne eine Zahl (1–6) für 2 Bonuszüge:"
                } else {
                    "Schicksals-Roulette! Nenne eine Zahl (1–6) für die Strafe:"
                };
                let opts = (1..=6)
                    .map(|n| ChoiceOption {
                        label: format!("Nummer {n}"),
                        color: AnswerColor::ALL[(n - 1) % 4],
                    })
                    .collect();
                (Some(prompt.into()), opts, false)
            }
            _ => (None, Vec::new(), false),
        }
    }

    fn map_choice_index(&self, seat: usize, index: u8) -> Option<Decision> {
        let pending = self.state.pending.as_ref()?;
        let i = index as usize;
        match pending {
            PendingDecision::HostObedience { pending_seats, .. } => {
                pending_seats.contains(&seat).then_some(Decision::ObeyHost(seat))
            }
            PendingDecision::RollOrEscape {
                seat: s,
                in_black_hole,
                max_dice,
                can_use_escape_card,
            } if *s == seat => {
                if *in_black_hole {
                    if i == 1 && *can_use_escape_card {
                        Some(Decision::UseEscapeCard)
                    } else if i == 0 {
                        Some(Decision::RollDice(1))
                    } else {
                        None
                    }
                } else if i == 0 {
                    Some(Decision::RollDice(1))
                } else if i == 1 && *max_dice >= 2 {
                    Some(Decision::RollDice(2))
                } else {
                    None
                }
            }
            PendingDecision::ChooseMove { seat: s, options, .. } if *s == seat => {
                options.get(i).copied().map(Decision::MoveTo)
            }
            PendingDecision::ChooseFlyTarget { seat: s, targets } if *s == seat => {
                targets.get(i).copied().map(Decision::FlyTo)
            }
            PendingDecision::ChooseDuelTarget { seat: s, targets } if *s == seat => {
                targets.get(i).copied().map(Decision::PickSeat)
            }
            PendingDecision::ChooseTargetPlayer { seat: s, targets, .. } if *s == seat => {
                targets.get(i).copied().map(Decision::PickSeat)
            }
            PendingDecision::ChoosePenalty { seat: s, .. } if *s == seat => {
                (index <= 1).then_some(Decision::PickPenalty(index))
            }
            PendingDecision::ChooseRouletteNumber { picker, .. } if *picker == seat => {
                (index < 6).then_some(Decision::PickNumber(index + 1))
            }
            _ => None,
        }
    }

    fn highlight_tiles(&self) -> Vec<TileId> {
        match self.state.pending.as_ref() {
            Some(PendingDecision::ChooseMove { options, .. }) => options.clone(),
            Some(PendingDecision::ChooseFlyTarget { targets, .. }) => targets.clone(),
            _ => Vec::new(),
        }
    }
}

impl Game for NachtwacheGame {
    fn seats(&self) -> Option<Vec<PlayerId>> {
        Some(self.seat_players.clone())
    }

    fn on_action(&mut self, ctx: &mut GameCtx, player: PlayerId, action: &Action) -> Result<(), ActionError> {
        if self.state.is_over() {
            return Err(ActionError::Ignored);
        }
        let seat = self.seat_of(player).ok_or(ActionError::Ignored)?;

        match action {
            Action::Choose { index, at } => {
                if self.choosing_edition {
                    if player != self.leader {
                        return Err(ActionError::Ignored);
                    }
                    let ed = if *index == 1 { Edition::Adult } else { Edition::Teen };
                    self.apply_edition_choice(ed, ctx.now);
                    return Ok(());
                }

                // Double-tap guard against prompt opening time
                let opens_at = if matches!(self.state.pending, Some(PendingDecision::HostObedience { .. })) {
                    self.obedience_opened_at
                } else {
                    self.ask.map(|a| a.opened_at()).unwrap_or(ctx.now)
                };
                if *at + self.cfg.early_ms < opens_at {
                    return Err(ActionError::Ignored);
                }

                let dec = self.map_choice_index(seat, *index).ok_or(ActionError::Ignored)?;
                self.state.apply_decision(dec).map_err(|_| ActionError::Ignored)?;
                self.ingest_events(ctx.now, ctx.players);
                self.sync_ask(ctx.now + self.cfg.chain_ms);
                Ok(())
            }
            Action::Cards { button, hand, table } if button == "time" => {
                if self.choosing_edition {
                    return Err(ActionError::Ignored);
                }
                let &hand_idx = hand.first().ok_or(ActionError::Ignored)?;
                let target_seat = table.and_then(|t| (usize::from(t) < self.seat_players.len()).then_some(usize::from(t)));
                self.state
                    .play_time_card(seat, usize::from(hand_idx), target_seat)
                    .map_err(|_| ActionError::NotAllowed("Diese Zeitkarte ist gerade nicht aktiv."))?;
                self.ingest_events(ctx.now, ctx.players);
                self.sync_ask(ctx.now + self.cfg.chain_ms);
                Ok(())
            }
            _ => Err(ActionError::Ignored),
        }
    }

    fn on_tick(&mut self, ctx: &mut GameCtx) {
        if self.state.is_over() {
            return;
        }

        // Clear expired TV banners and finished Host portal appearances
        if let Some((_, until)) = &self.banner {
            if ctx.now >= *until {
                self.banner = None;
            }
        }
        if let Some((ev, until)) = &self.active_host_event {
            if !ev.requires_obedience && ctx.now >= *until {
                self.active_host_event = None;
            }
        }

        if self.choosing_edition {
            if self.edition_ask.is_some_and(|a| a.house_decides(ctx)) {
                self.apply_edition_choice(Edition::Teen, ctx.now);
            }
            return;
        }

        // Advance real-time countdown clock in whole seconds (never pauses during play!)
        let elapsed_ms = ctx.now - self.last_clock_tick_ms;
        if elapsed_ms >= 1000.0 {
            let secs = (elapsed_ms / 1000.0).floor() as u32;
            self.last_clock_tick_ms += f64::from(secs) * 1000.0;
            self.state.advance_clock(secs);
            self.ingest_events(ctx.now, ctx.players);
            if self.state.is_over() {
                self.sync_ask(ctx.now);
                return;
            }
            // If a Host interruption took over pending, sync the new ask/obedience window
            if matches!(self.state.pending, Some(PendingDecision::HostObedience { .. })) && self.obedience_closes_at.is_none() {
                self.sync_ask(ctx.now);
            }
        }

        // Handle Host Obedience deadline
        if let Some(deadline) = self.obedience_closes_at {
            if ctx.now >= deadline {
                let _ = self.state.apply_decision(Decision::FinishHostObedience);
                self.active_host_event = None;
                self.ingest_events(ctx.now, ctx.players);
                self.sync_ask(ctx.now + self.cfg.chain_ms);
                return;
            }
        }

        // Handle absent-player grace or ask clock expiry via cautious House bot
        if self.ask.is_some_and(|a| a.house_decides(ctx)) {
            if self.state.pending.is_some() {
                let dec = decide(&self.state, BotStyle::Cautious);
                let _ = self.state.apply_decision(dec);
                self.ingest_events(ctx.now, ctx.players);
                self.sync_ask(ctx.now + self.cfg.chain_ms);
            }
        }
    }

    fn phone_screen(&self, view: &ViewCtx, player: PlayerId) -> PhoneScreen {
        let Some(seat_idx) = self.seat_of(player) else {
            return unasked();
        };
        let s = &self.state.seats[seat_idx];
        let ed = self.state.config.edition;
        let skin = DECK.realms[s.realm.index()].skin(ed);
        let (prompt, options, obedience) = self.build_options_for(seat_idx, view.players);
        let (opens_at, closes_at) = if self.choosing_edition {
            self.edition_ask
                .filter(|a| a.who() == player)
                .map(|a| (a.opened_at(), a.closes_at()))
                .unwrap_or((view.now, None))
        } else if obedience {
            (self.obedience_opened_at, self.obedience_closes_at)
        } else if !options.is_empty() {
            self.ask
                .map(|a| (a.opened_at(), a.closes_at()))
                .unwrap_or((view.now, None))
        } else {
            (view.now, None)
        };

        let rem = self.state.remaining_secs;
        let tot = self.state.config.total_secs;
        let time_cards = s
            .time_hand
            .iter()
            .map(|&idx| {
                let c = &DECK.time_cards[idx];
                let cs = c.skin(ed);
                NachtwachePhoneCard {
                    id: c.id.clone(),
                    title: cs.title.clone(),
                    text: cs.text.clone(),
                    time_label: format_time_trigger(c.trigger, tot),
                    active_now: c.trigger.is_active_now(rem, tot),
                    social: c.social,
                }
            })
            .collect();

        let fate_cards = s
            .kept_fate
            .iter()
            .map(|&idx| {
                let c = &DECK.fate_cards[idx];
                let cs = c.skin(ed);
                NachtwachePhoneCard {
                    id: c.id.clone(),
                    title: cs.title.clone(),
                    text: cs.text.clone(),
                    time_label: if c.secret { "Geheim".into() } else { "Behalten".into() },
                    active_now: false,
                    social: c.social,
                }
            })
            .collect();

        let stage = if self.state.is_over() {
            NachtwacheStage::Final
        } else if self.choosing_edition {
            NachtwacheStage::ChooseEdition
        } else if self.active_host_event.is_some() {
            NachtwacheStage::HostInterrupt
        } else {
            NachtwacheStage::Playing
        };

        PhoneScreen::Nachtwache {
            phone: Box::new(NachtwachePhone {
                edition: ed,
                stage,
                total_secs: tot,
                remaining_secs: rem,
                host_phase: self.state.host.current_phase,
                my_realm: s.realm,
                my_character: skin.character_name.clone(),
                my_realm_name: skin.realm_name.clone(),
                my_number: s.number,
                is_chosen_one: self.state.chosen_one == seat_idx,
                is_my_turn: self.state.active_seat == seat_idx,
                active_name: name(view.players, self.player_of(self.state.active_seat)).into(),
                keys: s.keys,
                has_black_key: s.has_black_key,
                rack_exposed: s.rack_exposed,
                in_black_hole: s.in_black_hole,
                plague: s.plague,
                no_fly: s.no_fly,
                at_gate_ready: s.at_gate_ready,
                time_cards,
                fate_cards,
                prompt,
                options,
                opens_at,
                closes_at,
                obedience,
            }),
        }
    }

    fn tv_scene(&self, _view: &ViewCtx) -> TvScene {
        let ed = self.state.config.edition;
        let stage = if self.state.is_over() {
            NachtwacheStage::Final
        } else if self.choosing_edition {
            NachtwacheStage::ChooseEdition
        } else if self.active_host_event.is_some() {
            NachtwacheStage::HostInterrupt
        } else {
            NachtwacheStage::Playing
        };

        let seats = self
            .state
            .seats
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let skin = DECK.realms[s.realm.index()].skin(ed);
                NachtwacheTvSeat {
                    player: self.player_of(i),
                    seat: i as u8,
                    realm: s.realm,
                    character: skin.character_name.clone(),
                    realm_name: skin.realm_name.clone(),
                    number: s.number,
                    tile: s.tile,
                    prev_tile: self.prev_tiles[i],
                    moved_at: self.moved_at[i],
                    in_black_hole: s.in_black_hole,
                    plague: s.plague,
                    bounty: s.bounty,
                    frozen: s.frozen_until_rem_secs.is_some(),
                    at_gate_ready: s.at_gate_ready,
                    exposed_keys: s.rack_exposed.then_some(s.keys),
                }
            })
            .collect();

        TvScene::Nachtwache {
            scene: NachtwacheScene {
                edition: ed,
                stage,
                total_secs: self.state.config.total_secs,
                remaining_secs: self.state.remaining_secs,
                host_phase: self.state.host.current_phase,
                chosen_one: self.player_of(self.state.chosen_one),
                active_player: self.player_of(self.state.active_seat),
                black_key_on_board: self.state.black_key_on_board,
                spotlight_realm: self.state.host.active_spotlight.map(|(r, _)| r),
                seats,
                dice: self.last_dice.clone(),
                host_event: self.active_host_event.as_ref().map(|(e, _)| e.clone()),
                banner: self.banner.as_ref().map(|(b, _)| b.clone()),
                highlight_tiles: self.highlight_tiles(),
                outcome: self.state.outcome,
            },
        }
    }

    fn ranking(&self, _players: &[Player]) -> Option<Ranking> {
        self.ranking.clone()
    }

    fn phone_buzz(&self, _view: &ViewCtx, player: PlayerId) -> Option<Buzz> {
        let seat = self.seat_of(player)?;
        if let Some(PendingDecision::HostObedience { pending_seats, .. }) = &self.state.pending {
            if pending_seats.contains(&seat) {
                return Some(Buzz::Turn);
            }
        }
        None
    }
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
