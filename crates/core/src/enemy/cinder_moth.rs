use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::card::CardId;
use crate::seed::Rng;

pub struct CinderMoth;

impl EnemySpec for CinderMoth {
    fn kind(&self) -> EnemyKind {
        EnemyKind::CinderMoth
    }
    fn name(&self) -> &'static str {
        "Cinder Moth"
    }
    fn blurb(&self) -> &'static str {
        "Dusts you with Burn cards that hurt while in your hand."
    }
    fn hp_range(&self) -> (i32, i32) {
        (14, 18)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ╲╲╲      ╱╱╱",
            "   ╲╲╲╭──╮╱╱╱",
            "  ╱╱╱▒│◉◉│▒╲╲╲",
            " ╱╱╱▒▒╰┬┬╯▒▒╲╲╲",
            "        ││",
            "        ╵╵",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::MothDust, EnemyMove::MothSwoop]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::MothDust => "Dust",
            EnemyMove::MothSwoop => "Swoop",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::MothDust => vec![AddCard {
                card: CardId::Burn,
                count: 1,
            }],
            EnemyMove::MothSwoop => vec![Attack { damage: 6, hits: 1 }],
            _ => vec![],
        }
    }
    fn first_move(&self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if rng.chance(60) { MothDust } else { MothSwoop }
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;

        if prev == MothDust || !rng.chance(60) {
            MothSwoop
        } else {
            MothDust
        }
    }
}
