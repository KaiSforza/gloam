use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;
use crate::event::Event;

pub struct Chandelier;

/// Chandelier's own effect: exhaust your hand, then draw and gain Energy for each.
const EXHAUST_FOR_CARDS_AND_ENERGY: Custom = Custom {
    name: "chandelier",
    text: |_| "Exhaust your hand. Draw that many. Gain that much Energy.".to_string(),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, _| {
        let hand = std::mem::take(&mut c.hand);
        let n = hand.len();
        for card in hand {
            c.exhaust_card(card);
        }
        c.draw_cards(n as u32);
        c.player.energy += n as i32;
        c.events.push(Event::EnergyChanged {
            energy: c.player.energy,
        });
    },
};

impl CardSpec for Chandelier {
    fn id(&self) -> CardId {
        CardId::Chandelier
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Chandelier", 0, CardKind::Skill, CardTarget::None, vec![]).x_cost(false)
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.custom(&EXHAUST_FOR_CARDS_AND_ENERGY, 0);
        if up > 0 {
            s.draw(1);
        }
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╻ ╻ ╻", "╭─┴─┴─┴─╮", "╰─┬─┬─┬─╯", "  ╵ ╵ ╵", "   ╷"]
    }
}
