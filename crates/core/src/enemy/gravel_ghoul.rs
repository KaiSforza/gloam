use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::seed::Rng;
use crate::status::Status;

pub struct GravelGhoul;

impl EnemySpec for GravelGhoul {
    fn kind(&self) -> EnemyKind {
        EnemyKind::GravelGhoul
    }
    fn name(&self) -> &'static str {
        "Gravel Ghoul"
    }
    fn blurb(&self) -> &'static str {
        "Claws, then gorges to grow stronger behind a little Block."
    }
    fn hp_range(&self) -> (i32, i32) {
        (42, 48)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╭──────╮",
            " ╱▓╲──╱▓▓▓╲",
            " │▓◉▓▓▓◉▓▓│",
            "╭┴▒╲╱╲╱▒▒▒┴╮",
            "│▒─┬──┬─▒▒▒▒│",
            "│▒▒╧──╧─▒▒▒▒│",
            "╰┬┬╯    ╰┬┬╯",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::GhoulClaw, EnemyMove::GhoulGorge]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::GhoulClaw => "Claw",
            EnemyMove::GhoulGorge => "Gorge",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::GhoulClaw => vec![Attack {
                damage: 10,
                hits: 1,
            }],
            EnemyMove::GhoulGorge => vec![
                Buff {
                    status: Status::Strength,
                    amount: 1,
                },
                Block(6),
            ],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::GhoulClaw
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            GhoulGorge => GhoulClaw,
            _ => {
                if rng.chance(35) {
                    GhoulGorge
                } else {
                    GhoulClaw
                }
            }
        }
    }
}
