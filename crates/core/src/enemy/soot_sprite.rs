use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveAction};
use crate::card::CardId;
use crate::seed::Rng;

pub struct SootSprite;

impl EnemySpec for SootSprite {
    fn kind(&self) -> EnemyKind {
        EnemyKind::SootSprite
    }
    fn name(&self) -> &'static str {
        "Soot Sprite"
    }
    fn blurb(&self) -> &'static str {
        "Small and fleeting; flits twice, or smudges your hand with Haze."
    }
    fn hp_range(&self) -> (i32, i32) {
        (20, 24)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "  ·   ·",
            " ╭╮░",
            "╱░◉▒◉╲ ·",
            "╲░░▒╱╌·",
            "  · ·",
        ]
    }
    fn moves(&self) -> &'static [EnemyMove] {
        &[EnemyMove::SpriteFlit, EnemyMove::SpriteSmudge]
    }
    fn move_name(&self, mv: EnemyMove) -> &'static str {
        match mv {
            EnemyMove::SpriteFlit => "Flit",
            EnemyMove::SpriteSmudge => "Smudge",
            _ => "",
        }
    }
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction> {
        use MoveAction::*;
        match mv {
            EnemyMove::SpriteFlit => vec![Attack { damage: 5, hits: 2 }],
            EnemyMove::SpriteSmudge => vec![AddCard {
                card: CardId::Haze,
                count: 1,
            }],
            _ => vec![],
        }
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        EnemyMove::SpriteFlit
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match prev {
            SpriteSmudge => SpriteFlit,
            _ => {
                if rng.chance(40) {
                    SpriteSmudge
                } else {
                    SpriteFlit
                }
            }
        }
    }
}
