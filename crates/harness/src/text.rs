//! The text a player reads: the screen as it is now, what a command said, and the help.
//! Everything is built from a `&Session`, whatever drives the game. The wording that a GUI
//! would also show (hand line, intents, damage) is `gloam_middle::play_text`.

use crate::backend::Backend;
use crate::game::Game;
use gloam_core::run::Run;
use gloam_middle::play_text::{
    INNATE_HINT, MENU_DO, SHOP_REMOVAL_HINT, combat_text, header, map_choices, pick_card_hint,
    plain_entry_line,
};
use gloam_middle::session::{Pick, Screen, Session};

pub const HELP: &str = "\
Commands (numbers are as listed; the game is the same every time for the same
seed and commands):
  play H [T]   play hand card H, on enemy T if it needs a target
  discard H    discard hand card H when asked to
  end          end your turn
  continue     leave a finished fight
  node N       go to map node N
  choose N     pick option N on any other screen (rewards, shops, rests, events,
               the ancient, choosing a card, ...), or in a fight when an incense
               offers 3 cards or Borrowed Hand does: take card N (1-3). Quick Play:
               N toggles a pool card (up to 3) or takes a shop offer; `choose done`
               confirms the pool
  buy gray N   in a shop, buy its gray card N (same as choose on its line)
  pick H|S     when a card asks (Etching Needle: hand card H; Second Breath:
               incense slot S)
  burn S       burn the incense in slot S (it works on you, or on everyone it
               reaches), in a fight on your turn
  throw S [T]  throw the incense in slot S at enemy T (or at Mush, if it is aimed
               at him), in a fight on your turn
  drop S       discard the incense in slot S, unused: in a fight on your turn, or
               anywhere between fights (the map, a shop, over the rewards)
Looking only:
  deck  relics  incense  piles  map  log [N]  help";

/// What `gloam-play do` prints for a command that worked: the command, then what the game
/// said about it, indented. (Shared with the golden transcripts, so they match it.)
pub fn echo(command: &str, said: &str) -> String {
    let mut out = format!("> {command}");
    if !said.is_empty() {
        let said: Vec<String> = said.lines().map(|l| format!("  {l}")).collect();
        out.push('\n');
        out.push_str(&said.join("\n"));
    }
    out
}

/// What `gloam-play` prints at the end of every call: the game as it is, and its result
/// once the run is over or lost.
pub fn finish_text<B: Backend>(game: &Game<B>) -> String {
    let mut out = game.view();
    let summary = game.session().summary();
    if summary.over || summary.dead {
        out.push('\n');
        out.push_str(&game.result());
    }
    out
}

/// Everything a player would see, as text, plus what they can do. When the run has ended
/// the text `result` makes stands where a menu screen would be.
pub fn view(session: &Session, result: impl FnOnce() -> String) -> String {
    let summary = session.summary();
    let mut out = vec![header(
        &format!("{:?}", session.screen()),
        &session.run,
        summary.fight_hp,
        &session.incense_held(),
    )];
    match session.screen() {
        Screen::Combat => {
            let ui = session.combat.as_ref().expect("in a fight");
            out.extend(combat_text(&ui.combat, ui.encounter.name(), |i| {
                ui.card_segments(i)
            }))
        }
        Screen::Map => out.extend(map_choices(&session.run, &session.available_nodes())),
        _ if summary.over => out.push(result()),
        Screen::Event => {
            // Picking a card for an option is part of choosing: the story is not said again.
            if session.pick_kind().is_none() {
                out.extend(event_text(&session.run));
            }
            out.extend(entry_text(session));
        }
        Screen::ActComplete => {
            out.push(format!("Act {} complete", session.run.act));
            out.push("The guardian falls. The path descends further.".to_string());
            out.extend(entry_text(session));
        }
        _ => out.extend(entry_text(session)),
    }
    out.join("\n")
}

/// What an event says above its options: its name and story, and once a choice is made
/// what came of it (the lines the screen shows in gold).
pub fn event_text(run: &Run) -> Vec<String> {
    let Some(event) = run.event() else {
        return Vec::new();
    };
    let mut out = vec![event.id.name().to_string(), event.id.story().to_string()];
    if let Some(result) = &event.result {
        out.push(String::new());
        out.extend(result.iter().cloned());
    }
    out
}

/// A menu screen: its hint, its numbered entries and the closing line.
pub fn entry_text(session: &Session) -> Vec<String> {
    let entries = session.entries();
    let mut out = Vec::new();
    if let Some(kind) = session.pick_kind() {
        out.push(pick_card_hint(kind));
    } else if session.picking == Some(Pick::Innate) {
        out.push(INNATE_HINT.into());
    } else if session.picking == Some(Pick::ShopRemoval) {
        out.push(SHOP_REMOVAL_HINT.into());
    }
    for (i, e) in entries.iter().enumerate() {
        out.extend(plain_entry_line(i, e, session.run.gold));
    }
    out.push(MENU_DO.into());
    out
}
