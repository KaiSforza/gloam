//! A game played as text. A game is its seed, its character, its mode and the list of
//! commands given so far. A run is fully decided by those, so a game is "saved" by writing
//! the commands down and "loaded" by playing them again: no save format of its own.
//!
//! Commands (numbers start at 1, as they are listed; see [`crate::HELP`]):
//! - in a fight: `play H [T]`, `discard H`, `burn S`, `throw S [T]`, `end`, `continue`
//!   (once it is over);
//! - on the map: `node N`;
//! - everywhere else: `choose N` (also in a fight, when an incense offers 3 cards);
//! - incense, any time but the enemies' turn: `drop S`;
//! - looking only: `deck`, `relics`, `incense`, `piles`, `map`, `log [N]`, `help`.
//!
//! [`Game`] reads a command, asks the session whether it is taken (`Session::check_*`),
//! has its [`Backend`] do it, and says what changed. It holds no rules of the game: what is
//! refused, and why, is the session's; the words are [`crate::words`]'s.

use crate::action::{Action, Choice, Line, line_name};
use crate::backend::{Backend, SessionBackend};
use crate::looks::look;
use crate::result::result;
use crate::text::view;
use crate::words;
use gloam_core::character::Character;
use gloam_core::seed::Seed;
use gloam_middle::play_text::intents_moved;
use gloam_middle::session::{IncenseUse, PickWhat, PlayVerb, Session};
use serde::{Deserialize, Serialize};

/// What is written to a game's file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameFile {
    pub seed: String,
    pub character: String,
    /// "normal" or "quick". Files from before Quick Play have none: they are normal.
    #[serde(default = "normal_mode")]
    pub mode: String,
    /// Every command that changed the game, in order.
    pub commands: Vec<String>,
}

fn normal_mode() -> String {
    "normal".to_string()
}

/// What a command says when it changes what the enemies are about to do.
pub const INTENTS_CHANGED: &str = "! enemy intents changed";

/// What the event on screen has come to, once a choice is made.
fn event_result(session: &Session) -> Option<Vec<String>> {
    session.run.event().and_then(|e| e.result.clone())
}

/// The character named by `name` ("haunter", "keeper", or "witch"; partial names work).
pub fn parse_character(name: &str) -> Option<Character> {
    let name = name.to_lowercase();
    Character::ALL
        .into_iter()
        .find(|c| c.name().to_lowercase().contains(&name))
}

pub struct Game<B: Backend = SessionBackend> {
    /// Playing a saved game back: warnings that ask for a second thought do not apply.
    replaying: bool,
    pub backend: B,
    pub file: GameFile,
}

impl Game<SessionBackend> {
    pub fn new(seed: Seed, character: Character) -> Game {
        Game::new_with_mode(seed, character, "normal").expect("normal is a mode")
    }

    /// A new game in `mode`: "normal" or "quick".
    pub fn new_with_mode(seed: Seed, character: Character, mode: &str) -> Result<Game, String> {
        Game::start(seed, character, mode, SessionBackend::new)
    }

    /// Play a game again from its file.
    pub fn load(file: GameFile) -> Result<Game, String> {
        Game::replay(file, SessionBackend::new)
    }
}

impl<B: Backend> Game<B> {
    /// A new game in `mode` ("normal" or "quick"), on the backend `make` builds from the
    /// seed, the character and whether the run is a Quick Play one.
    pub fn start(
        seed: Seed,
        character: Character,
        mode: &str,
        make: impl FnOnce(Seed, Character, bool) -> B,
    ) -> Result<Game<B>, String> {
        let quick = match mode {
            "normal" => false,
            "quick" => true,
            other => return Err(format!("unknown mode {other:?} (normal or quick)")),
        };
        Ok(Game {
            backend: make(seed, character, quick),
            file: GameFile {
                seed: seed.to_string(),
                character: character.name().to_string(),
                mode: mode.to_string(),
                commands: Vec::new(),
            },
            replaying: false,
        })
    }

    /// [`Game::load`] on any backend.
    pub fn replay(
        file: GameFile,
        make: impl FnOnce(Seed, Character, bool) -> B,
    ) -> Result<Game<B>, String> {
        let seed: Seed = file.seed.parse().map_err(|e| format!("bad seed: {e}"))?;
        let character = parse_character(&file.character)
            .ok_or(format!("unknown character {:?}", file.character))?;
        let mut game = Game::start(seed, character, &file.mode, make)?;
        // A game that was played is played back as it was, whatever has since been warned about.
        game.replaying = true;
        for (i, c) in file.commands.iter().enumerate() {
            game.step(c)
                .map_err(|e| format!("command {} ({c:?}) no longer works: {e}", i + 1))?;
        }
        game.replaying = false;
        game.file = file;
        Ok(game)
    }

    /// The game as it is, to read.
    pub fn session(&self) -> &Session {
        self.backend.session()
    }

    /// The game, to change what it holds (a test sets a fight up this way).
    pub fn session_mut(&mut self) -> &mut Session {
        let session = self.backend.session_mut();
        // The caller may write to the fight's public fields: its saved preview is then stale.
        if let Some(ui) = session.combat.as_mut() {
            ui.combat.touch();
        }
        session
    }

    /// What the screen's lines are now (see `Session::lines_key`).
    pub fn lines_key(&self) -> Vec<String> {
        self.session().lines_key()
    }

    /// Whether the run is over (won and recorded, or lost and left).
    pub fn is_over(&self) -> bool {
        !self.session().in_run()
    }

    /// Do one command. On success the command is kept in the game's file, and what
    /// the game said about it comes back. Looking commands return text and change
    /// nothing.
    pub fn apply(&mut self, command: &str) -> Result<String, String> {
        let command = command.trim();
        if let Some(what) = Action::look(command) {
            return Ok(look(self.session(), what));
        }
        let said = self.step(command)?;
        self.file.commands.push(command.to_string());
        Ok(said)
    }

    /// Everything a player would see, as text, plus what they can do.
    pub fn view(&self) -> String {
        view(self.session(), || self.result())
    }

    /// How the run is going, or how it ended, on one line of JSON after `RESULT `.
    pub fn result(&self) -> String {
        result(self.session(), self.file.commands.len())
    }

    /// Run a command that changes the game. Returns the messages it caused.
    fn step(&mut self, command: &str) -> Result<String, String> {
        if self.is_over() {
            return Err("the run is over; start another game".into());
        }
        let line = Line::new(command);
        // `choose gold`, `choose card`, `choose relic`, `choose incense`, `choose leave`: a
        // word names the line, so the numbers moving as lines are taken can't pick the wrong
        // one.
        if let Some(named) = line.named_choose() {
            let action = self.prepare(named?)?;
            self.backend.execute(action)?;
            return Ok(String::new());
        }
        let nums = line.numbers()?;
        self.session()
            .check_prompt(line.answer())
            .map_err(|r| words::refusal(&r, 0))?;
        let action = self.prepare(line.action(&nums)?)?;
        let before_log = self.session().log_len();
        let before_intents = self.session().enemy_intents();
        let before_result = event_result(self.session());
        let ends = matches!(action, Action::End { .. });
        self.backend.execute(action)?;
        let mut said: Vec<String> = self.session().log_since(before_log).to_vec();
        // The choice that settles an event says what came of it, so a batch that goes on
        // past it still shows it.
        if before_result.is_none() {
            said.extend(event_result(self.session()).unwrap_or_default());
        }
        if let Some(n) = self.session().notice.as_ref() {
            said.push(format!("! {n}"));
        }
        // Ending the turn changes every intent; anything else that does (a boss entering a
        // new phase) is easy to miss when commands are batched, so say so.
        if !ends {
            // A different move, or an attack that moved by 3 or more, makes the plan out of
            // date (and a batch stops). A smaller move is only mentioned.
            let (big, small) = intents_moved(&before_intents, &self.session().enemy_intents());
            if !big.is_empty() {
                said.push(format!(
                    "{INTENTS_CHANGED}, read them again: {}",
                    big.join("; ")
                ));
            }
            if !small.is_empty() {
                said.push(format!(
                    "! enemy intents moved a little: {}",
                    small.join("; ")
                ));
            }
        }
        Ok(said.join("\n"))
    }

    /// Ask the session whether it takes `action`, and put the lines it names (a word, the
    /// gray card of a shop, hand card or incense slot for `pick`) as numbers.
    fn prepare(&self, action: Action) -> Result<Action, String> {
        let s = self.session();
        match &action {
            Action::Play { hand, .. } => s
                .check_play(PlayVerb::Play, *hand)
                .map_err(|r| words::refusal(&r, *hand))?,
            Action::Discard { hand } => s
                .check_play(PlayVerb::Discard, *hand)
                .map_err(|r| words::refusal(&r, *hand))?,
            Action::End { anyway } => {
                s.check_end().map_err(|r| words::refusal(&r, 0))?;
                if !anyway && !self.replaying {
                    s.check_unspent().map_err(|r| words::refusal(&r, 0))?;
                }
            }
            Action::Continue => s.check_continue().map_err(|r| words::refusal(&r, 0))?,
            Action::Node(n) => s.check_node(*n).map_err(|r| words::refusal(&r, *n))?,
            Action::Choose(Choice::Number(n)) => {
                s.check_choose(*n).map_err(|r| words::refusal(&r, *n))?
            }
            Action::Choose(Choice::Word(word)) => {
                let n = line_name(word)
                    .and_then(|name| s.named_line(name))
                    .ok_or(format!("no \"{word}\" line on this screen"))?;
                s.check_choose(n).map_err(|r| words::refusal(&r, n))?;
                return Ok(Action::Choose(Choice::Number(n)));
            }
            Action::BuyGray(n) => {
                let line = s.gray_line(*n).map_err(|r| words::refusal(&r, *n))?;
                s.check_choose(line).map_err(|r| words::refusal(&r, line))?;
                return Ok(Action::Choose(Choice::Number(line)));
            }
            Action::PickHand(n) | Action::PickSlot(n) => {
                return Ok(
                    match s.check_pick(*n).map_err(|r| words::refusal(&r, *n))? {
                        PickWhat::Card => Action::PickHand(*n),
                        PickWhat::Incense => Action::PickSlot(*n),
                    },
                );
            }
            Action::Burn(slot) => s
                .check_incense(*slot, IncenseUse::Burn)
                .map_err(|r| words::refusal(&r, *slot))?,
            Action::Throw { slot, .. } => s
                .check_incense(*slot, IncenseUse::Throw)
                .map_err(|r| words::refusal(&r, *slot))?,
            Action::Drop(slot) => s
                .check_incense(*slot, IncenseUse::Drop)
                .map_err(|r| words::refusal(&r, *slot))?,
            Action::Look(_) => {}
        }
        Ok(action)
    }
}
