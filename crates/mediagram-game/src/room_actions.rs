//! What each action a screen sends does to the room: who may send it, and what it changes.

use super::{ConnId, Room, not_allowed};
use crate::game::GameCtx;
use crate::protocol::{Action, LobbySettings, Role, ServerMsg, ServerTime};
use crate::room_board::action_reply;

impl Room {
    #[allow(clippy::result_large_err)]
    pub(super) fn handle_action(&mut self, conn: ConnId, action: Action, now: ServerTime) -> Result<(), ServerMsg> {
        let c = self.conns.get(&conn).ok_or_else(not_allowed)?;
        let (role, player) = (c.role, c.player);
        let is_tv = role == Some(Role::Tv);
        let is_leader = player.is_some() && player == self.leader();
        match action {
            Action::Configure { game, quiz_mode, speed, length, kids_only, show_hideouts } => {
                let wanted = LobbySettings { game, quiz_mode, speed, length, kids_only, show_hideouts, kids_locked: false };
                let ok = if is_tv { self.pick_game(game) } else { self.configure(is_leader, wanted) };
                ok.then_some(()).ok_or_else(not_allowed)
            }
            Action::StartGame if !(is_tv || is_leader) || self.game.is_some() => Err(not_allowed()),
            Action::StartGame => self.start_game(now, false),
            Action::StartAnyway if !is_leader || self.game.is_some() => Err(not_allowed()),
            Action::StartAnyway => self.start_game(now, true),
            Action::SetReady { ready } => {
                let p = player.filter(|_| self.game.is_none() && self.starts_at.is_none()).and_then(|id| self.player_mut(id));
                p.map(|p| p.ready = ready).ok_or_else(not_allowed)
            }
            Action::PickAvatar { id } => {
                let ok = self.game.is_none() && player.is_some_and(|p| crate::avatars::pick(&mut self.players, p, &id));
                ok.then_some(()).ok_or_else(not_allowed)
            }
            Action::BackToLobby => {
                if !(is_tv || is_leader) {
                    return Err(not_allowed());
                }
                self.back_to_lobby();
                Ok(())
            }
            Action::PlayOn if (is_tv || is_leader) && self.play_on(now) => Ok(()),
            Action::PlayOn => Err(not_allowed()),
            a @ (Action::SetAdmin { .. } | Action::FixPoints { .. }) => self.admin_action(player, is_leader, a, self.clock(now)),
            // the drawer may not draw on while the clock stands
            Action::Board { .. } if self.paused() => Ok(()),
            Action::Board { act } if role == Some(Role::Board) => self.board_act(&act, self.clock(now)),
            Action::Board { .. } => Err(not_allowed()),
            Action::MinigameResult { .. } => {
                let now = self.clock(now);
                let game = self.game.as_mut().filter(|_| is_tv).ok_or_else(not_allowed)?;
                action_reply(game.on_tv(&mut GameCtx { now, players: &mut self.players }, &action))
            }
            // during a pause the screens hide the game, so a tap that still arrives was made before it: the game
            // hears it at the moment it stopped
            other => {
                let now = self.clock(now);
                let (Some(player), Some(game)) = (player, self.game.as_mut()) else {
                    return Err(not_allowed());
                };
                let mut ctx = GameCtx { now, players: &mut self.players };
                action_reply(game.on_action(&mut ctx, player, &other))
            }
        }
    }
}
