# Proposal

Roadmap milestone: **v0.6, meta-progression**. This is card 5 of 5, the last, after:
- save-profile;
- run-setup;
- milestones-unlocks;
- ascension.

## Why

The engine-free crates can now:
- record runs in a profile;
- earn milestones that unlock relics, events and loadouts;
- open ladder levels with wins;
- write the profile as text.

None of it reaches players yet. The app always plays the default setup and never saves. This card is the app side: a screen to choose a run and see what has been earned, and a profile that lasts between sessions on desktop and in the browser. With it, v0.6 is playable as meta-progression.

## What Changes

- **A profile screen, before every run.** The game opens on it, and every run comes back to it. It shows:
  - **the choice of the next run:**
    - the loadouts, with the locked ones greyed and the milestone that unlocks each;
    - the ladder levels 0 to 5, the locked ones greyed, and what the chosen level adds;
    - a Start button (Enter also starts);
  - **the records:** runs played and won, elites cleared and puzzles solved, and runs, wins and the best floor for each level played;
  - **the milestones:** each one's title, whether it is earned, and what it unlocks;
  - **a line about saving** when there is a problem, for example a damaged save set aside.

  The choice is kept for the session: after a run, Start plays the same loadout and level again.
- **Flow:**
  ```
  launch --> Profile screen --Start/Enter--> run (rooms and map)
                 ^                              |
                 +------ R (after the end, or mid-run) <----+
  ```
  R at the end of a run, or during one, goes back to the screen instead of starting a new run at once. Single boards (a developer option) restart directly, as now.
- **Recording runs.** A run started from the screen is recorded in the profile:
  - won or lost, as soon as its final event is produced, without waiting for the animation;
  - abandoned, when R leaves it mid-run, but only if at least one action was accepted. Opening a run and leaving it untouched records nothing.

  Quitting the game mid-run records nothing: there is no resume yet.
- **The end banner** names each milestone the run earned and what it unlocks, and any ladder level it opened, then says "Press R to continue".
- **The run HUD** shows the ladder level when it isn't 0.
- **Saving.** The profile is saved after every run recorded:
  - **On desktop**, as `profile.txt` in the platform's data folder. On macOS that is `~/Library/Application Support/Mineswept`, on Linux `$XDG_DATA_HOME/mineswept` (else `~/.local/share/mineswept`), and on Windows `%APPDATA%\Mineswept`. A write goes to a temporary file first and then replaces the old one, so a crash can't leave half a profile.
  - **In the browser**, in local storage under the key `mineswept-profile`.

  The profile is read at launch:
  - a missing one starts fresh;
  - a damaged one is set aside (`profile-damaged.txt`, or the key `mineswept-profile-damaged`) and a fresh profile starts, and the screen says so;
  - one from a newer version is left untouched: the game plays a fresh profile without saving it, and the screen says so;
  - storage that can't be used (no home folder, no local storage) means playing without saving, and the screen says so.
- **Ladder words:** each level gets a short line for players, such as "Shop prices +25%", in the `run` crate, next to the rules it describes.
- **Developer tools:**
  - **`MINESWEPT_PROFILE=PATH`** (desktop) reads and saves that file instead of the player's.
  - **A scripted run without `MINESWEPT_PROFILE`** uses a fresh profile that is never saved, so scripts never touch a player's profile.
  - **`MINESWEPT_LOADOUT`, `MINESWEPT_LEVEL` and `MINESWEPT_SCRIPT`** skip the screen: every run, restarts included, starts at once with the override's setup, as today. Runs started this way are never recorded: a run at a level the profile hasn't opened would make the saved file unreadable.
  - **New script steps:**
    - `menu` opens the profile screen;
    - `loadout:NAME` and `level:N` click a choice;
    - `start` clicks Start;
    - `dump` on the screen logs what it shows;
    - `state` reports `Profile`.

## Capabilities

### New Capabilities
- `profile-screen`: the screen before every run: choosing a loadout and a ladder level within what the profile has unlocked, starting the run, and showing the records and milestones.
- `profile-saving`: when the app records a run in the profile, and how the profile is stored and read on desktop and in the browser, damaged, newer and unavailable storage included.

### Modified Capabilities
- `run-view`: a run starts from the profile screen instead of at launch; R returns to the screen; the end banner names new milestones and levels; the HUD shows the level.
- `dev-tools`: the loadout and level overrides skip the screen and aren't recorded; `MINESWEPT_PROFILE`; scripts use a throwaway profile; new script steps for the screen.
- `ladder`: each level has a line for players saying what it adds.

## Impact

- **`crates/app`:**
  - new modules: `profile_screen` (the screen) and `saving` (recording and storage);
  - `main.rs`: a new `AppState::Profile`, the startup flow, and R;
  - `game.rs`: a tally of the run's events, and whether the run is recorded;
  - `hud.rs`: the level, and the banner lines;
  - `dev/`: the new variable and steps.

  New dependencies:
  - `mineswept-meta`;
  - `web-sys` with the `Window` and `Storage` features, for wasm only. It is already in the lock file, through Bevy.

  No new desktop dependency: the data folder comes from environment variables.
- **`crates/run`:** `ladder::adds(level)`, the line for players. No rule changes.
- **`crates/meta`, `core`, `solver` and `sim`:** unchanged. The save format stays version 2.
- **README:**
  - the profile screen;
  - where the profile is saved;
  - the new developer variable and script steps.

  The Status section moves to v0.6.
- **Out of scope:**
  - resuming a run after quitting;
  - several profiles, or deleting a profile in the game;
  - exporting a profile;
  - pacing the milestones for players.
