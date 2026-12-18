use super::{Ancient, AncientSpec, Boon, Cost as C, Gain as G};
use crate::card::CardId;
use crate::card::CardRarity;
use crate::character::Character;

/// Bargains: blood for gold, cards and relics.
pub struct Gravewarden;

impl AncientSpec for Gravewarden {
    fn id(&self) -> Ancient {
        Ancient::Gravewarden
    }
    fn name(&self) -> &'static str {
        "Sethe, Gravewarden"
    }
    fn greeting(&self, who: Character) -> &'static str {
        match who {
            Character::Haunter => {
                "A shade, and still walking? Everything has a price, ghost. Name yours."
            }
            Character::Keeper => {
                "Lamp-bearer. You carry fire where the dead sleep. Everything has a price. Name yours."
            }
        }
    }
    fn prompt(&self, who: Character) -> &'static str {
        match who {
            Character::Haunter => {
                "Choose. A gift is a courtesy. A bargain is a debt, and the dead pay too."
            }
            Character::Keeper => {
                "Choose, Keeper. A gift is a courtesy. A bargain is a debt, and I always collect."
            }
        }
    }
    fn art(&self) -> &'static [&'static str] {
        &ART
    }
    fn gifts(&self) -> Vec<Boon> {
        let gift = Boon::gift;
        vec![
            gift(G::Gold(50)),
            gift(G::MaxHpPercent(10)),
            gift(G::CardChoice(None)),
        ]
    }
    fn bargains(&self) -> Vec<Boon> {
        let deal = Boon::bargain;
        let rare = G::CardChoice(Some(CardRarity::Rare));
        vec![
            deal(G::Gold(160), C::MaxHpPercent(10)),
            deal(G::Gold(90), C::MaxHpPercent(6)),
            deal(G::GainCard(CardId::Gale), C::MaxHpPercent(9)),
            deal(G::GainCard(CardId::Flurry), C::MaxHpPercent(9)),
            deal(G::RandomRelic, C::MaxHpPercent(10)),
            deal(G::RandomRelic, C::HpPercent(15)),
            deal(rare, C::Gold(75)),
        ]
    }
}

const ART: [&str; 30] = [
    "                                          ▄▄                            ▄▄",
    "                                          ▀██▄                        ▄██▀     ▄▄",
    "                                             ▀█▄    ▄▄▄▄▄▄▄▄▄▄▄▄    ▄█▀       ▐██▌",
    "                                               ▀█▄▄██▀▀▀▀▀▀▀▀▀▀██▄▄█▀        ▐████▌",
    "                                                ██▀ ◉          ◉ ▀██        ▐██████▌",
    "                                               ▐█  ◉◉◉        ◉◉◉  █▌        ▐████▌",
    "                                               ▐█ ◉◉◉◉◉      ◉◉◉◉◉ █▌         ▐██▌",
    "                                               ▐█  ◉◉◉        ◉◉◉  █▌          ██",
    "                                               ▐█   ◉          ◉   █▌          ██",
    "                                                ██▄    ▼▼▼▼▼▼    ▄██           ██",
    "                                     ▄▄▄██████▄▄ ▀██▄▄▄▄▄▄▄▄▄▄▄▄██▀▄▄██████▄▄▄ ██",
    "                                   ▄██▀▀▀▀▀▀▀▀██▄                  ▄██▀▀▀▀▀▀▀▀██▄",
    "                                  ██▀  ▄▄▄▄▄▄  ▀██                 ██▀  ▄▄▄▄▄▄ █▀██",
    "                                  ▀██▄▄▀▀▀▀▀▀▄▄██▀                 ▀██▄▄▀▀▀▀▀▀▄▄██▀",
    "                                       ▒▒│▒▒▒▒█▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓█│▒▒▒▒│▒ ██",
    "                                      ▒▒│▒▒▒▒│█═══════════║═══════════█▒▒▒▒│▒▒▒██",
    "                                     ▒▒│▒▒▒▒│█▓▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓▓█▒▒│▒▒▒▒██",
    "                                    ▒▒│▒▒▒▒│▒█▓▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓▓█▒│▒▒▒▒│██",
    "                                  ▒▒│▒▒▒▒│▒▒▒█════════════║════════════█▒▒▒▒│▒▒██│▒",
    "   ▲ ▲ ▲ ▲ ▲ ▲ ▲                 ▒▒│▒▒▒▒│▒▒▒█▓▓▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓▓▓█▒▒│▒▒▒██▒▒▒                ▲ ▲ ▲ ▲ ▲ ▲ ▲",
    "   │ │ │ │ │ │ │                ▒▒│▒▒▒▒│▒▒▒▒█▓▓▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓▓▓█▒│▒▒▒▒██▒▒▒▒               │ │ │ │ │ │ │",
    "   ╞═╪═╪═╪═╪═╪═╡               ▒▒│▒▒▒▒│▒▒▒▒│█═════════════║═════════════█│▒▒▒▒│██▒▒│▒▒              ╞═╪═╪═╪═╪═╪═╡",
    "   │ │ │ │ │ │ │              ▒▒│▒▒▒▒│▒▒▒▒│█▓▓▓▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓▓▓▓█▒▒▒│▒██▒│▒▒▒▒             │ │ │ │ │ │ │",
    "   │ │ │ │ │ │ │             ▒░│░░░░│░░░░│░█▓▓▓▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓▓▓▓█░░│░░██│░░░░│▒            │ │ │ │ │ │ │",
    "   ╞═╪═╪═╪═╪═╪═╡            ▒░│░░░░│░░░░│░░█══════════════║══════════════█░│░░░██░░░░│░░▒           ╞═╪═╪═╪═╪═╪═╡",
    "   │ │ │ │▄▄▄▄ │           ▒░│░░░░│░░░░│░░█▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█░░░░██░░░│░░░░▒          │ ▄▄▄▄│ │ │ │",
    "         ▐████▌       ▄▄▄▄░│░░░░│░░░░│░░░░█▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█░░│░██░│░░░░│░░░▒         ▐████▌",
    "         ▐█╋█▌       ▐████▌░░░░│░░░░│░░░░│█═══════════════║═══════════════█░│░░██│░░░░│░░░░│▒        ▐█╋█▌",
    "         ▐████▌      ▐█╋█▌░░░░│░░░░│░░░░│█▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█░░░██░░░░│░░░░│░░▒       ▐████▌",
    "        ▄▄████▄▄     ▐████▌░░│░░░░│░░░░│░█▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓║▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█░░░██░░░│░░░░│░░░░▒     ▄▄████▄▄",
];
