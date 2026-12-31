//! The words of a refusal. The rules are the session's ([`Refusal`], [`AimError`]); what
//! they say to a player who types commands is here.

use gloam_core::incense::SLOTS;
use gloam_middle::combat_session::OFFERS;
use gloam_middle::play_text::numbers;
use gloam_middle::session::{AimError, Awaiting, IncenseAct, Refusal};

/// What `refusal` says. `typed` is the number the player gave (a hand card, an incense
/// slot), for the refusals that repeat it.
pub(crate) fn refusal(refusal: &Refusal, typed: usize) -> String {
    match refusal {
        Refusal::NotInFight => "not in a fight".into(),
        Refusal::Prompt(Awaiting::Offer) => "choose a card first: choose N".into(),
        Refusal::Prompt(Awaiting::Card) => "pick a card in your hand first: pick H".into(),
        Refusal::Prompt(Awaiting::Incense) => {
            "pick an incense first: pick S (its slot number)".into()
        }
        Refusal::Prompt(Awaiting::Keep) => {
            "choose the cards to keep first: pick H marks or unmarks one, end keeps them".into()
        }
        Refusal::FightOver => "the fight is over; use continue".into(),
        Refusal::FightNotOver => "the fight isn't over".into(),
        Refusal::WaitingForDiscard => {
            format!("the game is waiting for a card to discard: discard {typed}, not play")
        }
        Refusal::NothingToDiscard => "nothing to discard now (play H plays a card)".into(),
        Refusal::NoCardToPlay { size: 1, .. } => "there is 1 card in your hand (card 1)".into(),
        Refusal::NoCardToPlay { hand, size } | Refusal::NoHandCard { hand, size } => {
            format!("hand card {hand} isn't there: your hand is cards 1 to {size}")
        }
        Refusal::CardsLeft { cards, energy } => {
            let left: Vec<String> = cards
                .iter()
                .map(|(n, name)| format!("{n}. {name}"))
                .collect();
            format!(
                "you can still play {} with Energy {energy}; `end anyway` ends the turn like this",
                left.join(", ")
            )
        }
        Refusal::NotOnMap => "not on the map; use choose N".into(),
        Refusal::NoSuchNode { count } => format!("node 1 to {count}"),
        Refusal::OfferRange => format!("card 1 to {OFFERS}"),
        Refusal::ChooseOnMap => "on the map: use node N".into(),
        Refusal::ChooseInFight => "in a fight: use play, end or continue".into(),
        Refusal::NoSuchOption { count } => format!("option 1 to {count}"),
        Refusal::NothingToPick => "nothing to pick now (play H plays a card)".into(),
        Refusal::SlotRange => format!("incense slot 1 to {SLOTS}"),
        Refusal::EmptySlot { slot } => format!("incense slot {slot} is empty"),
        Refusal::AllyPick(id) => format!("{} can't be picked: it is aimed at Mush", id.name()),
        Refusal::IsThrown(id) => format!("{} is thrown: throw {typed} [T]", id.name()),
        Refusal::IsBurned(id) => format!("{} is burned: burn {typed}", id.name()),
        Refusal::NotInShop => "not in a shop".into(),
        Refusal::NoGrayCard { n } => format!("no gray card {n} in this shop"),
    }
}

/// What a menu that won't do `act` says (the incense's own menu row is shut).
pub(crate) fn incense_refused(act: IncenseAct) -> &'static str {
    match act {
        IncenseAct::Pick => "you can't pick that incense",
        IncenseAct::Discard => "you can't discard it right now",
        IncenseAct::Use | IncenseAct::Back => {
            "you can't do that right now (Mush has to be out, and it is your turn)"
        }
    }
}

/// What a command says that a [`crate::Game`] should have turned into a number first.
pub(crate) const BY_NUMBER: &str = "name a line by its number";

/// What a failed aim of hand card `hand` says.
pub(crate) fn aim_card(error: &AimError, target: Option<usize>, hand: usize) -> String {
    aim(error, target, |living| {
        format!("that card needs a target: play {hand} T, T one of {living}")
    })
}

/// What a failed aim of the incense in `slot` says.
pub(crate) fn aim_incense(error: &AimError, target: Option<usize>, slot: usize) -> String {
    aim(error, target, |living| {
        format!("that incense needs a target: throw {slot} T, T one of {living}")
    })
}

/// What a failed aim says. `target` is the enemy the player named; `needs` words the
/// refusal for none named, given the living enemies' numbers.
pub(crate) fn aim(
    error: &AimError,
    target: Option<usize>,
    needs: impl FnOnce(String) -> String,
) -> String {
    match error {
        AimError::NotThere { living } => format!(
            "enemy {} isn't there (living: {})",
            target.unwrap_or(0),
            numbers(living)
        ),
        AimError::Needed { living } => needs(numbers(living)),
    }
}
