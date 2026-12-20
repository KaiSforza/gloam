use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec};
use crate::card::CardId;
use crate::effect::Script;
use crate::seed::Rng;
use crate::status::Status;

pub struct EmberImp;

impl EnemySpec for EmberImp {
    fn kind(&self) -> EnemyKind {
        EnemyKind::EmberImp
    }
    fn name(&self) -> &'static str {
        "Ember Imp"
    }
    fn blurb(&self) -> &'static str {
        "Sparks, or cackles to grow stronger and toss a Burn into your deck."
    }
    fn hp_range(&self) -> (i32, i32) {
        (24, 28)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            " ▲       ▲",
            "╱▓╲─────╱▓╲",
            "│▓◉▓▓▓▓▓◉▓│",
            "╰╮▓▒▒▒▒▒▓╭╯",
            " ╵╵     ╵╵",
            "    · ·",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::ImpSpark, EnemyMove::ImpCackle]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::ImpSpark => "Spark",
            EnemyMove::ImpCackle => "Cackle",
            _ => "",
        }
    }
    fn script(&self, mv: EnemyMove, s: &mut Script) {
        match mv {
            EnemyMove::ImpSpark => {
                s.damage(6, 1);
            }
            EnemyMove::ImpCackle => {
                s.apply_self(Status::Strength, 1)
                    .add_to_discard(CardId::Burn, 1);
            }
            _ => {}
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::ImpSpark
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            ImpCackle => ImpSpark,
            _ => {
                if rng.chance(40) {
                    ImpCackle
                } else {
                    ImpSpark
                }
            }
        }
    }
}
