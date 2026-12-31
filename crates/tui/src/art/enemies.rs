//! Enemy portraits and the boss icons on the map, keyed by the kind the rules crate hands
//! out. The pictures are sprite files (`crates/art/data/enemies` and `bosses`); this maps a
//! kind to its file. A new kind does not compile until it is named here: name it
//! `"placeholder"` to opt in to the placeholder picture until it is drawn.

use gloam_art::Sprite;
use gloam_core::enemy::EnemyKind;

use super::Icon;

/// The file name of an enemy's sprite, without `.toml`; `"placeholder"` for one not yet
/// drawn (no file has that name, so the placeholder shows).
fn file(kind: EnemyKind) -> &'static str {
    match kind {
        EnemyKind::MireLeech => "mire_leech",
        EnemyKind::BogWisp => "bog_wisp",
        EnemyKind::RotHound => "rot_hound",
        EnemyKind::LanternToad => "lantern_toad",
        EnemyKind::CinderMoth => "cinder_moth",
        EnemyKind::HollowPilgrim => "hollow_pilgrim",
        EnemyKind::SporeCluster => "spore_cluster",
        EnemyKind::Sporeling => "sporeling",
        EnemyKind::GutterRat => "gutter_rat",
        EnemyKind::DrownedWarden => "drowned_warden",
        EnemyKind::TwinBell => "twin_bell",
        EnemyKind::MotherMire => "mother_mire",
        EnemyKind::MarshCrawler => "marsh_crawler",
        EnemyKind::CandleWraith => "candle_wraith",
        EnemyKind::TallowBrute => "tallow_brute",
        EnemyKind::MireMidge => "mire_midge",
        EnemyKind::HexedStag => "hexed_stag",
        EnemyKind::GraveDigger => "grave_digger",
        EnemyKind::ShroudWidow => "shroud_widow",
        EnemyKind::CairnCrawler => "cairn_crawler",
        EnemyKind::WakeMourner => "wake_mourner",
        EnemyKind::OssuaryKnight => "ossuary_knight",
        EnemyKind::Mortsafe => "mortsafe",
        EnemyKind::ReedShade => "reed_shade",
        EnemyKind::GlassGolem => "glass_golem",
        EnemyKind::Pallbearer => "pallbearer",
        EnemyKind::Sexton => "sexton",
        EnemyKind::SootSprite => "soot_sprite",
        EnemyKind::HailWisp => "hail_wisp",
        EnemyKind::CinderHound => "cinder_hound",
        EnemyKind::AshWretch => "ash_wretch",
        EnemyKind::Thunderhead => "thunderhead",
        EnemyKind::CinderColossus => "cinder_colossus",
        EnemyKind::AshenTempest => "ashen_tempest",
        EnemyKind::Lampwright => "lampwright",
        EnemyKind::BarrowCrow => "barrow_crow",
        EnemyKind::GravelGhoul => "gravel_ghoul",
        EnemyKind::TombWight => "tomb_wight",
        EnemyKind::CoffinMimic => "coffin_mimic",
        EnemyKind::BonePiper => "bone_piper",
        EnemyKind::WindingSheet => "winding_sheet",
        EnemyKind::HollowPenitent => "hollow_penitent",
        EnemyKind::Reliquary => "reliquary",
        EnemyKind::CairnKing => "cairn_king",
        EnemyKind::EmberImp => "ember_imp",
        EnemyKind::SlagBeetle => "slag_beetle",
        EnemyKind::GaleHarrier => "gale_harrier",
        EnemyKind::SootHag => "soot_hag",
        EnemyKind::CharredZealot => "charred_zealot",
        EnemyKind::StaticWisp => "static_wisp",
        EnemyKind::SmokeDrake => "smoke_drake",
        EnemyKind::ObsidianSentinel => "obsidian_sentinel",
        EnemyKind::SlagTitan => "slag_titan",
    }
}

/// The sprite of an enemy: the placeholder when it has none yet.
pub fn enemy_sprite(kind: EnemyKind) -> &'static Sprite {
    gloam_art::enemy_or_placeholder(file(kind))
}

/// The portrait of an enemy.
pub fn enemy(kind: EnemyKind) -> &'static [&'static str] {
    enemy_sprite(kind).idle().art
}

/// The one-row icon of a boss on the map; only bosses have one.
pub fn enemy_icon(kind: EnemyKind) -> Option<Icon> {
    icon(gloam_art::boss(file(kind))?)
}

/// A sprite's one-row icon: its cells and what colours them.
pub(super) fn icon(sprite: &Sprite) -> Option<Icon> {
    let frame = sprite.idle();
    Some((frame.art.first()?, frame.color?.first()?))
}
