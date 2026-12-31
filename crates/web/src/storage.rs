//! Saves in the browser: the page's `localStorage` (per browser and per origin), with the
//! encoding of `gloam_middle::json_storage`.

use gloam_middle::json_storage::{JsonStorage, KeyValue};
use gloam_middle::storage::StorageError;

/// `window.localStorage` as a [`KeyValue`].
pub struct WebKv(web_sys::Storage);

fn failed(e: wasm_bindgen::JsValue) -> StorageError {
    // A full or forbidden storage throws; the message is only for the console.
    StorageError(format!("localStorage: {e:?}"))
}

impl KeyValue for WebKv {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        self.0.get_item(key).map_err(failed)
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.0.set_item(key, value).map_err(failed)
    }

    fn remove(&mut self, key: &str) -> Result<(), StorageError> {
        self.0.remove_item(key).map_err(failed)
    }

    fn now_secs(&self) -> i64 {
        (js_sys::Date::now() / 1000.0) as i64
    }
}

/// The browser's saves.
pub type LocalStorage = JsonStorage<WebKv>;

/// The page's `localStorage`, or `None` where there is none (blocked by the browser's
/// settings, say): the game then runs without saves.
pub fn open() -> Option<LocalStorage> {
    let storage = web_sys::window()?.local_storage().ok().flatten()?;
    Some(JsonStorage::new(WebKv(storage)))
}

use gloam_middle::storage::{Done, Effect, Kept, keep_effects};
use gloam_tui::app::App;

/// What the page keeps between visits, and what was last written.
pub struct Saves {
    storage: Option<LocalStorage>,
    kept: Kept,
}

impl Saves {
    /// Open the page'"'"'s storage and read what an earlier visit kept into the app.
    pub fn new(app: &mut App) -> Saves {
        let storage = open();
        match &storage {
            Some(s) => app.session.load(s),
            None => web_sys::console::warn_1(&"no localStorage: nothing will be saved".into()),
        }
        Saves {
            storage,
            kept: Kept::default(),
        }
    }

    /// Do what the app asked to have kept since last time. A failure never interrupts the
    /// game: the next save tries again.
    pub fn flush(&mut self, app: &mut App) {
        let effects = app.session.take_effects();
        let done = match self.storage.as_mut() {
            Some(s) => keep_effects(s, effects, &mut self.kept),
            None => Done {
                history: effects
                    .iter()
                    .any(|e| matches!(e, Effect::LoadHistory))
                    .then(Vec::new),
                error: None,
            },
        };
        if let Some(rows) = done.history {
            app.set_history(rows);
        }
        if let Some(error) = done.error {
            app.session.note_storage_error(&error);
        }
    }

    /// The page is going away or out of sight (a phone may kill it there): keep a win and
    /// the time played too.
    pub fn leave(&mut self, app: &mut App) {
        app.session.on_exit();
        self.kept.forget();
        self.flush(app);
    }
}
