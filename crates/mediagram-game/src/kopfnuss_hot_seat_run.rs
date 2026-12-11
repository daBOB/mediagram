//! How a seat of the Hot Seat runs: the taps of the bettors and of the seat, and the clock that moves it on.

use super::*;

impl HotSeat {
    /// A tap: a bettor's range, or the seat's answer.
    pub(crate) fn tap(&mut self, player: PlayerId, index: u8, now: ServerTime, supply: &mut QuestionSupply, rng: &mut StdRng) -> Result<(), ActionError> {
        let (lead, early) = (self.cfg.lead_ms, self.cfg.early_ms);
        match self.moment {
            Moment::Bets { .. } => {
                let bet = self.bets.get_mut(&player).filter(|b| !b.done() && b.range.is_none()).ok_or(ActionError::Ignored)?;
                if now + early < bet.step_at || usize::from(index) >= RANGES.len() {
                    return Err(ActionError::Ignored);
                }
                // the number pad comes up where the ranges were: a second tap of the same finger must type nothing
                (bet.range, bet.step_at) = (Some(index), now + lead);
                Ok(())
            }
            Moment::Run { opens_at, closes_at } if Some(player) == self.seat() => {
                let open = self.asked.last_mut().filter(|a| a.choice.is_none() && usize::from(index) < a.options.len());
                let asked = open.filter(|_| now + early >= opens_at && now < closes_at).ok_or(ActionError::Ignored)?;
                asked.choice = Some(index);
                self.moment = Moment::Run { opens_at: now + self.cfg.gap_ms, closes_at };
                self.draw(supply, rng);
                Ok(())
            }
            _ => Err(ActionError::Ignored),
        }
    }

    /// A bettor's stake, typed once the range is chosen: any whole amount from 1 to the points they had when
    /// the betting opened. Parts of a point are dropped.
    pub(crate) fn stake(&mut self, player: PlayerId, hundredths: u32, now: ServerTime) -> Result<(), ActionError> {
        let (Moment::Bets { .. }, early) = (self.moment, self.cfg.early_ms) else { return Err(ActionError::Ignored) };
        let open = |b: &&mut Bet| !b.done() && b.range.is_some() && now + early >= b.step_at;
        let bet = self.bets.get_mut(&player).filter(open).ok_or(ActionError::Ignored)?;
        let points = i32::try_from(hundredths / 100).unwrap_or(i32::MAX);
        if !(1..=bet.max).contains(&points) {
            return Err(ActionError::Ignored);
        }
        bet.stake = Some(points);
        Ok(())
    }

    /// The next seat's betting. A seat whose player is away waits behind those who are here, and is passed
    /// over only when nobody else is left to sit: a phone asleep for a moment must not cost its player the
    /// turn. Without a category for the seat the round is over.
    pub(super) fn open_bets(&mut self, players: &[Player], now: ServerTime) {
        let here = |id: PlayerId| players.iter().any(|p| p.id == id && p.connected());
        while self.seat().is_some_and(|s| !here(s)) {
            match (self.at + 1..self.order.len()).find(|&later| here(self.order[later])) {
                Some(later) => self.order.swap(self.at, later),
                None => self.at += 1,
            }
        }
        let Some(seat) = self.seat().filter(|_| self.at < self.categories.len()) else {
            self.moment = Moment::Done;
            return;
        };
        self.asked.clear();
        self.bets = players
            .iter()
            .filter(|p| p.connected() && p.id != seat)
            .map(|p| (p.id, Bet { max: p.score.max(0), step_at: now, ..Bet::default() }))
            .collect();
        self.moment = Moment::Bets { closes_at: now + self.cfg.bet_ms };
    }

    /// Puts the next question of the seat's category on its phone, if the category has one left.
    fn draw(&mut self, supply: &mut QuestionSupply, rng: &mut StdRng) {
        let category = self.category().to_string();
        if let Some(question) = supply.take(&category, 1, rng).pop() {
            let mut options: Vec<String> = question.wrong.iter().cloned().chain([question.correct.clone()]).collect();
            options.shuffle(rng);
            self.asked.push(Asked { question, options, choice: None });
        }
    }

    /// Moves the seat on when its clock says so, and pays: the seat when its time is up, the bets after that.
    pub(crate) fn tick(&mut self, players: &mut [Player], now: ServerTime, supply: &mut QuestionSupply, rng: &mut StdRng) {
        match self.moment {
            Moment::Bets { closes_at }
                if now >= closes_at || (self.bets.values().all(Bet::done) && now >= closes_at - self.cfg.bet_ms + self.cfg.min_bet_ms) =>
            {
                self.draw(supply, rng);
                if self.asked.is_empty() {
                    // the category has run dry: on a seat that is asked nothing, nobody wins or loses a bet
                    self.at += 1;
                    return self.open_bets(players, now);
                }
                let opens_at = now + self.cfg.lead_ms;
                self.moment = Moment::Run { opens_at, closes_at: opens_at + self.cfg.run_ms };
            }
            // out of time, or out of questions: the last one drawn has its answer and none followed
            Moment::Run { closes_at, .. } if now >= closes_at || self.asked.last().is_none_or(|a| a.choice.is_some()) => {
                if let Some(seat) = self.seat() {
                    self.pay(players, seat, self.earned());
                }
                self.moment = Moment::Resolve { ends_at: now + self.cfg.resolve_ms };
            }
            Moment::Resolve { ends_at } if now >= ends_at => {
                let right = self.right();
                let stakes: Vec<(PlayerId, i32)> =
                    self.bets.iter().filter_map(|(&p, b)| Some((p, if b.won(right)? { b.stake? } else { -b.stake? }))).collect();
                for (player, points) in stakes {
                    self.pay(players, player, points);
                }
                self.moment = Moment::Payout { ends_at: now + self.cfg.payout_ms };
            }
            Moment::Payout { ends_at } if now >= ends_at => {
                self.at += 1;
                self.open_bets(players, now);
            }
            _ => {}
        }
    }

    /// What the seat earns for its right answers.
    pub(crate) fn earned(&self) -> i32 {
        self.cfg.per_right * i32::from(self.right())
    }

    fn pay(&mut self, players: &mut [Player], who: PlayerId, points: i32) {
        if let Some(p) = players.iter_mut().find(|p| p.id == who) {
            p.score += points;
        }
        *self.gained.entry(who).or_default() += points;
    }
}
