# profile-saving Specification

## Purpose

How the app records runs in the player's profile and keeps it between sessions: a text file on desktop, browser storage on the web, and what happens when the saved profile is damaged, from a newer version, or can't be saved.

## Requirements

### Requirement: Recording finished runs
A run started from the profile screen SHALL be recorded in the profile when it is won or lost, as soon as the event that ends it is produced, from a summary of all its events and its setup. A single board SHALL never be recorded.

#### Scenario: Lost run recorded
- **WHEN** a run loses its last health on floor 2
- **THEN** the profile counts one more run, at the run's level, with best floor at least 2, before the end banner appears

#### Scenario: Quit during the end animation
- **WHEN** the window is closed while a won run's final events are still playing
- **THEN** the saved profile already counts the win

### Requirement: Recording abandoned runs
Leaving a run that hasn't ended SHALL record it as abandoned, but only if the run accepted at least one action. Leaving a run that accepted none SHALL record nothing. Quitting the game during a run SHALL record nothing.

#### Scenario: Leaving a played run
- **WHEN** the player reveals a tile in a run and presses R
- **THEN** the profile counts one more run and no more wins

#### Scenario: Leaving an untouched run
- **WHEN** the player starts a run and presses R before any action
- **THEN** the profile's records are unchanged

### Requirement: Saving the profile
After every run recorded, the profile SHALL be saved in the profile format. A failed save SHALL be logged and shown on the profile screen, and play SHALL go on.

#### Scenario: Saved after a run
- **WHEN** a run is recorded and the game is started again
- **THEN** the profile screen shows the records with that run

#### Scenario: Save fails
- **WHEN** a save fails
- **THEN** the profile screen says the profile couldn't be saved, and a new run can still be started

### Requirement: Desktop storage
On desktop, the profile SHALL be stored as `profile.txt` in the game's data folder: `~/Library/Application Support/Mineswept` on macOS, `$XDG_DATA_HOME/mineswept` on Linux (or `~/.local/share/mineswept` when that variable isn't set) and `%APPDATA%\Mineswept` on Windows, created when first needed. A save SHALL write a temporary file in that folder and then replace `profile.txt` with it, so the file is always a whole profile.

#### Scenario: First save
- **WHEN** a first run is recorded on a machine with no saved profile
- **THEN** the data folder is created and holds `profile.txt`, which reads back as the profile

#### Scenario: No half-written profile
- **WHEN** a save is interrupted before the temporary file replaces `profile.txt`
- **THEN** `profile.txt` still holds the previous profile

### Requirement: Browser storage
In the browser, the profile SHALL be stored in the page's local storage under the key `mineswept-profile`.

#### Scenario: Reload
- **WHEN** a run is recorded in the browser and the page is reloaded
- **THEN** the profile screen shows the records with that run

### Requirement: Reading the saved profile
At launch the game SHALL read the saved profile. With none saved, it SHALL start a fresh profile.

#### Scenario: No profile yet
- **WHEN** the game starts with nothing saved
- **THEN** the profile screen shows a fresh profile, with no problem reported

### Requirement: Damaged saved profile
A saved profile that can't be read, for a reason other than a newer version, SHALL be set aside (on desktop renamed to `profile-damaged.txt`, in the browser copied to the key `mineswept-profile-damaged`), replacing any earlier one set aside, and a fresh profile SHALL start and be saved in its place. The profile screen SHALL say that the old profile couldn't be read, why, and where it was kept.

#### Scenario: Damaged file
- **WHEN** the game starts and `profile.txt` doesn't start with a profile header
- **THEN** the file is kept as `profile-damaged.txt`, the screen shows a fresh profile and says the old one couldn't be read and was kept

### Requirement: Newer saved profile
A saved profile from a newer format version SHALL be left untouched. The game SHALL play a fresh profile that is never saved, and the profile screen SHALL say that the profile is from a newer version of the game and that progress won't be saved.

#### Scenario: Newer file
- **WHEN** the game starts and `profile.txt` says format version 9, and a run is recorded
- **THEN** `profile.txt` is unchanged, and the screen says progress isn't being saved

### Requirement: Storage unavailable
When the profile can't be stored at all (on desktop no data folder can be found, in the browser local storage is missing or refused), the game SHALL play a fresh profile without saving it, and the profile screen SHALL say that progress won't be saved.

#### Scenario: No home folder
- **WHEN** the game starts on desktop with no data folder to be found
- **THEN** the screen shows a fresh profile and says progress won't be saved, and runs can still be played
