//! Enemy colours: one table entry per enemy, picked by an exhaustive match so a new enemy
//! is a compile error until it has colours.

use gloam_core::enemy::EnemyKind;
use ratatui::style::Color;

/// The colours of an enemy: its outline, its body, a touch of accent, and its eyes.
#[derive(Clone, Copy)]
pub struct EnemyPalette {
    pub outline: Color,
    pub fill: Color,
    pub accent: Color,
    pub eye: Color,
}

const MIRE_LEECH: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(178, 112, 116),
    fill: Color::Rgb(118, 66, 78),
    accent: Color::Rgb(214, 130, 130),
    eye: Color::Rgb(255, 84, 84),
};
const BOG_WISP: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(110, 214, 204),
    fill: Color::Rgb(64, 152, 156),
    accent: Color::Rgb(196, 255, 244),
    eye: Color::Rgb(224, 255, 255),
};
const ROT_HOUND: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(190, 132, 98),
    fill: Color::Rgb(126, 86, 64),
    accent: Color::Rgb(228, 178, 128),
    eye: Color::Rgb(255, 88, 44),
};
const LANTERN_TOAD: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(132, 186, 98),
    fill: Color::Rgb(84, 126, 62),
    accent: Color::Rgb(255, 224, 110),
    eye: Color::Rgb(255, 232, 130),
};
const CINDER_MOTH: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(222, 160, 116),
    fill: Color::Rgb(156, 106, 84),
    accent: Color::Rgb(255, 146, 64),
    eye: Color::Rgb(255, 124, 44),
};
const HOLLOW_PILGRIM: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(184, 184, 196),
    fill: Color::Rgb(112, 112, 128),
    accent: Color::Rgb(226, 206, 156),
    eye: Color::Rgb(255, 214, 124),
};
const SPORE_CLUSTER: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(164, 186, 120),
    fill: Color::Rgb(112, 134, 84),
    accent: Color::Rgb(236, 236, 156),
    eye: Color::Rgb(255, 232, 124),
};
const SPORELING: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(178, 198, 134),
    fill: Color::Rgb(122, 144, 92),
    accent: Color::Rgb(240, 240, 170),
    eye: Color::Rgb(255, 236, 140),
};
const GUTTER_RAT: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(172, 150, 126),
    fill: Color::Rgb(116, 98, 82),
    accent: Color::Rgb(228, 168, 168),
    eye: Color::Rgb(244, 74, 74),
};
const DROWNED_WARDEN: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(122, 164, 188),
    fill: Color::Rgb(74, 108, 132),
    accent: Color::Rgb(160, 214, 180),
    eye: Color::Rgb(124, 255, 206),
};
const TWIN_BELL: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(224, 186, 104),
    fill: Color::Rgb(168, 136, 74),
    accent: Color::Rgb(255, 234, 158),
    eye: Color::Rgb(255, 214, 108),
};
const MOTHER_MIRE: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(164, 122, 186),
    fill: Color::Rgb(106, 74, 128),
    accent: Color::Rgb(222, 170, 232),
    eye: Color::Rgb(255, 86, 150),
};
const MARSH_CRAWLER: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(132, 162, 88),
    fill: Color::Rgb(86, 108, 58),
    accent: Color::Rgb(198, 218, 116),
    eye: Color::Rgb(255, 96, 64),
};
const CANDLE_WRAITH: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(238, 220, 176),
    fill: Color::Rgb(196, 176, 136),
    accent: Color::Rgb(255, 196, 96),
    eye: Color::Rgb(255, 176, 64),
};
const TALLOW_BRUTE: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(222, 198, 148),
    fill: Color::Rgb(172, 146, 106),
    accent: Color::Rgb(255, 206, 116),
    eye: Color::Rgb(255, 114, 64),
};
const MIRE_MIDGE: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(160, 160, 118),
    fill: Color::Rgb(112, 112, 86),
    accent: Color::Rgb(216, 216, 156),
    eye: Color::Rgb(255, 96, 96),
};
const HEXED_STAG: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(186, 158, 220),
    fill: Color::Rgb(118, 96, 158),
    accent: Color::Rgb(236, 206, 148),
    eye: Color::Rgb(255, 106, 206),
};
const GRAVE_DIGGER: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(150, 140, 120),
    fill: Color::Rgb(98, 88, 74),
    accent: Color::Rgb(190, 170, 110),
    eye: Color::Rgb(255, 200, 90),
};
const SHROUD_WIDOW: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(196, 170, 200),
    fill: Color::Rgb(120, 96, 130),
    accent: Color::Rgb(236, 210, 236),
    eye: Color::Rgb(255, 100, 170),
};
const CAIRN_CRAWLER: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(150, 156, 160),
    fill: Color::Rgb(100, 106, 112),
    accent: Color::Rgb(188, 200, 170),
    eye: Color::Rgb(120, 230, 200),
};
const WAKE_MOURNER: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(176, 176, 206),
    fill: Color::Rgb(104, 104, 140),
    accent: Color::Rgb(210, 214, 255),
    eye: Color::Rgb(170, 200, 255),
};
const OSSUARY_KNIGHT: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(214, 208, 190),
    fill: Color::Rgb(140, 134, 118),
    accent: Color::Rgb(244, 230, 170),
    eye: Color::Rgb(150, 255, 220),
};
const REED_SHADE: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(150, 190, 150),
    fill: Color::Rgb(86, 120, 92),
    accent: Color::Rgb(210, 240, 190),
    eye: Color::Rgb(190, 255, 160),
};
const GLASS_GOLEM: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(120, 124, 150),
    fill: Color::Rgb(70, 72, 96),
    accent: Color::Rgb(200, 210, 255),
    eye: Color::Rgb(255, 150, 90),
};
const MORTSAFE: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(150, 156, 164),
    fill: Color::Rgb(98, 104, 114),
    accent: Color::Rgb(200, 188, 150),
    eye: Color::Rgb(255, 180, 90),
};
const PALLBEARER: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(168, 150, 126),
    fill: Color::Rgb(110, 96, 78),
    accent: Color::Rgb(214, 190, 140),
    eye: Color::Rgb(255, 170, 90),
};
const SEXTON: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(200, 176, 210),
    fill: Color::Rgb(110, 86, 130),
    accent: Color::Rgb(240, 214, 150),
    eye: Color::Rgb(120, 255, 210),
};
const SOOT_SPRITE: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(150, 150, 160),
    fill: Color::Rgb(84, 84, 96),
    accent: Color::Rgb(200, 160, 130),
    eye: Color::Rgb(255, 150, 60),
};
const HAIL_WISP: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(170, 214, 240),
    fill: Color::Rgb(100, 150, 190),
    accent: Color::Rgb(230, 246, 255),
    eye: Color::Rgb(240, 252, 255),
};
const CINDER_HOUND: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(210, 120, 90),
    fill: Color::Rgb(130, 66, 52),
    accent: Color::Rgb(255, 170, 70),
    eye: Color::Rgb(255, 210, 80),
};
const ASH_WRETCH: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(176, 170, 162),
    fill: Color::Rgb(110, 106, 100),
    accent: Color::Rgb(214, 200, 170),
    eye: Color::Rgb(255, 90, 60),
};
const THUNDERHEAD: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(150, 160, 206),
    fill: Color::Rgb(88, 96, 140),
    accent: Color::Rgb(255, 236, 120),
    eye: Color::Rgb(255, 244, 150),
};
const CINDER_COLOSSUS: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(200, 110, 70),
    fill: Color::Rgb(120, 60, 44),
    accent: Color::Rgb(255, 180, 60),
    eye: Color::Rgb(255, 230, 100),
};
const ASHEN_TEMPEST: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(190, 196, 226),
    fill: Color::Rgb(104, 110, 150),
    accent: Color::Rgb(255, 220, 100),
    eye: Color::Rgb(255, 120, 60),
};
const LAMPWRIGHT: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(240, 196, 110),
    fill: Color::Rgb(160, 120, 60),
    accent: Color::Rgb(255, 240, 160),
    eye: Color::Rgb(255, 255, 200),
};
const BARROW_CROW: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(110, 110, 140),
    fill: Color::Rgb(60, 60, 84),
    accent: Color::Rgb(200, 180, 120),
    eye: Color::Rgb(255, 110, 110),
};
const GRAVEL_GHOUL: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(140, 160, 120),
    fill: Color::Rgb(88, 104, 76),
    accent: Color::Rgb(190, 200, 140),
    eye: Color::Rgb(255, 230, 100),
};
const TOMB_WIGHT: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(150, 200, 210),
    fill: Color::Rgb(84, 118, 130),
    accent: Color::Rgb(220, 250, 255),
    eye: Color::Rgb(120, 255, 230),
};
const COFFIN_MIMIC: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(160, 120, 90),
    fill: Color::Rgb(104, 70, 50),
    accent: Color::Rgb(240, 220, 170),
    eye: Color::Rgb(255, 60, 60),
};
const BONE_PIPER: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(220, 214, 190),
    fill: Color::Rgb(150, 144, 124),
    accent: Color::Rgb(255, 200, 120),
    eye: Color::Rgb(255, 170, 90),
};
const WINDING_SHEET: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(230, 226, 236),
    fill: Color::Rgb(168, 164, 184),
    accent: Color::Rgb(200, 200, 255),
    eye: Color::Rgb(110, 110, 170),
};
const HOLLOW_PENITENT: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(170, 150, 150),
    fill: Color::Rgb(110, 90, 92),
    accent: Color::Rgb(255, 120, 120),
    eye: Color::Rgb(255, 200, 160),
};
const RELIQUARY: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(224, 196, 120),
    fill: Color::Rgb(150, 126, 70),
    accent: Color::Rgb(255, 240, 170),
    eye: Color::Rgb(170, 255, 240),
};
const CAIRN_KING: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(190, 170, 140),
    fill: Color::Rgb(120, 104, 86),
    accent: Color::Rgb(255, 215, 100),
    eye: Color::Rgb(255, 90, 70),
};
const EMBER_IMP: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(240, 130, 90),
    fill: Color::Rgb(150, 70, 50),
    accent: Color::Rgb(255, 200, 80),
    eye: Color::Rgb(255, 240, 120),
};
const SLAG_BEETLE: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(130, 120, 130),
    fill: Color::Rgb(80, 70, 84),
    accent: Color::Rgb(255, 150, 60),
    eye: Color::Rgb(255, 200, 60),
};
const GALE_HARRIER: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(150, 200, 230),
    fill: Color::Rgb(90, 130, 160),
    accent: Color::Rgb(240, 250, 255),
    eye: Color::Rgb(255, 255, 150),
};
const SOOT_HAG: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(140, 130, 120),
    fill: Color::Rgb(84, 76, 70),
    accent: Color::Rgb(200, 160, 220),
    eye: Color::Rgb(190, 255, 120),
};
const CHARRED_ZEALOT: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(160, 130, 110),
    fill: Color::Rgb(100, 78, 64),
    accent: Color::Rgb(255, 210, 90),
    eye: Color::Rgb(255, 150, 40),
};
const STATIC_WISP: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(200, 210, 255),
    fill: Color::Rgb(120, 130, 190),
    accent: Color::Rgb(255, 255, 140),
    eye: Color::Rgb(225, 235, 255),
};
const SMOKE_DRAKE: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(150, 150, 170),
    fill: Color::Rgb(90, 90, 110),
    accent: Color::Rgb(255, 140, 70),
    eye: Color::Rgb(255, 180, 60),
};
const OBSIDIAN_SENTINEL: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(120, 110, 150),
    fill: Color::Rgb(60, 52, 84),
    accent: Color::Rgb(190, 150, 255),
    eye: Color::Rgb(255, 90, 200),
};
const SLAG_TITAN: EnemyPalette = EnemyPalette {
    outline: Color::Rgb(210, 140, 90),
    fill: Color::Rgb(130, 80, 56),
    accent: Color::Rgb(255, 220, 110),
    eye: Color::Rgb(255, 120, 40),
};

pub fn enemy_palette(kind: EnemyKind) -> EnemyPalette {
    match kind {
        EnemyKind::MireLeech => MIRE_LEECH,
        EnemyKind::BogWisp => BOG_WISP,
        EnemyKind::RotHound => ROT_HOUND,
        EnemyKind::LanternToad => LANTERN_TOAD,
        EnemyKind::CinderMoth => CINDER_MOTH,
        EnemyKind::HollowPilgrim => HOLLOW_PILGRIM,
        EnemyKind::SporeCluster => SPORE_CLUSTER,
        EnemyKind::Sporeling => SPORELING,
        EnemyKind::GutterRat => GUTTER_RAT,
        EnemyKind::DrownedWarden => DROWNED_WARDEN,
        EnemyKind::TwinBell => TWIN_BELL,
        EnemyKind::MotherMire => MOTHER_MIRE,
        EnemyKind::MarshCrawler => MARSH_CRAWLER,
        EnemyKind::CandleWraith => CANDLE_WRAITH,
        EnemyKind::TallowBrute => TALLOW_BRUTE,
        EnemyKind::MireMidge => MIRE_MIDGE,
        EnemyKind::HexedStag => HEXED_STAG,
        EnemyKind::GraveDigger => GRAVE_DIGGER,
        EnemyKind::ShroudWidow => SHROUD_WIDOW,
        EnemyKind::CairnCrawler => CAIRN_CRAWLER,
        EnemyKind::WakeMourner => WAKE_MOURNER,
        EnemyKind::OssuaryKnight => OSSUARY_KNIGHT,
        EnemyKind::ReedShade => REED_SHADE,
        EnemyKind::GlassGolem => GLASS_GOLEM,
        EnemyKind::Mortsafe => MORTSAFE,
        EnemyKind::Pallbearer => PALLBEARER,
        EnemyKind::Sexton => SEXTON,
        EnemyKind::SootSprite => SOOT_SPRITE,
        EnemyKind::HailWisp => HAIL_WISP,
        EnemyKind::CinderHound => CINDER_HOUND,
        EnemyKind::AshWretch => ASH_WRETCH,
        EnemyKind::Thunderhead => THUNDERHEAD,
        EnemyKind::CinderColossus => CINDER_COLOSSUS,
        EnemyKind::AshenTempest => ASHEN_TEMPEST,
        EnemyKind::Lampwright => LAMPWRIGHT,
        EnemyKind::BarrowCrow => BARROW_CROW,
        EnemyKind::GravelGhoul => GRAVEL_GHOUL,
        EnemyKind::TombWight => TOMB_WIGHT,
        EnemyKind::CoffinMimic => COFFIN_MIMIC,
        EnemyKind::BonePiper => BONE_PIPER,
        EnemyKind::WindingSheet => WINDING_SHEET,
        EnemyKind::HollowPenitent => HOLLOW_PENITENT,
        EnemyKind::Reliquary => RELIQUARY,
        EnemyKind::CairnKing => CAIRN_KING,
        EnemyKind::EmberImp => EMBER_IMP,
        EnemyKind::SlagBeetle => SLAG_BEETLE,
        EnemyKind::GaleHarrier => GALE_HARRIER,
        EnemyKind::SootHag => SOOT_HAG,
        EnemyKind::CharredZealot => CHARRED_ZEALOT,
        EnemyKind::StaticWisp => STATIC_WISP,
        EnemyKind::SmokeDrake => SMOKE_DRAKE,
        EnemyKind::ObsidianSentinel => OBSIDIAN_SENTINEL,
        EnemyKind::SlagTitan => SLAG_TITAN,
    }
}
