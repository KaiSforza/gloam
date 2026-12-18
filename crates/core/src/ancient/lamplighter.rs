use super::{Ancient, AncientSpec, Boon, Cost as C, Gain as G};
use crate::card::CardId;
use crate::card::CardRarity;
use crate::character::Character;

/// Gifts of light: gold, cards, a thinner deck.
pub struct Lamplighter;

impl AncientSpec for Lamplighter {
    fn id(&self) -> Ancient {
        Ancient::Lamplighter
    }
    fn name(&self) -> &'static str {
        "Orrin the Lamplighter"
    }
    fn greeting(&self, who: Character) -> &'static str {
        match who {
            Character::Haunter => {
                "Ah. A shade on my road. Take a light anyway, wanderer. The Mire is dark."
            }
            Character::Keeper => {
                "Another keeper of flames! Come, wanderer, sit by my light. The Mire is dark."
            }
        }
    }
    fn prompt(&self, who: Character) -> &'static str {
        match who {
            Character::Haunter => {
                "Take what you need, friend. A gift burns free; a bargain burns something of yours."
            }
            Character::Keeper => {
                "Choose, fellow lamp-bearer. A gift burns free; a bargain burns something of yours."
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
            gift(G::GainCard(CardId::VenomKiss)),
            gift(G::GainCard(CardId::Flurry)),
            gift(G::GainCard(CardId::Gale)),
            gift(G::RemoveCards {
                card: CardId::Cut,
                count: 1,
            }),
        ]
    }
    fn bargains(&self) -> Vec<Boon> {
        let deal = Boon::bargain;
        let rare = G::CardChoice(Some(CardRarity::Rare));
        vec![
            deal(rare, C::Gold(75)),
            deal(G::RandomRelic, C::HpPercent(15)),
            deal(G::Gold(150), C::MaxHpPercent(10)),
        ]
    }
}

const ART: [&str; 30] = [
    "                                                                          ▄▄▄▄▄▄▄▄▄▄▄",
    "                                                                      ▄▄██▀▀░░░░░░░▀▀██▄▄",
    "                                                                    ▄██▀░░░░▒▒▒▒▒▒▒░░░░▀██▄",
    "                                                                   ██▀░░░▒▒▒▓▓▓▓▓▓▓▒▒▒░░░▀██",
    "                                                                  ▐█░░░▒▒▓▓██◉◉◉◉◉██▓▓▒▒░░░█▌",
    "                                              ▄▄▄▄▄▄▄▄             ██▄░░░▒▒▒▓▓▓▓▓▓▓▒▒▒░░░▄██",
    "                                           ▄▄██▀▀▀▀▀▀██▄▄           ▀██▄░░░░▒▒▒▒▒▒▒░░░░▄██▀",
    "                                         ▄██▀▀        ▀▀██▄           ▀▀██▄▄░░░░░░░▄▄██▀▀",
    "                                        ██▀   ▄▄▄▄▄▄▄▄   ▀██              ▀▀▀█████▀▀▀",
    "                                       ██▀   ▐█▀    ▀█▌   ▀██                ▐█▌",
    "        ▄▄▄▄▄                          ██    █  ◉    ◉  █    ██              ▐█▌",
    "       ▐░◉◉◉░▌                         ██▄   ▀█▄▄▄▄▄▄█▀   ▄██                ▐█▌",
    "        ▀███▀                           ▄▄████████████████▄▄█▀               ▐█▌",
    "          █                          ▄▄██▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀██▄▄              ▐█▌                      ▄▄▄▄▄",
    "          █                              █▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓█             ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄           ▐░◉◉◉░▌",
    "         ▐█▌                            █▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓▓▓█         ▄▄█████████████████▌            ▀███▀",
    "         ▐█▌                          █▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓█      ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀██              █",
    "         ▐█▌                         █▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓▓▓█             ▐█▌                        █",
    "         ▐█▌                        █▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓▓▓▓│█            ▐█▌                       ▐█▌",
    "         ▐█▌                       █▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓▓▓▓│▓▓█           ▐█▌                       ▐█▌",
    "         ▐█▌                      █▒▒│▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒█          ▐█▌                       ▐█▌",
    "         ▐█▌                    █▒▒│▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒▒│▒▒█        ▐█▌                       ▐█▌",
    "         ▐█▌                   █▒▒│▒▒▒▒▒│▒▒▒▒▒┃▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒█       ▐█▌                       ▐█▌",
    "         ▐█▌                  █▒▒│▒▒▒▒▒│▒▒▒▒▒│▄█▄▒▒│▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒▒│█      ▐█▌                       ▐█▌",
    "         ▐█▌                 █▒▒│▒▒▒▒▒│▒▒▒▒▒│▒█◉█▒│▒▒▒┃▒│▒▒▒▒▒│▒▒▒▒▒│▒▒█     ▐█▌                       ▐█▌",
    "       ▄▄▄███▄▄▄            █░░│░░░░░│░░░░░│░░▀█▀│░░░░▄█▄░░░░│░░░░░│░░░░█    ▐█▌                     ▄▄▄███▄▄▄",
    "                           █░░│░░░░░│░░░░░│░░░░░│░░░░░█◉█░░░│░░░░░│░░░░░│█   ▐█▌",
    "                         █░░│░░░░░│░░░░░│░░░░░│░░░░░│░▀█▀░│░░░░░│░░░░░│░░░░█ ▐█▌",
    "                        █░░│░░░░░│░░░░░│░░░░░│░░░░░│░░░░░│░░░░░│░░░░░│░░░░░│█▐█▌",
    "                       █░░│░░░░░│░░░░░│░░░░░│░░░░░│░░░░░│░░░░░│░░░░░│░░░░░│░░██▌",
];
