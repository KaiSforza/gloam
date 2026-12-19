use super::{Ancient, AncientSpec, Boon, Cost as C, Gain as G};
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
            gift(G::Relic(RelicId::WardensKeyring)),
            gift(G::Relic(RelicId::BarrowDust)),
        ]
    }
    fn bargains(&self) -> Vec<Boon> {
        let deal = Boon::bargain;
        vec![
            deal(G::Relic(RelicId::SextonsSpade), C::MaxHpPercent(8)),
            deal(G::Relic(RelicId::BloodLedger), C::HpPercent(20)),
            deal(G::Relic(RelicId::GraveWax), C::HpPercent(15)),
            deal(G::Relic(RelicId::ReapersTally), C::MaxHpPercent(10)),
            Boon::intrinsic(RelicId::BloodiedBanner),
            Boon::intrinsic(RelicId::ObsidianCrown),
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
