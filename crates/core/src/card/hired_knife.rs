use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;

pub struct HiredKnife;

/// Hired Knife's own effect: gold if this card's damage just killed its target.
const PAY_ON_KILL: Custom = Custom {
    name: "hired_knife_pay",
    text: |n| format!("If this kills, gain {n} gold."),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, n| {
        if c.card_killed {
            c.gold_gained += n;
        }
    },
};

impl CardSpec for HiredKnife {
    fn id(&self) -> CardId {
        CardId::HiredKnife
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Hired Knife",
            2,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        let (damage, gold) = if up > 0 { (24, 35) } else { (18, 25) };
        s.damage(damage, 1).custom(&PAY_ON_KILL, gold);
    }
    fn art(&self) -> [&'static str; 5] {
        ["     ╱", "    ╱▒", "   ╱▓╱", "  ╱█╱", "  ░╱"]
    }
}
