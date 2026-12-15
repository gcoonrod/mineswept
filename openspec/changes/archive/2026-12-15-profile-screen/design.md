# Design

## Context

- **What `meta` already gives:**
  - `Tally` folds a run's events into a `RunSummary`;
  - `Profile::record` adds a summary and returns the milestones newly earned;
  - `Profile::loadouts`, `levels_unlocked` and `setup(loadout, level)` say what may be played;
  - `to_text` and `from_text` read and write the save format. Reading tells a newer version apart (`ProfileError::is_newer_version`).
- **What the app does today:**
  - It starts a run at launch (`Startup` writes `NewGame`). `AppState` is `Playing`, `Map` or `GameOver`.
  - R (`input::restart_on_key`) starts a new run at once.
  - `Game` holds the run, and every accepted action's events go through its methods (`act`, `enter`, `buy`, `take_relic`, `choose`).
  - It never saves.
- **The HUD and panels:**
  - The HUD and banner are `bevy_ui` text.
  - The map's panel rows are 2D sprites with picking.
- **Web build:** `wasm32-unknown-unknown`, through `scripts/build-web.sh`. `web-sys` 0.3.107 is already in `Cargo.lock`, through Bevy.
- **Crates touched:**
  - `app`: all of the behaviour;
  - `run`: only `ladder::adds`, words for players, beside the rules they describe.

  `meta`, `core`, `solver` and `sim` are unchanged. Every rule about what a profile allows or records stays in `meta`. The app only decides *when* to record, and *where* to store the text.

## Goals / Non-Goals

**Goals:**
- A player chooses each run's loadout and level within what their profile allows, and sees their records and milestones.
- Progress lasts between sessions on desktop and in the browser, and a bad save never stops the game or gets overwritten without being kept.
- Everything that can be decided without Bevy (what the screen shows, what a load means, when a run is recorded, the banner's words) is a plain function with unit tests.
- Developer scripts can drive and inspect the screen, and never touch a player's profile.

**Non-Goals:**
- Resuming a run after quitting.
- Several profiles, deleting a profile in the game, or importing and exporting one.
- Remembering the last choice between launches: the save format stays as it is.
- Pacing milestones for players, or new art. The screen uses the existing colours and font.

## Decisions

### Decision 1: A new `AppState::Profile`, entered at launch and on R

```
             +------------------------------- R / menu ---------------------------+
             v                                                                    |
 launch --> Profile --Start/Enter--> Playing <--> Map --run ends--> GameOver -----+
                                         |                                  ^
                                         +--------- R (abandon) ------------+--> Profile
```

- **`AppState` gains `Profile`, the new default state.**
  - Its `OnEnter` spawns the screen, and `DespawnOnExit(AppState::Profile)` removes it.
  - Boards and the map are already despawned when a run is left.
- **R, in a run:**
  - goes to `Profile` instead of writing `NewGame`;
  - before leaving, the run is offered for recording as abandoned (Decision 3).
- **Start on the screen:**
  - writes `NewGame` with a fresh seed and the setup from `Profile::setup(choice.loadout, choice.level)`. `NewGame` now carries the setup;
  - `start_new_game` uses it instead of `Settings.setup`.
- **Single boards** (`MINESWEPT_BOARD`) keep today's flow: R writes `NewGame` directly, and the screen is never shown.
- **Alternative considered:** a modal overlay drawn over the board. Rejected: the run would exist underneath and need input guards. A state keeps "no actions while the screen is open" true by construction, since the action systems already run only in `Playing` and `Map`.

### Decision 2: The screen is a pure model plus a `bevy_ui` view

- **`profile_screen::Screen::of(&Profile, Choice, Option<&Note>)`** returns plain data:
  - loadout rows: name, available, chosen, and for locked ones the unlocking milestone's title;
  - level rows: number, available, chosen, and for locked ones "Win level N−1";
  - the chosen level's words (`ladder::adds`);
  - record lines;
  - milestone lines: title, earned, and the unlock names (`Relic::name`, `Event::name`, `Loadout::name`);
  - the saving note.

  The script step `dump` logs the same model, so a script sees exactly what the view draws.
- **The view** is `bevy_ui`:
  - a centred column of `Node`s;
  - choice buttons as `Button` entities with a `Choice` component and a `Pointer<Click>` observer;
  - the existing panel colours for available, unavailable and chosen.
  - Clicking a locked choice is refused and logged, changing nothing, like a refused shop row.
  - The screen is rebuilt whenever the choice changes. It is small enough that rebuilding beats patching.
- **Keys:** Enter starts.
- **`Choice { loadout, level }`** is a resource. It starts at Standard and level 0 at launch, and is kept between runs.
- **Alternative considered:** sprites, like the map panel. Rejected: this screen is mostly text and lists, which `bevy_ui` lays out, and it needs no world coordinates.

### Decision 3: `Game` keeps a recording, and the app records when events are produced

- **`Game` gains `recording: Option<Recording>`:**
  - `Recording { setup, tally: Tally, acted: bool, ended: bool }`;
  - it is `Some` only for runs started from the profile screen. Single boards and dev-override runs have none.
- **Every `Game` method that returns accepted events:**
  - feeds them to the tally;
  - sets `acted`;
  - sets `ended` on `RunWon` or `RunLost`.
- **`Game::finished(&mut self) -> Option<RunSummary>`** returns the summary once, when `ended` is newly set. A system chained after the `apply_*` systems calls it, so a won or lost run is recorded in the same frame its last action is applied, before any animation. Closing the window during the end animation loses nothing.
- **`Game::abandon(&mut self) -> Option<RunSummary>`:**
  - is called when R or `menu` leaves a run;
  - returns an `Abandoned` summary if the run `acted` and hasn't `ended`, and `None` otherwise;
  - opening a run and leaving it at once records nothing, so the run count stays honest.
- **Recording a summary:**
  - `Profile::record` adds it and returns the new milestones;
  - `levels_unlocked` is compared before and after, to find an opened level;
  - both go into a `LastRecord` resource for the end banner;
  - the profile is then saved (Decision 4).
- **The banner text** becomes `banner_text(in_run, won, &LastRecord)`, a pure function. Its lines:
  - the outcome;
  - "New: Reach floor 3: unlocks Spyglass";
  - "Level 1 is open";
  - "Press R to continue".
- **Quitting mid-run records nothing.** Recording on `AppExit` would work on desktop, but not reliably in a browser tab being closed. The two platforms should behave the same. Only the run count is at stake: an abandoned run earns no milestone that its events didn't already earn.

### Decision 4: Storage behind one small module, with the decisions kept pure

- **`saving::Store`** is one of:
  - `File { dir: PathBuf }`;
  - `Browser`;
  - `Memory`, for scripts: never saved;
  - `Unavailable(reason)`.
- **Its operations:**
  - `read() -> Result<Option<String>, String>`;
  - `write(&str) -> Result<(), String>`;
  - `set_aside(&str) -> Result<String, String>`, which returns where the copy went.
- **`saving::open(read_result) -> Opened`** is pure and unit-tested. It decides:

  | Saved text | Profile | Saving | Note on the screen |
  |---|---|---|---|
  | none | fresh | on | none |
  | reads | as read | on | none |
  | damaged | fresh, saved at once | on | "Your profile couldn't be read (line 3: …). It was kept as profile-damaged.txt." |
  | newer version | fresh | **off** | "This profile is from a newer version of Mineswept. Progress won't be saved." |
  | read error | fresh | **off** | "Your profile couldn't be loaded (…). Progress won't be saved." |
  | store unavailable | fresh | off | "Progress won't be saved: …" |

  Saving stays off after a read error, because a file that couldn't be read may still be good, and writing would replace it.
- **Desktop:**
  - The data folder comes from environment variables, in a pure `data_dir(os, var)` with a test for each platform:
    - macOS: `$HOME/Library/Application Support/Mineswept`;
    - Linux and other Unix: `$XDG_DATA_HOME/mineswept`, else `$HOME/.local/share/mineswept`;
    - Windows: `%APPDATA%\Mineswept`.
  - `write` creates the folder, writes `profile.txt.tmp`, then calls `fs::rename` onto `profile.txt`. That replaces the old file atomically on Unix, and replaces it on Windows too, since Rust's `rename` asks Windows to.
  - `set_aside` renames to `profile-damaged.txt`.
- **Browser** (`cfg(target_arch = "wasm32")`):
  - `web_sys::window()?.local_storage()` gives the storage; a missing one means `Unavailable`;
  - `get_item`, `set_item` and the key `mineswept-profile`;
  - `set_aside` copies the text to `mineswept-profile-damaged`;
  - the dependency is `web-sys` with the `Window` and `Storage` features, for wasm only.
- **The `Saved` resource** holds `{ profile, store, saving: bool, note }`.
  - It is read once at startup, before the first frame, so the screen never shows an empty profile.
  - A failed write sets the note ("Couldn't save your profile: …"), logs a warning, and leaves saving on, so the next run tries again.
- **Alternative considered:** the `directories` crate for the data folder. Rejected: three environment-variable rules don't justify a dependency, and a pure function tests every platform from any platform.

### Decision 5: Developer overrides skip the screen and are never recorded

- **`Settings` gains `skip_screen: bool`.** It is set by `MINESWEPT_LOADOUT`, `MINESWEPT_LEVEL` or `MINESWEPT_SCRIPT`.
- **With it set:**
  - startup writes `NewGame` with `Settings.setup` and no recording, as today;
  - R restarts at once with the same setup.
- **Overrides are never recorded.** A dev run at level 3 recorded into a profile that never won level 2 would make the saved file unreadable: reading rejects runs at a level no win opened. Skipping the recording entirely is simpler than checking each override against the profile.
- **The store in developer builds:**

  | Case | Store |
  |---|---|
  | `MINESWEPT_PROFILE=PATH` | `File` at that path's folder and name |
  | a script without it | `Memory` |
  | otherwise | the player's |

  `Store::File` therefore holds the file's path, not only its folder. The damaged copy goes next to it as `<stem>-damaged.txt`.
- **The script steps `menu`, `loadout:NAME`, `level:N` and `start`:**
  - click through pointer handling, as `buy:` does;
  - `menu` leaves the run as R does, recording an abandoned run if one is being recorded, and enters `Profile` even with `skip_screen` set;
  - `dump` on the screen logs `Screen::of(..)`;
  - `state` gains `Profile`.
- **Player builds** compile none of this: `skip_screen` stays false, and the store is always the player's.

### Decision 6: The HUD shows the level

`hud_text` gains `level` in `RunLine`. When it isn't 0, it adds `Level N` after the floor on both the room line and the map line. Every existing HUD test still holds at level 0.

## Risks / Trade-offs

- **[R costs a key more]** Starting a fresh run is now R then Enter, where it was R alone. → The screen preselects the last choice, so it is two key presses. That is the price of seeing unlocks between runs.
- **[Quitting dodges an abandoned run]** A player can quit mid-run so it isn't counted as played. → Only "runs played" is affected: wins, milestones and levels come from runs that ended. Resume, a later card, would record properly.
- **[Browser storage can vanish]** Private windows, clearing site data, or a different origin (a local server compared with a hosted page) mean a different or empty profile. → Accepted for v0.6. Export or import is out of scope. The note covers storage that is refused outright.
- **[Two game windows on one profile]** The last to save wins, and one window's runs are lost. → Accepted: rare, and nothing is corrupted, since each write is a whole profile.
- **[No browser test in CI]** The `wasm32` storage code is compiled by CI's web job but not run. → It is kept to a dozen lines over the same pure `open`. Task 5 runs the web build in a browser to check that a profile survives a reload.
- **[The screen's layout at small sizes]** Seven milestone lines, six levels and the records must fit 1280×800, and a browser window. → A column with modest font sizes. Checked with screenshots at the default size and at a small window.
