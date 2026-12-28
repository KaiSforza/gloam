//! The graphical front end's place: not built yet. It is a stub so that the choice of a
//! frontend (`gloam-play --frontend gui`) has somewhere to land.

use super::Backend;
use crate::action::Action;
use gloam_core::character::Character;
use gloam_core::seed::Seed;
use gloam_middle::session::Session;

/// A game on the graphical front end. Every command says it is not built yet.
pub struct GuiBackend {
    session: Session,
}

impl GuiBackend {
    /// A new run, as every backend starts one (nothing is drawn).
    pub fn new(seed: Seed, character: Character, quick: bool) -> GuiBackend {
        let mut session = Session::new(seed);
        session.menu.character = character;
        session.menu.quick = quick;
        session.start_run();
        GuiBackend { session }
    }
}

impl Backend for GuiBackend {
    fn session(&self) -> &Session {
        &self.session
    }

    fn session_mut(&mut self) -> &mut Session {
        &mut self.session
    }

    fn execute(&mut self, _action: Action) -> Result<(), String> {
        Err("the gui backend is not built yet".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stub_says_it_is_not_built() {
        let seed = "3ABC-DEF4".parse().unwrap();
        let mut gui = GuiBackend::new(seed, Character::Haunter, false);
        assert_eq!(
            gui.execute(Action::Continue),
            Err("the gui backend is not built yet".to_string())
        );
    }
}
