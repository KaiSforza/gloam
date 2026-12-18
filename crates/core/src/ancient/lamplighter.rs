use super::{Ancient, AncientSpec, Boon, Cost as C, Gain as G};
use crate::card::CardId;
use crate::card::CardRarity;

/// Gifts of light: gold, cards, a thinner deck.
pub struct Lamplighter;

impl AncientSpec for Lamplighter {
    fn id(&self) -> Ancient {
        Ancient::Lamplighter
    }
    fn name(&self) -> &'static str {
        "Orrin the Lamplighter"
    }
    fn greeting(&self) -> &'static str {
        "Take a light, wanderer. The Mire is dark."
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
