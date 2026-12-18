use super::{Ancient, AncientSpec, Boon, Cost as C, Gain as G};
use crate::card::CardId;

/// Mends and reshapes: healing and thinning the deck.
pub struct Ashweather;

impl AncientSpec for Ashweather {
    fn id(&self) -> Ancient {
        Ancient::Ashweather
    }
    fn name(&self) -> &'static str {
        "Mother Ashweather"
    }
    fn greeting(&self) -> &'static str {
        "Sit, child. Let me see what can be mended."
    }
    fn art(&self) -> &'static [&'static str] {
        &ART
    }
    fn gifts(&self) -> Vec<Boon> {
        let gift = Boon::gift;
        vec![
            gift(G::HealFull),
            gift(G::MaxHpPercent(10)),
            gift(G::Gold(50)),
            gift(G::RemoveCards {
                card: CardId::Cut,
                count: 1,
            }),
        ]
    }
    fn bargains(&self) -> Vec<Boon> {
        let deal = Boon::bargain;
        vec![
            deal(
                G::RemoveCards {
                    card: CardId::Cut,
                    count: 2,
                },
                C::HpPercent(10),
            ),
            deal(
                G::RemoveCards {
                    card: CardId::Shroud,
                    count: 2,
                },
                C::HpPercent(10),
            ),
            deal(G::MaxHpPercent(20), C::Gold(75)),
            deal(G::RandomRelic, C::HpPercent(15)),
        ]
    }
}

const ART: [&str; 30] = [
    "",
    "",
    "",
    "",
    "",
    "",
    "                                            ▄▄▄▄▄▄▄",
    "                                          ▄██▀▀▀▀▀██▄",
    "                                         ██▀  ▄▄▄  ▀██",
    "                                        ▐█   ▐█◉◉█▌  █▌                     ░",
    "                                        ▐█▄   ▀▀▀▀  ▄█▌                   ░   ▒                       ▄  ▄",
    "                                         ▀▄▄▄▄▄▄▄▄▄▄▄▄                                                 ╲╱",
    "                                       ▄▄██▀▀▀▀▀▀▀▀▀▀██▄▄█            ░ ▒  ░                          ▄ ╲╱ ╱▄",
    "                           ▄▄▄▄      ▄██▀▀▒╱▒▒▒╱▒▒▒╱▒▒▒╱▀▀██▄           ░ ▒                          ╲  ││╱╱",
    "                           ▀▀▀█      █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█          ░  ░  ▒                         ╲ │║╱",
    "                              █     █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒█                                          ╲│╱",
    "                              █    █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█                                           ║",
    "                             ▄██▄  █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█     ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄                      ║",
    "                             ▀██▀ █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒█   ▐█░░░▒▒▒▓◉▓▒▒▒░░░█▌                    ║",
    "          ▄█▄                 █  █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█   ▀██▄▄▄▄▄▄▄▄▄▄▄██▀                     ║",
    "        ▄█████▄               █ █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒█   ▐████████████▌                       ║",
    "      ▄█████████▄             ██╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█  ▐█▒▒▒▒▒▒▒▒▒▒█▌                       ║",
    "    ▄█▀▀▀▀▀▀▀▀▀▀▀█▄           █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒█ ▐█▒▒▒▒▒▒▒▒▒▒█▌                       ║",
    "     █ ▄▄▄  ▄▄▄  █           ██▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█ ▀█▄▄▄▄▄▄▄▄█▀                        ║",
    "     █ █◉█  █▄█  █          █╱█░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░█ ▀▀▀    ▀▀▀                         ║",
    "     █ ▀▀▀  ▐█▌  █          █╱█░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░█                                    ║",
    "     █▄▄▄▄▄▄▐█▌▄▄█         █╱░█░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱█                                   ║",
    "                          █╱░░█╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░█                                  ║",
    "                         █╱░░░█░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱█                                 ║",
    "                        █╱░░░╱█░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░█                                ║",
];
