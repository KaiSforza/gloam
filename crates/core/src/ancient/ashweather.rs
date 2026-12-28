use super::{Ancient, AncientSpec, Boon, Cost as C, Emblem, Gain as G};
use crate::character::Character;
use crate::relic::RelicId;

/// Weather and mending: healing, Weak and Poison.
pub struct Ashweather;

impl AncientSpec for Ashweather {
    fn id(&self) -> Ancient {
        Ancient::Ashweather
    }
    fn name(&self) -> &'static str {
        "Mother Ashweather"
    }
    fn greeting(&self, who: Character) -> &'static str {
        match who {
            Character::Haunter => {
                "Oh, you poor thing, all mist and hunger. Sit, child. Let me mend what I can."
            }
            Character::Keeper => {
                "There you are, little flame-minder. Sit, child. Let me see what can be mended."
            }
            Character::Witch => {
                "Sit, child. You and your little cap could use a moment out of the rain."
            }
        }
    }
    fn prompt(&self, who: Character) -> &'static str {
        match who {
            Character::Haunter => {
                "Pick one, dear. Gifts are free as rain, but a bargain takes its pay in blood or coin."
            }
            Character::Keeper => {
                "Pick one, little ember. Gifts are free as rain; a bargain feeds my fire with your blood or coin."
            }
            Character::Witch => "Pick one, dear. A gift needs no tending, but a bargain has roots.",
        }
    }
    fn art(&self) -> &'static [&'static str] {
        &ART
    }
    fn emblem(&self) -> Emblem {
        // A ragged storm cloud, a bolt beneath it, and ash falling.
        [
            (" ░▒▓██▓▒░ ", " BBBBBBBB "),
            ("▓██▒██▓██▒", "BBBBBBBBBB"),
            (" ▀▓▀\u{f0e7}▀▒▀  ", " BBBGBBB  "), // bolt
            ("· ░  ▐  · ", "M M  G  M "),
            ("  · ░  · ░", "  M M  M M"),
        ]
    }
    fn gifts(&self) -> Vec<Boon> {
        let gift = Boon::gift;
        vec![
            gift(G::Relic(RelicId::MendersAsh)),
            gift(G::Relic(RelicId::Weatherglass)),
            gift(G::Relic(RelicId::PressedPosy)),
        ]
    }
    fn bargains(&self) -> Vec<Boon> {
        let deal = Boon::bargain;
        vec![
            deal(G::Relic(RelicId::RainCharm), C::MaxHpPercent(10)),
            deal(G::Relic(RelicId::AshfallHourglass), C::HpPercent(25)),
            deal(G::Relic(RelicId::Hailstone), C::HpPercent(15)),
            deal(G::Relic(RelicId::Fogbank), C::MaxHpPercent(8)),
            deal(G::Relic(RelicId::HeirloomLocket), C::MaxHpPercent(10)),
            Boon::intrinsic(RelicId::ChaliceOfRot),
            Boon::intrinsic(RelicId::AshCrown),
            Boon::intrinsic(RelicId::FurnaceDoor),
        ]
    }
}

const ART: [&str; 30] = [
    "",
    "",
    "                                         ▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
    "                                     ▄▄██▀▀▀▀▀▀▀▀▀▀▀▀▀▀██▄▄",
    "                                    ▄██▀▀              ▀▀██▄",
    "                                    ██▀╭─────╮    ╭─────╮▀██",
    "                                   ▐█▀ │ ◉◉◉ │─── │ ◉◉◉ │ ▀█▌",
    "                                   ▐█  │ ◉◉◉ │    │ ◉◉◉ │  █▌",
    "                                   ▐█  ╰─────╯    ╰─────╯  █▌",
    "                                   ▐█▄                    ▄█▌          ˚         ·",
    "                                    ▀██▄▄▄▄▄▄▄▀▄▄▀▄▄▄▄▄▄▄██▀           ╰╮     ╭╌╯                     ▄  ▄",
    "                                          ▄▄▄▄▄▄▄▄▄▄▄▄                  ╰╌╮  ╱                         ╲╱",
    "                                       ▄▄██▀▀▀▀▀▀▀▀▀▀██▄▄█                ╰╮╱                         ▄ ╲╱ ╱▄",
    "                           ▄▄▄▄      ▄██▀▀▒╱▒▒▒╱▒▒▒╱▒▒▒╱▀▀██▄             ╭╯╰╮                       ╲  ││╱╱",
    "                           ▀▀▀█      █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█             ╭╯  ╰╮                       ╲ │║╱",
    "                              █     █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒█           ·╯   ╭╯                        ╲│╱",
    "         ╭───╮                █    █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█            ░▒░╯                           ║",
    "         │░░░│               ▄██▄  █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█      ╭─────────────╮                      ║",
    "         │▒▒▒│               ▀██▀ █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒█    ╭┴░░░▒▒▓◉▓▒▒░░░┴╮                     ║",
    "         │▄█▄│                █  █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█  ╰╮╔═════════════╗╭╯                    ║",
    "        ▄█████▄               █ █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒█   ║▓▓▓▓▓▓▓▓▓▓▓▓▓║                      ║",
    "      ▄█████████▄             ██╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█  ║▓╭─────────╮▓║                      ║",
    "    ▄█▀▀▀▀▀▀▀▀▀▀▀█▄           █╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒█ ║▓╰─────────╯▓║                      ║",
    "     █ ▄▄▄  ▄▄▄  █           ██▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱▒▒▒╱█╚═════════════╝                      ║",
    "     █ █◉█  █▄█  █          █╱█░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░█ ▀▀▀    ▀▀▀                         ║",
    "     █ ▀▀▀  ▐█▌  █          █╱█░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░█                                    ║",
    "     █▄▄▄▄▄▄▐█▌▄▄█         █╱░█░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱█                                   ║",
    "                          █╱░░█╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░█                                  ║",
    "                         █╱░░░█░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱█                                 ║",
    "                        █╱░░░╱█░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░░╱░░█                                ║",
];
