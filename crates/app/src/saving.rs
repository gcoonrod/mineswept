//! Where the profile is kept, and recording runs in it.
//!
//! The profile is text in the `mineswept-meta` format. On desktop it is
//! `profile.txt` in the game's data folder (see [`data_dir`]); in the
//! browser it is the page's local storage, under [`BROWSER_KEY`]. It is
//! read once at startup ([`Saved::load`]) and saved after every run
//! recorded ([`Saved::record`]).
//!
//! A saved profile that can't be read is set aside, never overwritten:
//! a damaged one is kept beside it (`profile-damaged.txt`, or
//! [`BROWSER_DAMAGED_KEY`]) and a fresh profile starts in its place; one
//! from a newer version is left alone, and progress isn't saved. Either
//! way the game plays on, and [`Saved::note`] says what happened.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use mineswept_meta::{Milestone, Profile, ProfileError, RunSummary};

/// The local storage key holding the profile in the browser.
pub const BROWSER_KEY: &str = "mineswept-profile";
/// The local storage key a damaged profile is kept under in the browser.
pub const BROWSER_DAMAGED_KEY: &str = "mineswept-profile-damaged";
/// The profile's file name in the data folder.
const FILE_NAME: &str = "profile.txt";

/// Where the profile is read from and saved to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Store {
    /// A file on desktop.
    File(PathBuf),
    /// The page's local storage.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Browser,
    /// Nowhere: reads nothing and keeps nothing (scripted runs).
    #[cfg_attr(not(feature = "dev"), allow(dead_code))]
    Memory,
    /// Nowhere, because no storage could be found: why.
    Unavailable(String),
}

impl Store {
    /// The player's store: `profile.txt` in the data folder on desktop,
    /// local storage in the browser.
    pub fn player() -> Self {
        if cfg!(target_arch = "wasm32") {
            return Self::Browser;
        }
        let var = |name: &str| std::env::var(name).ok();
        match data_dir(std::env::consts::OS, var) {
            Some(dir) => Self::File(dir.join(FILE_NAME)),
            None => Self::Unavailable("no home folder to keep it in".into()),
        }
    }

    /// The saved text: `None` when nothing is saved. A file that isn't
    /// text gives its bytes with the bad ones replaced, so it reads as a
    /// damaged profile, not as a store that can't be read.
    ///
    /// # Errors
    ///
    /// Why it couldn't be read.
    pub fn read(&self) -> Result<Option<String>, String> {
        match self {
            Self::File(path) => match std::fs::read(path) {
                Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(format!("{}: {error}", path.display())),
            },
            Self::Browser => browser::read(BROWSER_KEY),
            Self::Memory => Ok(None),
            Self::Unavailable(why) => Err(why.clone()),
        }
    }

    /// Saves `text` in place of what was saved. On desktop it is written
    /// to a temporary file beside the profile, which then replaces it, so
    /// the profile is always whole.
    ///
    /// # Errors
    ///
    /// Why it couldn't be saved.
    pub fn write(&self, text: &str) -> Result<(), String> {
        match self {
            Self::File(path) => write_whole(path, text),
            Self::Browser => browser::write(BROWSER_KEY, text),
            Self::Memory => Ok(()),
            Self::Unavailable(why) => Err(why.clone()),
        }
    }

    /// Keeps `text`, a saved profile that couldn't be read, beside the
    /// profile, replacing any kept before, and says where. On desktop the
    /// file itself is kept, byte for byte.
    ///
    /// # Errors
    ///
    /// Why it couldn't be kept.
    pub fn set_aside(&self, text: &str) -> Result<String, String> {
        match self {
            Self::File(path) => {
                let kept = damaged_path(path);
                let bytes =
                    std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
                write_whole(&kept, &bytes)?;
                Ok(kept.display().to_string())
            }
            Self::Browser => {
                browser::write(BROWSER_DAMAGED_KEY, text)?;
                Ok(format!("the browser's \"{BROWSER_DAMAGED_KEY}\""))
            }
            Self::Memory => Ok("nowhere".into()),
            Self::Unavailable(why) => Err(why.clone()),
        }
    }
}

/// The game's data folder for operating system `os` (as in
/// [`std::env::consts::OS`]), from environment variables read through
/// `var`. `None` without the variables it needs.
pub fn data_dir(os: &str, var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let var = |name: &str| {
        var(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    match os {
        "macos" => Some(var("HOME")?.join("Library/Application Support/Mineswept")),
        "windows" => Some(var("APPDATA")?.join("Mineswept")),
        _ => match var("XDG_DATA_HOME") {
            Some(data) => Some(data.join("mineswept")),
            None => Some(var("HOME")?.join(".local/share/mineswept")),
        },
    }
}

/// Where a damaged profile at `path` is kept: `<stem>-damaged.txt` beside it.
fn damaged_path(path: &Path) -> PathBuf {
    let stem = path
        .file_stem()
        .map_or_else(|| "profile".into(), |stem| stem.to_string_lossy());
    path.with_file_name(format!("{stem}-damaged.txt"))
}

/// Writes `text` to a temporary file beside `path`, creating the folder,
/// then renames it onto `path`.
fn write_whole(path: &Path, text: impl AsRef<[u8]>) -> Result<(), String> {
    let fail = |error: std::io::Error| format!("{}: {error}", path.display());
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(fail)?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    std::fs::write(&temporary, text).map_err(fail)?;
    std::fs::rename(&temporary, path).map_err(fail)
}

#[cfg(target_arch = "wasm32")]
mod browser {
    fn storage() -> Result<web_sys::Storage, String> {
        web_sys::window()
            .ok_or("no browser window")?
            .local_storage()
            .map_err(|_| "local storage was refused".to_owned())?
            .ok_or_else(|| "this browser has no local storage".to_owned())
    }

    pub fn read(key: &str) -> Result<Option<String>, String> {
        storage()?
            .get_item(key)
            .map_err(|_| "local storage couldn't be read".to_owned())
    }

    pub fn write(key: &str, text: &str) -> Result<(), String> {
        storage()?
            .set_item(key, text)
            .map_err(|_| "local storage refused the profile".to_owned())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod browser {
    pub fn read(_: &str) -> Result<Option<String>, String> {
        Err("no browser here".into())
    }

    pub fn write(_: &str, _: &str) -> Result<(), String> {
        Err("no browser here".into())
    }
}

/// What a store's saved text gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opened {
    /// Nothing saved: a fresh profile.
    Fresh,
    /// The saved profile.
    Read(Profile),
    /// A saved profile that can't be read, and why: to be set aside.
    Damaged(String, ProfileError),
    /// A profile from a newer version of the game: to be left alone.
    Newer,
    /// The store couldn't be read, and why.
    Failed(String),
}

/// What the result of reading a store gives.
pub fn open(read: Result<Option<String>, String>) -> Opened {
    match read {
        Err(why) => Opened::Failed(why),
        Ok(None) => Opened::Fresh,
        Ok(Some(text)) => match Profile::from_text(&text) {
            Ok(profile) => Opened::Read(profile),
            Err(error) if error.is_newer_version() => Opened::Newer,
            Err(error) => Opened::Damaged(text, error),
        },
    }
}

/// What recording a run earned, for the end banner.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct LastRecord {
    /// Milestones the run earned.
    pub milestones: Vec<Milestone>,
    /// The ladder level its win opened.
    pub opened: Option<u8>,
}

/// The player's profile, and where it is kept.
#[derive(Resource, Debug)]
pub struct Saved {
    /// The profile played.
    pub profile: Profile,
    store: Store,
    /// Whether runs recorded are saved.
    saving: bool,
    /// A problem with saving, for the profile screen.
    pub note: Option<String>,
}

impl Saved {
    /// Reads the profile from `store`. A damaged one is set aside and a
    /// fresh profile saved in its place; with a newer one, or a store that
    /// can't be read, a fresh profile is played and not saved.
    pub fn load(store: Store) -> Self {
        let opened = open(store.read());
        let damaged = matches!(opened, Opened::Damaged(..));
        let (profile, saving, note) = match (&store, opened) {
            (_, Opened::Fresh) => (Profile::new(), true, None),
            (_, Opened::Read(profile)) => (profile, true, None),
            (_, Opened::Newer) => (
                Profile::new(),
                false,
                Some(
                    "This profile is from a newer version of Mineswept. Progress won't be saved."
                        .into(),
                ),
            ),
            (Store::Unavailable(why), Opened::Failed(_)) => (
                Profile::new(),
                false,
                Some(format!("Progress won't be saved: {why}.")),
            ),
            (_, Opened::Failed(why)) => (
                Profile::new(),
                false,
                Some(format!(
                    "Your profile couldn't be loaded ({why}). Progress won't be saved."
                )),
            ),
            (_, Opened::Damaged(text, error)) => match store.set_aside(&text) {
                Ok(kept) => (
                    Profile::new(),
                    true,
                    Some(format!(
                        "Your profile couldn't be read ({error}). It was kept as {kept}."
                    )),
                ),
                Err(why) => (
                    Profile::new(),
                    false,
                    Some(format!(
                        "Your profile couldn't be read ({error}) or kept aside ({why}). Progress won't be saved."
                    )),
                ),
            },
        };
        if let Some(note) = &note {
            warn!("{note}");
        }
        let mut saved = Self {
            profile,
            store,
            saving,
            note,
        };
        if damaged {
            // The damaged profile was set aside: save the fresh one in its place.
            saved.save();
        }
        saved
    }

    /// Records `summary`, saves the profile, and says what the run earned.
    pub fn record(&mut self, summary: &RunSummary) -> LastRecord {
        let open_before = self.profile.levels_unlocked();
        let milestones = self.profile.record(summary);
        let open_after = self.profile.levels_unlocked();
        info!("recorded a run: {summary:?}");
        self.save();
        LastRecord {
            milestones,
            opened: (open_after > open_before).then_some(open_after),
        }
    }

    /// Saves the profile, unless saving is off. A failure is logged and
    /// noted; the next run recorded tries again.
    fn save(&mut self) {
        if !self.saving {
            return;
        }
        match self.store.write(&self.profile.to_text()) {
            Ok(()) => {
                if self
                    .note
                    .as_deref()
                    .is_some_and(|note| note.starts_with(SAVE_FAILED))
                {
                    self.note = None;
                }
            }
            Err(why) => {
                let note = format!("{SAVE_FAILED}: {why}");
                warn!("{note}");
                self.note = Some(note);
            }
        }
    }
}

/// How a note about a failed save starts.
const SAVE_FAILED: &str = "Couldn't save your profile";

#[cfg(test)]
mod tests {
    use mineswept_meta::Ending;

    use super::*;

    /// A fresh, empty folder for one test.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("mineswept-saving-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn lost_on(floor: u8) -> RunSummary {
        RunSummary {
            level: 0,
            ending: Ending::Lost,
            floor,
            elites: 0,
            puzzles: 0,
            relics: 0,
            gold: 0,
        }
    }

    #[test]
    fn data_folders() {
        let vars = |pairs: &'static [(&str, &str)]| {
            move |name: &str| {
                pairs
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| (*value).to_owned())
            }
        };
        assert_eq!(
            data_dir("macos", vars(&[("HOME", "/Users/a")])),
            Some(PathBuf::from(
                "/Users/a/Library/Application Support/Mineswept"
            ))
        );
        assert_eq!(
            data_dir("linux", vars(&[("HOME", "/home/a")])),
            Some(PathBuf::from("/home/a/.local/share/mineswept"))
        );
        assert_eq!(
            data_dir(
                "linux",
                vars(&[("HOME", "/home/a"), ("XDG_DATA_HOME", "/data")])
            ),
            Some(PathBuf::from("/data/mineswept"))
        );
        assert_eq!(
            data_dir(
                "windows",
                vars(&[("APPDATA", "C:/Users/a/AppData/Roaming")])
            ),
            Some(PathBuf::from("C:/Users/a/AppData/Roaming").join("Mineswept"))
        );
        assert_eq!(data_dir("linux", vars(&[("HOME", "")])), None);
        assert_eq!(data_dir("macos", vars(&[])), None);
        assert_eq!(data_dir("windows", vars(&[("HOME", "/x")])), None);
    }

    #[test]
    fn first_save() {
        let dir = scratch("first");
        let path = dir.join("deeper").join(FILE_NAME);
        let store = Store::File(path.clone());
        let mut saved = Saved::load(store.clone());
        assert_eq!((saved.note.clone(), saved.profile.runs), (None, 0));
        saved.record(&lost_on(3));
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(Profile::from_text(&text).unwrap().runs, 1);
        let entries: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(entries, [FILE_NAME]);
        assert_eq!(Saved::load(store).profile.runs, 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn no_half_written_profile() {
        let dir = scratch("half");
        let path = dir.join(FILE_NAME);
        let mut good = Profile::new();
        good.record(&lost_on(2));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, good.to_text()).unwrap();
        std::fs::write(dir.join("profile.txt.tmp"), "mineswept-pro").unwrap();
        let saved = Saved::load(Store::File(path));
        assert_eq!((saved.profile, saved.note), (good, None));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn damaged_file() {
        let dir = scratch("damaged");
        let path = dir.join(FILE_NAME);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("profile-damaged.txt"), "older").unwrap();
        std::fs::write(&path, "garbage\n").unwrap();
        let mut saved = Saved::load(Store::File(path.clone()));
        let note = saved.note.clone().unwrap();
        assert!(
            note.contains("line 1") && note.contains("profile-damaged.txt"),
            "{note}"
        );
        assert_eq!(saved.profile, Profile::new());
        let kept = std::fs::read_to_string(dir.join("profile-damaged.txt")).unwrap();
        assert_eq!(kept, "garbage\n");
        // A fresh profile is saved in its place, and keeps being saved.
        let fresh = std::fs::read_to_string(&path).unwrap();
        assert_eq!(Profile::from_text(&fresh).unwrap(), Profile::new());
        saved.record(&lost_on(1));
        let after = std::fs::read_to_string(&path).unwrap();
        assert_eq!(Profile::from_text(&after).unwrap().runs, 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn file_that_isnt_text() {
        let dir = scratch("bytes");
        let path = dir.join(FILE_NAME);
        std::fs::create_dir_all(&dir).unwrap();
        let bytes = b"mineswept-profile 2\n\xff\xfe\n";
        std::fs::write(&path, bytes).unwrap();
        let mut saved = Saved::load(Store::File(path.clone()));
        assert!(saved.note.clone().unwrap().contains("profile-damaged.txt"));
        assert_eq!(
            std::fs::read(dir.join("profile-damaged.txt")).unwrap(),
            bytes
        );
        // Saving stays on.
        saved.record(&lost_on(1));
        let after = std::fs::read_to_string(&path).unwrap();
        assert_eq!(Profile::from_text(&after).unwrap().runs, 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn newer_file() {
        let dir = scratch("newer");
        let path = dir.join(FILE_NAME);
        std::fs::create_dir_all(&dir).unwrap();
        let newer = "mineswept-profile 9\nwhatever 1\n";
        std::fs::write(&path, newer).unwrap();
        let mut saved = Saved::load(Store::File(path.clone()));
        assert!(saved.note.clone().unwrap().contains("won't be saved"));
        saved.record(&lost_on(1));
        assert_eq!(saved.profile.runs, 1);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), newer);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn read_error_turns_saving_off() {
        // A folder where the profile should be can't be read as text.
        let dir = scratch("unreadable");
        let path = dir.join(FILE_NAME);
        std::fs::create_dir_all(&path).unwrap();
        let mut saved = Saved::load(Store::File(path.clone()));
        let note = saved.note.clone().unwrap();
        assert!(
            note.contains("couldn't be loaded") && note.contains("won't be saved"),
            "{note}"
        );
        saved.record(&lost_on(1));
        assert!(path.is_dir());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn no_home_folder() {
        let mut saved = Saved::load(Store::Unavailable("no home folder to keep it in".into()));
        assert_eq!(
            saved.note.as_deref(),
            Some("Progress won't be saved: no home folder to keep it in.")
        );
        saved.record(&lost_on(2));
        assert_eq!(saved.profile.runs, 1);
    }

    #[test]
    fn save_fails_and_recovers() {
        let dir = scratch("fails");
        std::fs::create_dir_all(&dir).unwrap();
        let blocker = dir.join("blocked");
        let mut saved = Saved::load(Store::File(blocker.join(FILE_NAME)));
        assert_eq!(saved.note, None);
        // Then the profile's folder becomes a file, so it can't be created.
        std::fs::write(&blocker, "").unwrap();
        saved.record(&lost_on(1));
        assert!(saved.note.clone().unwrap().starts_with(SAVE_FAILED));
        // Once saving works again, the note goes.
        std::fs::remove_file(&blocker).unwrap();
        saved.record(&lost_on(1));
        assert_eq!(saved.note, None);
        let text = std::fs::read_to_string(blocker.join(FILE_NAME)).unwrap();
        assert_eq!(Profile::from_text(&text).unwrap().runs, 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn memory_keeps_nothing() {
        let mut saved = Saved::load(Store::Memory);
        assert_eq!(saved.note, None);
        saved.record(&lost_on(3));
        assert_eq!(Store::Memory.read(), Ok(None));
        assert_eq!(saved.profile.runs, 1);
    }

    #[test]
    fn what_a_record_earned() {
        let mut saved = Saved::load(Store::Memory);
        let first = saved.record(&lost_on(3));
        assert_eq!(first.milestones, [Milestone::Floor3]);
        assert_eq!(first.opened, None);
        let won = RunSummary {
            ending: Ending::Won,
            floor: 6,
            ..lost_on(6)
        };
        let record = saved.record(&won);
        assert!(record.milestones.contains(&Milestone::Win));
        assert_eq!(record.opened, Some(1));
        assert_eq!(saved.record(&won).opened, None);
    }

    #[test]
    fn opened_cases() {
        assert_eq!(open(Ok(None)), Opened::Fresh);
        assert_eq!(open(Err("x".into())), Opened::Failed("x".into()));
        let text = Profile::new().to_text();
        assert_eq!(open(Ok(Some(text))), Opened::Read(Profile::new()));
        assert_eq!(
            open(Ok(Some("mineswept-profile 99\n".into()))),
            Opened::Newer
        );
        assert!(matches!(open(Ok(Some("x".into()))), Opened::Damaged(..)));
    }
}
