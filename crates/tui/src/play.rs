//! A way to play the game with no screen: text in, text out. It drives the real
//! [`App`] with the same keys a player would press, so every rule and every menu
//! behaves exactly as it does in the terminal.
//!
//! A game is its seed, its character and the list of commands given so far. A run
//! is fully decided by those, so a game is "saved" by writing the commands down and
//! "loaded" by playing them again. That keeps this free of any new save format.
//!
//! Commands (numbers start at 1, as they are listed):
//! - in a fight: `play H [T]`, `discard H`, `burn S`, `throw S [T]`, `end`, `continue`
//!   (once it is over);
//! - on the map: `node N`;
//! - everywhere else: `choose N` (also in a fight, when an incense offers 3 cards);
//! - incense, any time but the enemies' turn: `drop S`;
//! - looking only: `deck`, `relics`, `incense`, `piles`, `map`, `log [N]`, `help`.

use crate::app::{App, Entry, Mode, Preview, Screen};
use crate::combat_ui::{CombatUi, enemy_label};
use gloam_core::card::{CardKind, CardRef, CardTarget, Segment};
use gloam_core::character::Character;
use gloam_core::combat::{Phase, PickPurpose};
use gloam_core::enemy::Enemy;
use gloam_core::incense::{IncenseId, SLOTS};
use gloam_core::map::NodeId;
use gloam_core::seed::Seed;
use gloam_core::status::Statuses;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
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

pub struct Game {
    /// Playing a saved game back: warnings that ask for a second thought do not apply.
    replaying: bool,
    pub app: App,
    pub file: GameFile,
}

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

/// What an enemy's intent comes to, to tell a new plan from a number that moved a little.
#[derive(Clone, Debug, PartialEq, Eq)]
struct IntentShape {
    mv: String,
    /// The attack's total damage (damage times hits).
    damage: i32,
    flags: (bool, bool, bool, bool, bool),
    stunned: bool,
    /// Its Strength: a phase change raises it, which is a new plan even if the number moves little.
    strength: i32,
}

impl IntentShape {
    /// The same move, doing the same kinds of things, for a total damage within 2.
    fn is_small_change_to(&self, other: &IntentShape) -> bool {
        self.mv == other.mv
            && self.flags == other.flags
            && self.stunned == other.stunned
            && self.strength == other.strength
            && (self.damage - other.damage).abs() < 3
    }
}

/// What a command says when it changes what the enemies are about to do.
pub const INTENTS_CHANGED: &str = "! enemy intents changed";

/// The character named by `name` ("haunter", "keeper", or "witch"; partial names work).
pub fn parse_character(name: &str) -> Option<Character> {
    let name = name.to_lowercase();
    Character::ALL
        .into_iter()
        .find(|c| c.name().to_lowercase().contains(&name))
}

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
pub fn finish_text(game: &Game) -> String {
    let mut out = game.view();
    if game.is_over() || game.app.run.dead {
        out.push('\n');
        out.push_str(&game.result());
    }
    out
}

fn key(app: &mut App, code: KeyCode) {
    app.handle_event(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
}

impl Game {
    pub fn new(seed: Seed, character: Character) -> Game {
        Game::new_with_mode(seed, character, "normal").expect("normal is a mode")
    }

    /// A new game in `mode`: "normal" or "quick".
    pub fn new_with_mode(seed: Seed, character: Character, mode: &str) -> Result<Game, String> {
        let quick = match mode {
            "normal" => false,
            "quick" => true,
            other => return Err(format!("unknown mode {other:?} (normal or quick)")),
        };
        let mut app = App::main_menu(seed);
        app.menu.character = character;
        app.menu.quick = quick;
        app.start_run();
        Ok(Game {
            app,
            file: GameFile {
                seed: seed.to_string(),
                character: character.name().to_string(),
                mode: mode.to_string(),
                commands: Vec::new(),
            },
            replaying: false,
        })
    }

    /// Play a game again from its file.
    pub fn load(file: GameFile) -> Result<Game, String> {
        let seed: Seed = file.seed.parse().map_err(|e| format!("bad seed: {e}"))?;
        let character = parse_character(&file.character)
            .ok_or(format!("unknown character {:?}", file.character))?;
        let mut game = Game::new_with_mode(seed, character, &file.mode)?;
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

    /// Whether the run is over (won and recorded, or lost and left).
    pub fn is_over(&self) -> bool {
        self.app.mode != Mode::Run
    }

    /// Do one command. On success the command is kept in the game's file, and what
    /// the game said about it comes back. Looking commands return text and change
    /// nothing.
    pub fn apply(&mut self, command: &str) -> Result<String, String> {
        let command = command.trim();
        if let Some(text) = self.look(command) {
            return Ok(text);
        }
        let said = self.step(command)?;
        self.file.commands.push(command.to_string());
        Ok(said)
    }

    /// Run a command that changes the game. Returns the messages it caused.
    fn step(&mut self, command: &str) -> Result<String, String> {
        if self.is_over() {
            return Err("the run is over; start another game".into());
        }
        let mut words: Vec<&str> = command.split_whitespace().collect();
        // `end anyway` is `end` without the second thought about cards left in hand.
        let anyway = words == ["end", "anyway"];
        if anyway {
            words.pop();
        }
        // `choose gold`, `choose card`, `choose relic`, `choose incense`, `choose leave`: a word names
        // the line, so the numbers moving as lines are taken can't pick the wrong one.
        if let (Some(&"choose"), [word]) = (words.first(), &words[1..])
            && word.parse::<usize>().is_err()
        {
            let n = self.line_named(word)?;
            self.choose(n)?;
            return Ok(String::new());
        }
        // `buy gray N` has a word before its number.
        let skip = if words.first() == Some(&"buy") { 2 } else { 1 };
        let nums: Vec<usize> = words
            .iter()
            .skip(skip)
            .map(|w| {
                w.parse::<usize>()
                    .map_err(|_| format!("{w:?} is not a number"))
            })
            .collect::<Result<_, _>>()?;
        if self
            .app
            .combat
            .as_ref()
            .is_some_and(|ui| ui.offered().is_some())
            && words.first() != Some(&"choose")
        {
            return Err("choose a card first: choose N".into());
        }
        if self
            .app
            .combat
            .as_ref()
            .is_some_and(|ui| matches!(ui.combat.phase, Phase::PickingCard { .. }))
            && words.first() != Some(&"pick")
        {
            return Err("pick a card in your hand first: pick H".into());
        }
        if self
            .app
            .combat
            .as_ref()
            .is_some_and(|ui| ui.combat.phase == Phase::PickingIncense)
            && words.first() != Some(&"pick")
        {
            return Err("pick an incense first: pick S (its slot number)".into());
        }
        let before_log = self.app.combat.as_ref().map(|ui| ui.log.len());
        let before_intents = self.intents();
        self.app.notice = None;
        match (words.first().copied(), nums.as_slice()) {
            (Some(verb @ ("play" | "discard")), [h, rest @ ..]) if rest.len() <= 1 => {
                // Picking a card to discard is the same key press as playing one, so say
                // which is meant: a card is not played by mistake, nor one thrown away.
                let discarding = self
                    .combat()
                    .is_ok_and(|ui| matches!(ui.combat.phase, Phase::Discarding { .. }));
                match (verb, discarding) {
                    ("play", true) => {
                        return Err(format!(
                            "the game is waiting for a card to discard: discard {h}, not play"
                        ));
                    }
                    ("discard", false) => {
                        return Err("nothing to discard now (play H plays a card)".into());
                    }
                    _ => {}
                }
                self.play(*h, rest.first().copied())?
            }
            (Some("play" | "discard"), _) => return Err("use: play H [T] or discard H".into()),
            (Some("end"), []) => {
                let ui = self.combat()?;
                if ui.is_over() {
                    return Err("the fight is over; use continue".into());
                }
                // Cards still in hand that cost Energy and could be played now are lost.
                // Ending anyway is a plain choice, but it should be one.
                if !anyway && !self.replaying {
                    let c = &ui.combat;
                    let left: Vec<String> = (0..c.hand.len())
                        .filter(|&i| c.can_play(i) && c.cost_of(&c.hand[i]) > 0)
                        .map(|i| format!("{}. {}", i + 1, c.hand[i].def().display_name()))
                        .collect();
                    if !left.is_empty() {
                        return Err(format!(
                            "you can still play {} with Energy {}; `end anyway` ends the turn like this",
                            left.join(", "),
                            c.player.energy
                        ));
                    }
                }
                key(&mut self.app, KeyCode::Char('e'));
            }
            (Some("continue"), []) => {
                if !self.combat()?.is_over() {
                    return Err("the fight isn't over".into());
                }
                key(&mut self.app, KeyCode::Enter);
            }
            (Some("node"), [n]) => {
                if self.app.screen() != Screen::Map {
                    return Err("not on the map; use choose N".into());
                }
                let count = self.app.available_nodes().len();
                if *n == 0 || *n > count {
                    return Err(format!("node 1 to {count}"));
                }
                self.app.cursor = n - 1;
                key(&mut self.app, KeyCode::Enter);
            }
            (Some("choose"), [n]) => self.choose(*n)?,
            (Some("pick"), [h]) => self.pick(*h)?,
            (Some("pick"), _) => return Err("use: pick H".into()),
            (Some("burn"), [s]) => self.use_incense(*s, None, false)?,
            (Some("throw"), [s]) => self.use_incense(*s, None, true)?,
            (Some("throw"), [s, t]) => self.use_incense(*s, Some(*t), true)?,
            (Some("drop"), [s]) => self.drop_incense(*s)?,
            (Some("buy"), [n]) if words.get(1) == Some(&"gray") => self.buy_gray(*n)?,
            (Some("buy"), _) => return Err("use: buy gray N".into()),
            (Some("burn" | "throw" | "drop"), _) => {
                return Err("use: burn S, throw S [T], drop S".into());
            }
            _ => return Err(format!("unknown command {command:?}; try help")),
        }
        let mut said = Vec::new();
        if let (Some(from), Some(ui)) = (before_log, self.app.combat.as_ref())
            && ui.log.len() >= from
        {
            said.extend(ui.log[from..].iter().cloned());
        }
        if let Some(n) = self.app.notice.take() {
            said.push(format!("! {n}"));
        }
        // Ending the turn changes every intent; anything else that does (a boss entering a
        // new phase) is easy to miss when commands are batched, so say so.
        if words.first() != Some(&"end") {
            let now = self.intents();
            let moved = |small: bool| -> Vec<String> {
                now.iter()
                    .filter_map(|(i, text, shape)| {
                        let (_, was_text, was_shape) =
                            before_intents.iter().find(|(j, ..)| j == i)?;
                        (was_text != text && was_shape.is_small_change_to(shape) == small)
                            .then(|| format!("{}. {text}", i + 1))
                    })
                    .collect()
            };
            // A different move, or an attack that moved by 3 or more, makes the plan out of
            // date (and a batch stops). A smaller move is only mentioned.
            let (big, small) = (moved(false), moved(true));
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

    /// What each living enemy is about to do, as the screen words it, and the shape of it.
    fn intents(&self) -> Vec<(usize, String, IntentShape)> {
        let Some(ui) = self.app.combat.as_ref() else {
            return Vec::new();
        };
        ui.combat
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.is_alive())
            .map(|(i, e)| {
                let line = enemy_text(ui, i, e);
                let next = line.split("next: ").last().unwrap_or_default().to_string();
                let it = ui.combat.intent(i);
                let shape = IntentShape {
                    mv: e.intent.name().to_string(),
                    damage: it.attack.map_or(0, |(d, h)| d * h as i32),
                    flags: (it.block, it.debuff, it.buff, it.steal, it.summon),
                    stunned: e.statuses.get(gloam_core::status::Status::Stunned) > 0,
                    strength: e.statuses.get(gloam_core::status::Status::Strength),
                };
                (i, format!("{} {next}", enemy_label(&ui.combat, i)), shape)
            })
            .collect()
    }

    fn combat(&self) -> Result<&CombatUi, String> {
        self.app
            .combat
            .as_ref()
            .ok_or_else(|| "not in a fight".to_string())
    }

    /// Pick the incense in `slot` (1-based) while the game asks for one, through the
    /// same menu as burning: its first row is the pick.
    fn pick_incense(&mut self, slot: usize) -> Result<(), String> {
        let id = self.held_incense(slot)?;
        if id.reach() == gloam_core::incense::Reach::Ally {
            return Err(format!(
                "{} can't be picked: it is aimed at Mush",
                id.name()
            ));
        }
        self.app.open_incense_menu(slot - 1);
        key(&mut self.app, KeyCode::Enter);
        if self.app.incense_menu.take().is_some() {
            return Err("you can't pick that incense".into());
        }
        Ok(())
    }

    /// Pick the hand card `hand` (1-based) while the game asks for one.
    fn pick(&mut self, hand: usize) -> Result<(), String> {
        if self.combat()?.combat.phase == Phase::PickingIncense {
            return self.pick_incense(hand);
        }
        let ui = self.combat()?;
        if !matches!(ui.combat.phase, Phase::PickingCard { .. }) {
            return Err("nothing to pick now (play H plays a card)".into());
        }
        let n = ui.combat.hand.len();
        if hand == 0 || hand > n {
            return Err(format!(
                "hand card {hand} isn't there: your hand is cards 1 to {n}"
            ));
        }
        self.app
            .combat
            .as_mut()
            .expect("checked above")
            .select(hand - 1);
        key(&mut self.app, KeyCode::Enter);
        Ok(())
    }

    fn play(&mut self, hand: usize, target: Option<usize>) -> Result<(), String> {
        let ui = self.combat()?;
        if ui.is_over() {
            return Err("the fight is over; use continue".into());
        }
        let n = ui.combat.hand.len();
        if hand == 0 || hand > n {
            return Err(if n == 1 {
                "there is 1 card in your hand (card 1)".to_string()
            } else {
                format!("hand card {hand} isn't there: your hand is cards 1 to {n}")
            });
        }
        let discarding = matches!(ui.combat.phase, Phase::Discarding { .. });
        let needs_target = ui.combat.hand[hand - 1].def().target == CardTarget::Enemy;
        let affordable = ui.combat.can_play(hand - 1);
        self.app
            .combat
            .as_mut()
            .expect("checked above")
            .select(hand - 1);
        key(&mut self.app, KeyCode::Enter);
        if discarding || !needs_target || !affordable {
            return Ok(());
        }
        // The card is waiting for its target.
        let ui = self.app.combat.as_mut().expect("still in the fight");
        let Some(t) = ui.targeting.as_mut() else {
            return Ok(());
        };
        let living = ui.combat.living_enemies();
        let pick = match (target, living.as_slice()) {
            (Some(t), _) if t >= 1 && living.contains(&(t - 1)) => t - 1,
            (None, [only]) => *only,
            (Some(t), _) => {
                ui.cancel_targeting();
                return Err(format!(
                    "enemy {t} isn't there (living: {})",
                    numbers(&living)
                ));
            }
            (None, _) => {
                ui.cancel_targeting();
                return Err(format!(
                    "that card needs a target: play {hand} T, T one of {}",
                    numbers(&living)
                ));
            }
        };
        t.cursor = pick;
        key(&mut self.app, KeyCode::Enter);
        Ok(())
    }

    /// The incense in slot `slot` (1 to 3).
    fn held_incense(&self, slot: usize) -> Result<IncenseId, String> {
        if slot == 0 || slot > SLOTS {
            return Err(format!("incense slot 1 to {SLOTS}"));
        }
        self.app.incense_held()[slot - 1].ok_or(format!("incense slot {slot} is empty"))
    }

    /// Burn or throw the incense in `slot`, the way the menu on its icon does.
    fn use_incense(
        &mut self,
        slot: usize,
        target: Option<usize>,
        throw: bool,
    ) -> Result<(), String> {
        let id = self.held_incense(slot)?;
        if self.combat()?.is_over() {
            return Err("the fight is over; use continue".into());
        }
        match (id.reach().is_thrown(), throw) {
            (true, false) => return Err(format!("{} is thrown: throw {slot} [T]", id.name())),
            (false, true) => return Err(format!("{} is burned: burn {slot}", id.name())),
            _ => {}
        }
        self.app.open_incense_menu(slot - 1);
        // The first row of the menu is the burning or the throwing.
        key(&mut self.app, KeyCode::Enter);
        if self.app.incense_menu.take().is_some() {
            return Err(
                "you can't do that right now (Mush has to be out, and it is your turn)".into(),
            );
        }
        let ui = self.app.combat.as_mut().expect("in the fight");
        let Some(t) = ui.targeting.as_mut() else {
            return Ok(());
        };
        let living = ui.combat.living_enemies();
        let pick = match (target, living.as_slice()) {
            (Some(t), _) if t >= 1 && living.contains(&(t - 1)) => t - 1,
            (None, [only]) => *only,
            (Some(t), _) => {
                ui.cancel_targeting();
                return Err(format!(
                    "enemy {t} isn't there (living: {})",
                    numbers(&living)
                ));
            }
            (None, _) => {
                ui.cancel_targeting();
                return Err(format!(
                    "that incense needs a target: throw {slot} T, T one of {}",
                    numbers(&living)
                ));
            }
        };
        t.cursor = pick;
        key(&mut self.app, KeyCode::Enter);
        Ok(())
    }

    /// Throw the incense in `slot` away unused: in a fight on your turn, or between fights.
    fn drop_incense(&mut self, slot: usize) -> Result<(), String> {
        self.held_incense(slot)?;
        self.app.open_incense_menu(slot - 1);
        key(&mut self.app, KeyCode::Char('d'));
        if self.app.incense_menu.take().is_some() {
            return Err("you can't discard it right now".into());
        }
        Ok(())
    }

    /// The number of the line on this screen that `word` names.
    fn line_named(&self, word: &str) -> Result<usize, String> {
        use crate::app::Choice;
        let wanted = |c: Choice| match word {
            "done" => matches!(c, Choice::PoolConfirm),
            "gold" => matches!(c, Choice::Gold | Choice::RewardGoldInstead),
            "card" | "cards" => matches!(c, Choice::RewardCards),
            "incense" => matches!(c, Choice::RewardIncense),
            "relic" => matches!(c, Choice::RewardRelic),
            "leave" | "continue" | "proceed" | "back" => matches!(
                c,
                Choice::Proceed
                    | Choice::Leave
                    | Choice::NextAct
                    | Choice::CloseCards
                    | Choice::BackFromPick
            ),
            _ => false,
        };
        if !matches!(
            word,
            "done"
                | "gold"
                | "card"
                | "cards"
                | "incense"
                | "relic"
                | "leave"
                | "continue"
                | "proceed"
                | "back"
        ) {
            return Err(format!(
                "{word:?} is not a number; use choose N, or choose gold, card, relic, incense, done or leave"
            ));
        }
        self.app
            .entries()
            .iter()
            .position(|e| wanted(e.choice))
            .map(|i| i + 1)
            .ok_or(format!("no \"{word}\" line on this screen"))
    }

    /// Buy the shop's gray card number `n` (1-based), whichever line it is listed on.
    fn buy_gray(&mut self, n: usize) -> Result<(), String> {
        use crate::app::Choice;
        if self.app.screen() != Screen::Shop {
            return Err("not in a shop".into());
        }
        let entries = self.app.entries();
        let line = entries
            .iter()
            .position(|e| n > 0 && e.choice == Choice::BuyGray(n - 1))
            .ok_or_else(|| format!("no gray card {n} in this shop"))?;
        self.choose(line + 1)
    }

    fn choose(&mut self, n: usize) -> Result<(), String> {
        if let Some(ui) = self.app.combat.as_mut().filter(|ui| ui.offered().is_some()) {
            if n == 0 || n > 3 {
                return Err("card 1 to 3".into());
            }
            ui.choose(n - 1);
            return Ok(());
        }
        let screen = self.app.screen();
        if matches!(screen, Screen::Combat | Screen::Map) {
            return Err(match screen {
                Screen::Map => "on the map: use node N".into(),
                _ => "in a fight: use play, end or continue".into(),
            });
        }
        let entries = self.app.entries();
        if n == 0 || n > entries.len() {
            return Err(format!("option 1 to {}", entries.len()));
        }
        self.app.cursor = n - 1;
        key(&mut self.app, KeyCode::Enter);
        Ok(())
    }

    // ---- looking ------------------------------------------------------------

    fn look(&self, command: &str) -> Option<String> {
        let mut words = command.split_whitespace();
        let first = words.next()?;
        let app = &self.app;
        Some(match first {
            "help" => HELP.to_string(),
            "deck" => {
                // In the order a card to upgrade or remove is picked from, with its number.
                let names: Vec<String> = app
                    .run
                    .deck
                    .iter()
                    .enumerate()
                    .map(|(i, c)| format!("{:>2}. {}", i + 1, card_line(c)))
                    .collect();
                format!("Deck ({}):\n{}", names.len(), names.join("\n"))
            }
            "relics" => {
                let lines: Vec<String> = app
                    .run
                    .relics
                    .iter()
                    .map(|r| format!("{}: {}", r.name(), r.description()))
                    .collect();
                format!("Relics ({}):\n{}", lines.len(), lines.join("\n"))
            }
            "piles" => {
                let Some(ui) = app.combat.as_ref() else {
                    return Some("not in a fight".into());
                };
                let pile = |name: &str, cards: Vec<CardRef>| {
                    let mut v: Vec<String> = cards.iter().map(|c| c.def().display_name()).collect();
                    v.sort();
                    format!("{name} ({}): {}", v.len(), v.join(", "))
                };
                // The draw pile is sorted, so it doesn't give away what comes next.
                [
                    pile("Draw", ui.pile_refs(0)),
                    pile("Discard", ui.pile_refs(1)),
                    pile("Exhausted", ui.pile_refs(2)),
                ]
                .join("\n")
            }
            "map" => map_text(app),
            "incense" => incense_text(app),
            "log" => {
                let n = words.next().and_then(|w| w.parse().ok()).unwrap_or(20);
                match app.combat.as_ref() {
                    Some(ui) => {
                        let from = ui.log.len().saturating_sub(n);
                        ui.log[from..].join("\n")
                    }
                    None => "not in a fight".into(),
                }
            }
            _ => return None,
        })
    }

    // ---- the picture of the game right now ----------------------------------

    /// Everything a player would see, as text, plus what they can do.
    pub fn view(&self) -> String {
        let app = &self.app;
        let mut out = vec![header(app)];
        match app.screen() {
            Screen::Combat => out.extend(combat_text(app.combat.as_ref().expect("in a fight"))),
            Screen::Map => out.extend(map_choices(app)),
            _ if self.is_over() => out.push(self.result()),
            _ => out.extend(entry_text(app)),
        }
        out.join("\n")
    }

    /// How the run is going, or how it ended, on one line of JSON after `RESULT `.
    pub fn result(&self) -> String {
        let run = &self.app.run;
        // In a fight the HP that counts is the fight itself; the run learns it when the fight
        // ends. A fight that is lost is a run that is lost, before you press continue.
        let fight = self
            .app
            .combat
            .as_ref()
            .filter(|_| self.app.screen() == Screen::Combat);
        let hp = fight.map_or(run.hp, |ui| ui.combat.player.hp.max(0));
        let fight_lost = fight.is_some_and(|ui| ui.combat.phase == Phase::Lost);
        let outcome = if fight_lost || self.is_over() || run.dead || run.won {
            if run.won { "won" } else { "lost" }
        } else {
            "ongoing"
        };
        // No clock runs here, so the speed bonus is left out rather than always full.
        let score = gloam_core::score::score_for(
            &run.stats,
            run.won,
            hp,
            u64::MAX / 2,
            run.bosses_to_win(),
        );
        let mut json = serde_json::json!({
            "outcome": outcome,
            "seed": run.seed.to_string(),
            "character": run.character.name(),
            "act": run.act,
            "hp": hp,
            "max_hp": run.max_hp,
            "gold": run.gold,
            "deck": run.deck.len(),
            "relics": run.relics.len(),
            "rooms": run.stats.rooms,
            "enemies": run.stats.enemies,
            "elites": run.stats.elites,
            "bosses": run.stats.bosses,
            "score": score.total,
            "commands": self.file.commands.len(),
        });
        if run.mode == gloam_core::run::RunMode::Quick {
            // Gold is not given or used in Quick Play.
            json.as_object_mut().map(|o| o.remove("gold"));
        }
        format!("RESULT {json}")
    }
}

/// The three incense slots, as they are numbered for `burn`, `throw` and `drop`.
fn incense_text(app: &App) -> String {
    let lines: Vec<String> = app
        .incense_held()
        .iter()
        .enumerate()
        .map(|(i, slot)| match slot {
            Some(id) => format!(" {}. {}: {}", i + 1, id.name(), id.description()),
            None => format!(" {}. (empty)", i + 1),
        })
        .collect();
    format!("Incense:\n{}", lines.join("\n"))
}

fn numbers(living: &[usize]) -> String {
    living
        .iter()
        .map(|i| (i + 1).to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn header(app: &App) -> String {
    let run = &app.run;
    let floor = run
        .position
        .map(|id| format!(" floor {}", run.map.node(id).floor + 1))
        .unwrap_or_default();
    let relics: Vec<&str> = run.relics.iter().map(|r| r.name()).collect();
    // In a fight the HP that counts is the fight''s, which the run only learns at its end.
    let hp = match (app.screen(), app.combat.as_ref()) {
        (Screen::Combat, Some(ui)) => ui.combat.player.hp.max(0),
        _ => run.hp,
    };
    let incense: Vec<String> = app
        .incense_held()
        .iter()
        .map(|slot| slot.map_or("-".to_string(), |id| id.name().to_string()))
        .collect();
    // Gold is not given or used in Quick Play.
    let gold = if run.mode == gloam_core::run::RunMode::Quick {
        String::new()
    } else {
        format!(" · {} gold", run.gold)
    };
    format!(
        "== {:?}  {} · seed {} · act {}{floor} · HP {}/{}{gold} · {} cards · relics: {} · incense: [{}]",
        app.screen(),
        run.character.name(),
        run.seed,
        run.act,
        hp,
        run.max_hp,
        run.deck.len(),
        if relics.is_empty() {
            "none".to_string()
        } else {
            relics.join(", ")
        },
        incense.join(" | ")
    )
}

fn plain(segments: &[Segment]) -> String {
    segments
        .iter()
        .map(|s| match s {
            Segment::Text(t) | Segment::Keyword(_, t) => t.clone(),
            Segment::Number { shown, .. } => shown.to_string(),
        })
        .collect()
}

fn kind_word(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Attack => "attack",
        CardKind::Skill => "skill",
        CardKind::Power => "power",
        _ => "other",
    }
}

/// "Cut [1] attack: Deal 6 damage."
fn card_line(card: &CardRef) -> String {
    let def = card.def();
    format!(
        "{} [{}] {}: {}",
        def.display_name(),
        def.cost_label(),
        kind_word(def.kind),
        def.description()
    )
}

fn statuses_text(s: &Statuses) -> String {
    let all: Vec<String> = s
        .iter()
        .map(|(st, n)| {
            if st.counted() {
                format!("{} {n}", st.name_at(n))
            } else {
                st.name().to_string()
            }
        })
        .collect();
    if all.is_empty() {
        String::new()
    } else {
        format!("  [{}]", all.join(", "))
    }
}

fn enemy_text(ui: &CombatUi, i: usize, e: &Enemy) -> String {
    let c = &ui.combat;
    let mut intent = vec![e.intent.name().to_string()];
    let it = c.intent(i);
    if let Some((dmg, hits)) = it.attack {
        intent.push(if hits > 1 {
            format!("attacks {dmg}x{hits}")
        } else {
            format!("attacks {dmg}")
        });
    }
    // What the move puts on you and on itself, so a Thorns or a Strength is not a surprise.
    let (mut shield, mut puts, mut gains) = (0, Vec::new(), Vec::new());
    for effect in e.intent.effects() {
        match effect {
            gloam_core::effect::Effect::Block(n) => shield += n,
            gloam_core::effect::Effect::Apply { status, amount } => {
                puts.push(format!("{amount:+} {}", status.name()))
            }
            gloam_core::effect::Effect::AddToDiscard { card, count } => {
                puts.push(format!("{count} {} into your discard", card.def().name))
            }
            gloam_core::effect::Effect::ApplySelf { status, amount } => {
                gains.push(format!("{amount:+} {}", status.name()))
            }
            gloam_core::effect::Effect::ApplyAllies { status, amount } => {
                gains.push(format!("{amount:+} {} to the others", status.name()))
            }
            _ => {}
        }
    }
    let with = |word: &str, list: &[String]| {
        if list.is_empty() {
            word.to_string()
        } else {
            format!("{word} ({})", list.join(", "))
        }
    };
    for (on, word) in [
        (
            it.block,
            if shield > 0 {
                format!("blocks {shield}")
            } else {
                "blocks".to_string()
            },
        ),
        (it.debuff, with("debuffs you", &puts)),
        (it.buff, with("buffs itself", &gains)),
        (it.steal, "steals a card".to_string()),
        (it.summon, "summons".to_string()),
    ] {
        if on {
            intent.push(word.to_string());
        }
    }
    format!(
        " {}. {}  HP {}/{}{}{}  next: {}",
        i + 1,
        enemy_label(c, i),
        e.hp,
        e.max_hp,
        if e.block > 0 {
            format!("  Block {}", e.block)
        } else {
            String::new()
        },
        statuses_text(&e.statuses),
        if e.statuses.get(gloam_core::status::Status::Stunned) > 0 {
            "does nothing this turn (Stunned)".to_string()
        } else {
            intent.join(" · ")
        }
    )
}

fn combat_text(ui: &CombatUi) -> Vec<String> {
    let c = &ui.combat;
    let p = &c.player;
    let mut out = vec![format!("{} (turn {})", ui.encounter.name(), c.turn)];
    out.push(format!(
        "You: HP {}/{}  Block {}  Energy {}{}",
        p.hp,
        p.max_hp,
        p.block,
        p.energy,
        statuses_text(&p.statuses)
    ));
    if let Some(mush) = c.mush() {
        out.push(format!("Mush: HP {}/{}", mush.hp, mush.max_hp));
    }
    out.push("Enemies:".into());
    for (i, e) in c.enemies.iter().enumerate().filter(|(_, e)| e.is_alive()) {
        out.push(enemy_text(ui, i, e));
    }
    out.push("Hand:".into());
    for (i, card) in c.hand.iter().enumerate() {
        let def = card.def();
        let cost = if def.x_cost || def.unplayable {
            def.cost_label()
        } else {
            c.cost_of(card).to_string()
        };
        let mut flags = Vec::new();
        if def.target == CardTarget::Enemy {
            flags.push("target");
        }
        if matches!(c.phase, Phase::PlayerTurn) && !c.can_play(i) {
            flags.push("can't play");
        }
        // What an attack would really do to each living enemy (their Spore and Vulnerable
        // counted), since the card text cannot know which one you will aim at.
        let mut vs = String::new();
        if def.target == CardTarget::Enemy {
            let each: Vec<String> = c
                .living_enemies()
                .into_iter()
                .filter_map(|e| {
                    let (shown, _, hits) = c.card_damage_preview(&def, e)?;
                    let times = if hits > 1 {
                        format!("x{hits}")
                    } else {
                        String::new()
                    };
                    Some(format!("{}: {shown}{times}", e + 1))
                })
                .collect();
            if !each.is_empty() {
                vs = format!("  [damage vs {}]", each.join(", "));
            }
        }
        out.push(format!(
            " {}. {} [{}] {}: {}{}{}",
            i + 1,
            def.display_name(),
            cost,
            kind_word(def.kind),
            plain(&ui.card_segments(i)),
            vs,
            if flags.is_empty() {
                String::new()
            } else {
                format!("  ({})", flags.join(", "))
            }
        ));
    }
    if c.incense.iter().any(Option::is_some) {
        out.push("Incense:".into());
        for (i, slot) in c.incense.iter().enumerate() {
            if let Some(id) = slot {
                out.push(format!(
                    " {}. {} ({}): {}",
                    i + 1,
                    id.name(),
                    id.verb().to_lowercase(),
                    id.description()
                ));
            }
        }
    }
    out.push(format!(
        "Piles: draw {}, discard {}, exhausted {}",
        c.draw.len(),
        c.discard.len(),
        c.exhaust.len()
    ));
    if let Phase::Choosing { choices } = c.phase {
        out.push("Offered (take one for this combat):".into());
        for (i, id) in choices.into_iter().enumerate() {
            let def = id.def();
            let cost = if def.x_cost || def.unplayable {
                def.cost_label()
            } else {
                def.cost.to_string()
            };
            out.push(format!(
                " {}. {} [{}] {}: {}",
                i + 1,
                def.display_name(),
                cost,
                kind_word(def.kind),
                plain(&def.segments(&p.statuses, None)),
            ));
        }
    }
    out.push(match c.phase {
        Phase::PlayerTurn if c.incense.iter().any(Option::is_some) => {
            "Do: play H [T], burn S, throw S [T], drop S, end".into()
        }
        Phase::PlayerTurn => "Do: play H [T], end".into(),
        Phase::Discarding { count } => {
            format!("Discard {count} more card(s): discard H")
        }
        Phase::Choosing { .. } => "Do: choose N (1-3)".into(),
        Phase::PickingIncense => {
            "Choose an incense to use again and keep. Do: pick S (its slot)".into()
        }
        Phase::PickingCard {
            purpose: PickPurpose::CostCut { amount },
        } => format!("Choose a card: it costs {amount} less this fight. Do: pick H"),
        Phase::Won => "VICTORY. Do: continue".into(),
        Phase::Lost => "DEFEAT. Do: continue".into(),
    });
    out
}

fn map_choices(app: &App) -> Vec<String> {
    let run = &app.run;
    let mut out = vec!["Choose where to go next:".to_string()];
    for (i, id) in app.available_nodes().into_iter().enumerate() {
        let node = run.map.node(id);
        let next: Vec<&str> = node
            .next
            .iter()
            .map(|&n| run.map.node(n).kind.name())
            .collect();
        out.push(format!(
            " {}. {}  (floor {}){}",
            i + 1,
            node.kind.name(),
            node.floor + 1,
            if next.is_empty() {
                String::new()
            } else {
                format!("  leads to: {}", next.join(", "))
            }
        ));
    }
    if run.rewards.is_some() {
        out.push(
            "(You left rewards behind: choose is not needed; they stay until the next room.)"
                .into(),
        );
    }
    out.push("Do: node N, map, deck".into());
    out
}

/// The whole map, one floor per line from the top. Every node says where it leads, so a
/// route can be planned: `Fight[1]->0,1` is the Fight in column 1, which leads to columns 0
/// and 1 of the next floor. `*2` marks a node you can go to now, and 2 is its number for
/// `node N`.
fn map_text(app: &App) -> String {
    let run = &app.run;
    let here = run.position;
    let avail = app.available_nodes();
    let mark = |id: NodeId| {
        let n = run.map.node(id);
        let tag = if Some(id) == here {
            "@".to_string()
        } else if let Some(i) = avail.iter().position(|&a| a == id) {
            format!("*{}", i + 1)
        } else if run.visited.contains(&id) {
            "+".to_string()
        } else {
            String::new()
        };
        let leads: Vec<String> = n
            .next
            .iter()
            .map(|&next| {
                if next == run.map.boss() {
                    "boss".to_string()
                } else {
                    run.map.node(next).col.to_string()
                }
            })
            .collect();
        if leads.is_empty() {
            format!("{tag}{}[{}]", n.kind.name(), n.col)
        } else {
            format!("{tag}{}[{}]->{}", n.kind.name(), n.col, leads.join(","))
        }
    };
    let mut rows = Vec::new();
    for floor in (0..run.map.floor_count()).rev() {
        let nodes: Vec<String> = run.map.floor_nodes(floor).into_iter().map(mark).collect();
        rows.push(format!("{:>2}: {}", floor + 1, nodes.join(" | ")));
    }
    rows.push(format!("boss: {}", mark(run.map.boss())));
    rows.push(
        "([c] column, ->c the columns it leads to on the next floor; @ you, *N you can go: `node N`, + visited)"
            .into(),
    );
    rows.join("\n")
}

fn preview_text(p: &Preview) -> Option<String> {
    match p {
        Preview::Card(c) => Some(card_line(c)),
        Preview::Relic(r) => Some(format!("{}: {}", r.name(), r.description())),
        Preview::Note(_) => None,
    }
}

fn entry_line(i: usize, e: &Entry, gold: i32) -> Vec<String> {
    let mut line = format!(" {}. {}", i + 1, e.title);
    if let Some(p) = e.price {
        line.push_str(&format!("  [{p} gold]"));
    }
    if !e.detail.is_empty() {
        line.push_str(&format!(" — {}", e.detail));
    }
    if !e.enabled {
        // Say why, when it is the money.
        match e.price {
            Some(p) if gold < p => line.push_str(&format!("  (can't: costs {p}, you have {gold})")),
            _ => match e.why_not {
                Some(why) => line.push_str(&format!("  (can't: {why})")),
                None => line.push_str("  (can't: not available now)"),
            },
        }
    }
    let mut out = vec![line];
    out.extend(
        e.previews
            .iter()
            .filter_map(preview_text)
            .map(|t| format!("      {t}")),
    );
    out
}

fn entry_text(app: &App) -> Vec<String> {
    let entries = app.entries();
    let mut out = Vec::new();
    if let Some(kind) = app.pick_kind() {
        out.push(format!(
            "Choose a card ({kind:?}); an upgrade shows first, choose again to confirm."
        ));
    } else if app.picking == Some(crate::app::Pick::Innate) {
        out.push("Make which card Innate? It is in your opening hand every fight.".into());
    }
    for (i, e) in entries.iter().enumerate() {
        out.extend(entry_line(i, e, app.run.gold));
    }
    out.push("Do: choose N, deck, relics".into());
    out
}
