//! Saves in the browser: the page's `localStorage` (per browser and per origin), with the
//! encoding of `gloam_middle::json_storage`.

use gloam_middle::json_storage::{JsonStorage, KeyValue};
use gloam_middle::storage::StorageError;

/// `window.localStorage` as a [`KeyValue`].
pub struct WebKv(web_sys::Storage);

fn failed(e: wasm_bindgen::JsValue) -> StorageError {
    // A full or forbidden storage throws; the text reaches the player as a notice line.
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

use gloam_middle::storage::{Kept, keep_session};
use gloam_tui::app::App;

/// What the page keeps between visits, and what was last written.
pub struct Saves {
    storage: Option<LocalStorage>,
    kept: Kept,
}

impl Saves {
    /// Open the page's storage and read what an earlier visit kept into the app.
    pub fn new(app: &mut App) -> Saves {
        let storage = open();
        match &storage {
            Some(s) => app.session.load(s),
            None => {
                web_sys::console::warn_1(&"no localStorage: nothing will be saved".into());
                app.session.notice = Some(gloam_middle::text::unsaved_notice().to_string());
            }
        }
        Saves {
            storage,
            kept: Kept::default(),
        }
    }

    /// Let `dt_ms` of time pass: a save that failed is tried again every few seconds.
    pub fn tick(&mut self, dt_ms: u64) {
        self.kept.tick(dt_ms);
    }

    /// Do what the app asked to have kept since last time. A failure never interrupts the
    /// game: it is tried again later and shown in the notice line.
    pub fn flush(&mut self, app: &mut App) {
        keep_session(
            &mut app.session,
            self.storage.as_mut().map(|s| s as _),
            &mut self.kept,
        );
    }

    /// The page is going away or out of sight (a phone may kill it there): keep a win and
    /// the time played too.
    pub fn leave(&mut self, app: &mut App) {
        app.session.on_exit();
        self.kept.forget();
        // What failed is tried once more, whatever the time (as the terminal's exit does).
        self.kept.retry_now();
        self.flush(app);
    }
}
