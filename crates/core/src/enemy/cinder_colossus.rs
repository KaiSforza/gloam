use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::card::CardId;
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct CinderColossus;

impl EnemySpec for CinderColossus {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CinderColossus
    }
    fn name(&self) -> &'static str {
        "Cinder Colossus"
    }
    fn blurb(&self) -> &'static str {
        "Elite: stokes its fires for Thorns, rains Embers, and stomps you vulnerable."
    }
    fn hp_range(&self) -> (i32, i32) {
        (150, 160)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "    ▲  ·▲▲▲▲·  ▲",
            "   ╭────────────╮",
            "  ╱▓▓╲──╮▒▒╭──╱▓▓╲",
            "  │▓▓◉▓▓╲▒▒╱▓▓◉▓▓│",
            " ◂┤▓▓▓╲▒▒▒▒▒▒╱▓▓▓├▸",
            "◂─┤▓▓╱▒▓▓▓▓▓▓▒╲▓▓├─▸",
            "  │▓▓╲▒▒▓▓▓▓▒▒╱▓▓│",
            "  ╰┬┬┬╯      ╰┬┬┬╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[
            EnemyMove::ColossusStoke,
            EnemyMove::ColossusEmbers,
            EnemyMove::ColossusStomp,
        ]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::ColossusStoke => "Stoke",
            EnemyMove::ColossusEmbers => "Embers",
            EnemyMove::ColossusStomp => "Stomp",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::ColossusStoke => {
                s.block(15).apply_self(Status::Thorns, 3);
            }
            EnemyMove::ColossusEmbers => {
                s.damage(8, 1).add_to_discard(CardId::Burn, 2);
            }
            EnemyMove::ColossusStomp => {
                s.damage(20, 1).apply(Status::Vulnerable, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::ColossusStoke
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            ColossusStoke => ColossusEmbers,
            ColossusEmbers => ColossusStomp,
            _ => ColossusStoke,
        }
    }
}
