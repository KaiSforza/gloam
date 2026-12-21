use super::{AiCtx, EnemyKind, EnemyMove, EnemySpec, MoveDef};
use crate::seed::Rng;
use crate::status::Status;

pub struct HexedStag;

pub const BELLOW: EnemyMove = EnemyMove::new(EnemyKind::HexedStag, 0);
pub const GORE: EnemyMove = EnemyMove::new(EnemyKind::HexedStag, 1);
pub const CHARGE: EnemyMove = EnemyMove::new(EnemyKind::HexedStag, 2);

impl EnemySpec for HexedStag {
    fn kind(&self) -> EnemyKind {
        EnemyKind::HexedStag
    }
    fn name(&self) -> &'static str {
        "Hexed Stag"
    }
    fn blurb(&self) -> &'static str {
        "Bellows to grow stronger and leave you exposed, then gores and charges."
    }
    fn hp_range(&self) -> (i32, i32) {
        (62, 68)
    }
    fn art(&self) -> &'static [&'static str] {
        &[
            "     ╲    ╷│     ╱",
            "      ╲ ╷ ││    ╱╱",
            "      ╲╲  ││╷  ╱╱",
            "       ╲╲ ││╱ ╱╱        ⌬",
            "        ╲╲│╱│╱╱       ⠢",
            "         ╭┴┴┴╮      ⎔   ⠒",
            "        ╱▓╱▓╱│    ⠢   ⠒   ⠔",
            " ⠐    ╱░▓▓◉▓◉│  ⠒   ⠔ ⎔ ⠢",
            "⠒⠔ ▼╱░▼▲▼▲▼▒░╰──────────╮",
            "⠢   ╶──────╮▒▒░░▒▒⌬░╲╲░░│ ⠒",
            "           │░▒▒░░▒▒▒░╲╲▒│ ⠢",
            "           ╰─┬──┬───┬──┬╯",
            "             │  │   │  │ ⠔",
            "           ⠢ │  ╵   ╵ ⠔│",
            "          ⠒⠔ ╵ ⠢⠒ ⠔    ╵ ⠒⠢",
        ]
    }
    fn moves(&self) -> &'static [MoveDef] {
        const MOVES: &[MoveDef] = &[
            MoveDef::new("Bellow", |s| {
                s.apply_self(Status::Strength, 2)
                    .apply(Status::Vulnerable, 1);
            }),
            MoveDef::new("Gore", |s| {
                s.damage(15, 1);
            }),
            MoveDef::new("Charge", |s| {
                s.damage(8, 2).block(8);
            }),
        ];
        MOVES
    }
    fn first_move(&self, _rng: &mut Rng) -> EnemyMove {
        BELLOW
    }
    fn next_move(&self, prev: EnemyMove, _ctx: &AiCtx, _rng: &mut Rng) -> EnemyMove {
        match prev {
            BELLOW => GORE,
            GORE => CHARGE,
            _ => BELLOW,
        }
    }
}
