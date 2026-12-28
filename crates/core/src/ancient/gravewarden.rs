use super::{Ancient, AncientSpec, Boon, Cost as C, Emblem, Gain as G};
use crate::character::Character;
use crate::relic::RelicId;

/// Death and blood: Block, and kills that feed you.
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
            Character::Witch => {
                "Witch. Mind where you plant that thing. Everything here has a name."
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
            Character::Witch => "Choose, Witch. A gift comes freely. A bargain takes root as debt.",
        }
    }
    fn art(&self) -> &'static [&'static str] {
        &ART
    }
    fn emblem(&self) -> Emblem {
        // A cemetery gate between two posts, with an eye watching from the arch.
        [
            (" ▄▄╭──╮▄▄ ", " BBFFFFBB "),
            (" ██│\u{f06e} │██ ", " BBFG FBB "), // eye
            (" ██├┬─┤██ ", " BBFFFFBB "),
            (" ██││ │██ ", " BBFF FBB "),
            (" ██││ │██ ", " BBFF FBB "),
        ]
    }
    fn gifts(&self) -> Vec<Boon> {
        let gift = Boon::gift;
        vec![
            gift(G::Relic(RelicId::WardensKeyring)),
            gift(G::Relic(RelicId::BarrowDust)),
            gift(G::Relic(RelicId::Crucible)),
        ]
    }
    fn bargains(&self) -> Vec<Boon> {
        let deal = Boon::bargain;
        vec![
            deal(G::Relic(RelicId::BrazierCoal), C::MaxHpPercent(10)),
            deal(G::Relic(RelicId::SextonsSpade), C::MaxHpPercent(8)),
            deal(G::Relic(RelicId::BloodLedger), C::HpPercent(20)),
            deal(G::Relic(RelicId::GraveWax), C::HpPercent(15)),
            deal(G::Relic(RelicId::ReapersTally), C::MaxHpPercent(10)),
            deal(G::Relic(RelicId::GraveRobbersHook), C::HpPercent(20)),
            Boon::intrinsic(RelicId::BoneChime),
            Boon::intrinsic(RelicId::BloodiedBanner),
            Boon::intrinsic(RelicId::ObsidianCrown),
        ]
    }
}

const ART: [&str; 30] = [
    "                                          ▄▄                            ▄▄",
    "                                          ▀██▄                        ▄██▀     ╷",
    "                                             ▀█▄    ▄▄▄▄▄▄▄▄▄▄▄▄    ▄█▀       ╭┤╲",
    "                                               ▀█▄▄██▀▀▀▀▀▀▀▀▀▀██▄▄█▀       ╭─╯│▓╲",
    "                                                ██▀╲───      ───╱▀██       ╭╯▓▓│▓▓╲",
    "                                               ▐█  ◉◉╲        ╱◉◉  █▌      ╰─╮▓│▓╭╯",
    "                                               ▐█   ◉◉        ◉◉   █▌        ╰─┬┬╯",
    "                                               ▐█   ╲─        ─╱   █▌          ██",
    "                                               ▐█                  █▌          ██",
    "                                                ██▄    ╞═╪╪═╡    ▄██           ██",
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
