use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;

pub struct BrambleVeil;

/// Thorns that last through the enemies' turn and no longer, for the Skills that give Thorns
/// (Bramble Veil, Barbed Wick). The Powers (Briar Hide, Nettle Cap) give Thorns for the rest of
/// the fight, so a Skill you can play again and again must not.
pub(super) static THORNS_FOR_A_TURN: Custom = Custom {
    name: "thorns_for_a_turn",
    text: |n| format!("Gain {n} Thorns until your next turn."),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, n| c.gain_thorns_this_turn(n),
};

impl CardSpec for BrambleVeil {
    fn id(&self) -> CardId {
        CardId::BrambleVeil
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Haunter)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Bramble Veil", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.block(if up > 0 { 7 } else { 5 })
            .custom(&THORNS_FOR_A_TURN, 2);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ╲│╱ ╲│╱ ╲ ",
            "╱─┼──┼──┼─╲",
            "│ ╳  ╳  ╳ │",
            "│╱ ╲╱ ╲╱ ╲│",
            "╰─────────╯",
        ]
    }
}
