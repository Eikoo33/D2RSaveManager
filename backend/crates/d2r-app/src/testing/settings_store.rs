//! Hand-written settings store for the tests: the file is a value in memory, shared by the
//! clones of the store, and every write is kept.

use std::io;
use std::sync::{Arc, Mutex};

use crate::settings::settings_store::{SettingsStore, StoredSettings};
use crate::settings::{Settings, daily_time_text};

/// State shared by the clones of a store.
struct State {
    file: Result<Option<StoredSettings>, String>,
    saved: Vec<Settings>,
    writable: bool,
}

/// Settings store in memory: a write replaces the file by the written values.
#[derive(Clone)]
pub struct FakeSettingsStore(Arc<Mutex<State>>);

impl FakeSettingsStore {
    /// A store whose file is `file`: none, its values, or the reason why it cannot be read.
    fn with_file(file: Result<Option<StoredSettings>, String>) -> Self {
        FakeSettingsStore(Arc::new(Mutex::new(State {
            file,
            saved: Vec::new(),
            writable: true,
        })))
    }

    /// A store without file.
    pub fn empty() -> Self {
        Self::with_file(Ok(None))
    }

    /// A store whose file holds `stored`.
    pub fn holding(stored: StoredSettings) -> Self {
        Self::with_file(Ok(Some(stored)))
    }

    /// A store whose file cannot be read, for `reason`.
    pub fn unreadable(reason: &str) -> Self {
        Self::with_file(Err(reason.to_owned()))
    }

    /// Its file now holds `stored`, as when another program replaced it.
    pub fn replace(&self, stored: StoredSettings) {
        self.state().file = Ok(Some(stored));
    }

    /// The same store, whose writes fail.
    pub fn read_only(self) -> Self {
        self.state().writable = false;
        self
    }

    /// The settings written, in order.
    pub fn saved(&self) -> Vec<Settings> {
        self.state().saved.clone()
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.lock().expect("state")
    }
}

impl SettingsStore for FakeSettingsStore {
    fn load(&self) -> Result<Option<StoredSettings>, String> {
        self.state().file.clone()
    }

    fn save(&self, settings: &Settings) -> io::Result<()> {
        let mut state = self.state();
        if !state.writable {
            return Err(io::Error::other("read-only"));
        }
        state.saved.push(settings.clone());
        state.file = Ok(Some(stored(settings)));
        Ok(())
    }
}

/// The values a written file holds.
fn stored(settings: &Settings) -> StoredSettings {
    let backup = &settings.backup;
    StoredSettings {
        saves_dir: Some(settings.saves_dir.to_string_lossy().into_owned()),
        language: Some(settings.language.key().to_owned()),
        item_language: Some(settings.item_language.key().to_owned()),
        scan_interval_minutes: Some(settings.scan_interval_minutes),
        live_scan_seconds: Some(settings.live_scan_seconds),
        mule_regex: Some(settings.mule_regex.clone()),
        show_misc_items: Some(settings.show_misc_items),
        dated_collections: Some(settings.dated_collections),
        log_level: Some(settings.log_level.key().to_owned()),
        game_kind: Some(settings.game_mode.game_kind.key().to_owned()),
        hardcore: Some(settings.game_mode.hardcore),
        game_mode_locked: Some(settings.game_mode_locked),
        max_floating_cards: i32::try_from(settings.max_floating_cards).ok(),
        overlay_opacity: Some(settings.overlay_opacity),
        overlay_start_with_game: Some(settings.overlay_start_with_game),
        overlay_place: Some(settings.overlay_place.key().to_owned()),
        overlay_shortcut: Some(settings.overlay_shortcut.to_string()),
        backup_enabled: Some(backup.enabled),
        backup_dir: Some(backup.dir.clone()),
        backup_on_startup: Some(backup.on_startup),
        backup_game_interval_minutes: Some(backup.game_interval_minutes),
        backup_daily_time: Some(daily_time_text(backup.daily_time)),
        backup_git: Some(backup.git),
        backup_git_message: Some(backup.git_message.clone()),
        backup_git_ssh_key: Some(backup.git_ssh_key.clone()),
        backup_kept_copies: i32::try_from(backup.kept_copies).ok(),
    }
}
