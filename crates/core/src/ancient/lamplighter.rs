use super::{Ancient, AncientSpec, Boon, Cost as C, Emblem, Gain as G};
use crate::character::Character;
use crate::relic::RelicId;

/// Light: energy, cards, gold and early Strength.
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
            Character::Witch => {
                "Even a mushroom wants a light to walk by. Come, Witch. The Mire is dark."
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
            Character::Witch => {
                "Pick what will grow in your hands. A gift burns free; a bargain burns something of yours."
            }
        }
    }
    fn art(&self) -> &'static [&'static str] {
        &ART
    }
    fn emblem(&self) -> Emblem {
        // A hooded old figure holding a lantern out on a pole.
        [
            (" ▗██▖  ·  ", " BBBB  M  "),
            (" ▟██▙ ╭─╮ ", " BBBB FFF "),
            (" ████─│\u{f06d}│ ", " BBBBFFGF "), // fire
            (" ▟██▙ ╰─╯·", " BBBB FFFM"),
            ("▟████▙    ", "BBBBBB    "),
        ]
    }
    fn gifts(&self) -> Vec<Boon> {
        let gift = Boon::gift;
        vec![
            gift(G::Relic(RelicId::OrrinsTaper)),
            gift(G::Relic(RelicId::OilPurse)),
            gift(G::Relic(RelicId::PedlarsCoin)),
        ]
    }
    fn bargains(&self) -> Vec<Boon> {
        let deal = Boon::bargain;
        vec![
            deal(G::Relic(RelicId::BurningWick), C::HpPercent(20)),
            deal(G::Relic(RelicId::BeaconLens), C::MaxHpPercent(12)),
            deal(G::Relic(RelicId::MerchantsLamp), C::MaxHpPercent(8)),
            deal(G::Relic(RelicId::HagglersLamp), C::MaxHpPercent(8)),
            Boon::intrinsic(RelicId::TitheChest),
            Boon::intrinsic(RelicId::OverfullSatchel),
        ]
    }
}

const ART: [&str; 30] = [
    "                                                                              ╷",
    "                                                                         ╭────┴────╮",
    "                                                                      ╭──┴─────────┴──╮",
    "                                                                      │▒│░░░░░│░░░░░│▒│",
    "                                             ▄▄▄▄▄▄▄▄▄▄               │▒│░▒▓▓▓◉▓▓▓▒░│▒│",
    "                                         ▄▄▄██▀▀▀▀▀▀▀▀██▄▄▄           │▒│░░▒▓▓│▓▓▒░░│▒│",
    "                                       ▄██▀▀            ▀▀██▄         ╰──┬─────────┬──╯",
    "                                      ██▀ ▄▄▄▄▄      ▄▄▄▄▄ ▀██           ╰────┬────╯",
    "                                     ██▀ ▐─◉◉◉─▌    ▐─◉◉◉─▌ ▀██              ▐█▌",
    "                                    ██▀  ▐◉◉◉◉◉▌    ▐◉◉◉◉◉▌  ▀██             ▐█▌",
    "        ▄▄▄▄▄                       ██    ▀▀▀▀▀      ▀▀▀▀▀    ██             ▐█▌",
    "       ▐░◉◉◉░▌                      ██▄                      ▄██             ▐█▌",
    "        ▀███▀                        ▀██▄▄████████████████▄▄██▀              ▐█▌",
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
