//! Icons: one Nerd Font glyph per relic, incense and status. The rules crate names
//! the things; these tables decide how each looks. No two relics, no two incense and no
//! two statuses share a glyph (see the tests).

use gloam_core::incense::IncenseId;
use gloam_core::relic::RelicId;
use gloam_core::status::Status;

/// One distinct glyph per relic; each relic owns its own.
pub fn relic_icon(id: RelicId) -> char {
    match id {
        RelicId::AdderFang => '\u{f0c3}', // flask
        RelicId::AmberGills => '󰋏',
        RelicId::AnvilTooth => '\u{f0e3}',      // gavel
        RelicId::AshCrown => '\u{f005}',        // star
        RelicId::AshLedger => '\u{f02d}',       // book
        RelicId::AshfallHourglass => '',       // nf-fa-hourglass_half
        RelicId::BankedEmber => '\u{f0f2}',     // suitcase
        RelicId::BankedFlame => '\u{f19c}',     // bank
        RelicId::BarrowDust => '\u{f1ce}',      // circle-o-notch
        RelicId::BeaconLantern => '\u{f0a8}',   // arrow-circle-left
        RelicId::BeaconLens => '\u{f0c8}',      // square
        RelicId::BloodLedger => '\u{f21e}',     // heartbeat
        RelicId::BloodiedBanner => '\u{f024}',  // flag
        RelicId::BoneChime => '\u{f0a2}',       // bell-o
        RelicId::BottomlessFlask => '\u{f0fc}', // beer
        RelicId::BrazierCoal => '\u{f0e4}',     // tachometer
        RelicId::BurningWick => '\u{f0f4}',     // coffee
        RelicId::CapHook => '󰌸',
        RelicId::ChaliceOfRot => '\u{f000}',  // glass
        RelicId::ChimeOfChance => '\u{f074}', // random
        RelicId::CinderUrn => '\u{f065a}',    // nf-md-pot_steam
        RelicId::ClayPlanter => '󰓜',
        RelicId::CorkWaterer => '󰍃',
        RelicId::Crucible => '\u{f1b3}',       // cubes
        RelicId::CutpursesGlove => '\u{f0d6}', // money
        RelicId::DarkCave => '\u{f183d}',      // nf-md-tunnel
        RelicId::DewVial => '󰜀',
        RelicId::DustMote => '\u{f111}',         // circle
        RelicId::EmberLocket => '\u{f0a3}',      // certificate
        RelicId::Fogbank => '󰖑',                 // nf-md-weather_fog
        RelicId::FurnaceDoor => '\u{f090}',      // sign-in
        RelicId::GildedTooth => '\u{f155}',      // usd
        RelicId::GraveRobbersHook => '\u{f0c1}', // link
        RelicId::GraveSalt => '\u{f10c}',        // circle-o
        RelicId::GraveWax => '\u{f0c5}',         // copy
        RelicId::HagglersLamp => '\u{f06b5}',    // nf-md-lamp
        RelicId::Hailstone => '󰖒',               // nf-md-weather_hail
        RelicId::HearthTongs => '\u{f06b}',      // gift
        RelicId::Heartwood => '\u{f1bb}',        // tree
        RelicId::HeirloomLocket => '\u{f0a0}',   // hdd (a small closed case)
        RelicId::HollowAcorn => '󰹫',
        RelicId::KeepersLantern => '󰼙',         // nf-md-oil_lamp
        RelicId::LuckyFolio => '\u{f02e}',      // bookmark
        RelicId::MarrowBead => '\u{f004}',      // heart
        RelicId::MasonsChisel => '\u{f0c6}',    // paperclip
        RelicId::MendersAsh => '\u{f12e}',      // puzzle-piece
        RelicId::MerchantsLamp => '\u{f1ea}',   // newspaper-o
        RelicId::MortuaryBell => '\u{f0b7f}',   // nf-md-coffin
        RelicId::MourningVeil => '\u{f186}',    // moon-o
        RelicId::ObsidianCrown => '\u{f091}',   // trophy
        RelicId::OilPurse => '\u{f0c2}',        // cloud
        RelicId::OpeningSpark => '\u{f0d0}',    // magic
        RelicId::OrrinsTaper => '\u{f06c}',     // leaf
        RelicId::OverfullSatchel => '\u{f0b1}', // briefcase
        RelicId::PaleWick => '\u{f0eb}',        // lightbulb-o
        RelicId::PedlarsCoin => '\u{f153}',     // eur
        RelicId::PewterRod => '\u{f068}',       // minus
        RelicId::PressedPosy => '\u{f024a}',    // nf-md-flower
        RelicId::ProspectorsLens => '\u{f002}', // search
        RelicId::QuietBell => '\u{f0f3}',       // bell
        RelicId::RainCatcher => '󰖗',
        RelicId::RainCharm => '\u{f0c9}',    // bars
        RelicId::ReapersTally => '\u{f0ca}', // list-ul
        RelicId::RootSpindle => '󰉉',
        RelicId::RustedSpur => '\u{f0ad}',     // wrench
        RelicId::SaggingPlate => '\u{f132}',   // shield
        RelicId::SextonsSpade => '󰜐',          // nf-md-shovel
        RelicId::SmithsAnvil => '\u{f089b}',   // nf-md-anvil
        RelicId::SmolderingWick => '\u{f1e6}', // plug
        RelicId::SootLens => '\u{f06e}',       // eye
        RelicId::SporeSieve => '󰪺',
        RelicId::StillwaterPearl => '\u{f192}', // dot-circle-o
        RelicId::TallyStick => '\u{f0cb}',      // list-ol
        RelicId::ThriftyScribe => '\u{f040}',   // pencil
        RelicId::TinCandle => '\u{f0e9}',       // umbrella
        RelicId::TinTerrarium => '󰟟',
        RelicId::TitheChest => '\u{f1b2}',       // cube
        RelicId::WardensKeyring => '󱕴',          // nf-md-key_chain
        RelicId::WaxenWick => '\u{f0ed}',        // cloud-download
        RelicId::WayfarersWhistle => '\u{f0a1}', // bullhorn
        RelicId::Weatherglass => '\u{f1da}',     // history
        RelicId::WhetstoneChip => '\u{f0e7}',    // bolt
        RelicId::WickClippings => '\u{f0c4}',    // scissors
        RelicId::WideLoom => '\u{f0ce}',         // table
        RelicId::WidowsComb => '\u{f0e8}',       // sitemap
    }
}

/// One distinct glyph per incense.
pub fn incense_icon(id: IncenseId) -> char {
    match id {
        IncenseId::Bloody => '\u{f043}',   // nf-fa-tint
        IncenseId::Fervor => '\u{f006}',   // nf-fa-star_o
        IncenseId::Grace => '\u{f0a3}',    // nf-fa-certificate
        IncenseId::Hex => '\u{f12a}',      // nf-fa-exclamation
        IncenseId::Kindred => '\u{f0c0}',  // nf-fa-users
        IncenseId::Life => '\u{f08a}',     // nf-fa-heart_o
        IncenseId::Mantle => '\u{f132}',   // nf-fa-shield
        IncenseId::Needle => '\u{f05b}',   // nf-fa-crosshairs
        IncenseId::Seedling => '\u{f18c}', // nf-fa-pagelines
        IncenseId::Sigil => '\u{f0d0}',    // nf-fa-magic
        IncenseId::Stone => '\u{f219}',    // nf-fa-diamond
        IncenseId::Talon => '\u{f0e7}',    // nf-fa-bolt
        IncenseId::Venom => '\u{f188}',    // nf-fa-bug
        IncenseId::Wildfire => '\u{f1e2}', // nf-fa-bomb
    }
}

/// A Nerd Font glyph for a status, distinct from every other status's (Weak and Frail
/// are drawn with a cross added over a grey one: see `icons::status`).
pub fn status_glyph(s: Status) -> char {
    match s {
        Status::Ashen => '\u{f071}',
        Status::Bracing => '\u{f0e9}',
        Status::Dawnward => '\u{f185}',
        Status::DeepRoots => '\u{f1bb}',
        Status::Dexterity => '\u{f132}',
        Status::EchoChamber => '\u{f01e}',
        Status::Energized => '\u{f1e6}', // plug
        Status::FairyRing => '󰽎',
        Status::Fangs => '\u{f1b0}',
        Status::FirstLight => '\u{f06d}',
        Status::Frail => '󰦜', // nf-md-shield_off_outline
        Status::HedgeOfGills => '󰓦',
        Status::LastStand => '\u{f0f3}',
        Status::Miasma => '\u{f0c2}',
        Status::Minion => '\u{f0c0}',
        Status::Murk => '\u{f186}',
        Status::OpenTheFlue => '\u{f0e4}',
        Status::Poison => '\u{f043}',
        Status::Power => '\u{f1e2}',
        Status::RingOfRot => '󰴋',
        Status::Ritual => '\u{f0d0}',
        Status::Soot => '\u{f06e}',
        Status::Spite => '\u{f0e7}',
        Status::Spore => '󰂵',
        Status::Steadfast => '\u{f023}',
        Status::StillWater => '\u{f0ac}',
        Status::Strength => '󰿖', // nf-md-arm_flex_outline
        Status::Stunned => '\u{f04c}',
        Status::Tally => '\u{f0cb}',
        Status::Thorns => '\u{f069}',
        Status::Vulnerable => '\u{f05b}',
        Status::Ward => '\u{f09c}',
        Status::Weak => '󰔳', // nf-md-trending_down
        Status::WickTrimmer => '\u{f0c4}',
    }
}
