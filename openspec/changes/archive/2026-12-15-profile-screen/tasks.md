# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/profile-screen` (from `develop`), verify that `scripts/ci.sh` passes before any change.

## 2. Ladder words (`crates/run`)

- [x] 2.1 Add `ladder::adds(level) -> &'static str` with the six lines of the ladder spec. Test "Level words", and that every level from 0 to `MAX_LEVEL` has a line. Verify `cargo test -p mineswept-run` and clippy.

## 3. Saving (`crates/app/src/saving.rs`)

- [x] 3.1 Add `mineswept-meta` to the app, and `web-sys` (`Window`, `Storage`) for wasm only.
- [x] 3.2 `Store` (`File`, `Browser`, `Memory`, `Unavailable`) with `read`, `write` and `set_aside`, and the pure `data_dir(os, var)` (design, Decision 4). Tests:
  - `data_dir` for macOS, Linux with and without `XDG_DATA_HOME`, Windows, and no home;
  - file stores in a fresh temp folder:
    - "First save" creates the folder;
    - a write leaves no `.tmp` behind;
    - "No half-written profile", with a stray `.tmp` beside a good `profile.txt`, still reads the good one;
    - `set_aside` gives `profile-damaged.txt`, replacing an older one;
  - `Memory` reads nothing and writes nothing.
- [x] 3.3 The pure `open(read_result) -> Opened` and the `Saved` resource, read at startup (Decision 4's table). Tests:
  - one case for each table row: "No profile yet", a readable profile, "Damaged file" with its note naming the line, "Newer file" with saving off, a read error, "No home folder".
- [x] 3.4 `wasm32` browser store over local storage. Verify `cargo check --target wasm32-unknown-unknown -p mineswept-app`.

## 4. Recording runs (`crates/app/src/game.rs`, `main.rs`)

- [x] 4.1 `Recording` in `Game`: the tally is fed by every accepted batch, and `finished()` and `abandon()` work as in Decision 3. Tests:
  - a lost run's summary comes from `finished()` once, as soon as the losing action is applied;
  - "Leaving a played run" gives `Abandoned`, and "Leaving an untouched run" gives nothing;
  - a run that ended gives nothing on `abandon()`;
  - single boards and runs without a recording give nothing.
- [x] 4.2 The recording system, chained after the `apply_*` systems:
  - it records into `Saved`, fills `LastRecord` (new milestones, opened level) and saves;
  - a failed save sets the note and keeps saving on.

  Tests, with a `Memory` store and a failing test store:
  - "Lost run recorded";
  - "Quit during the end animation": the profile counts the win while playback is still queued;
  - "Save fails".

## 5. The profile screen and flow (`crates/app/src/profile_screen.rs`, `main.rs`, `input.rs`, `hud.rs`)

- [x] 5.1 `AppState::Profile` as the default state, `Choice`, and `NewGame` carrying the setup. R leaves a run for the screen, abandoning it (Decision 1); single boards restart as before. Update the existing restart tests. Tests:
  - "Launch" (profile-screen and run-view);
  - "Restart from the map" and "Restart mid-room" now reach the screen;
  - "Same choice again".
- [x] 5.2 The pure `Screen::of(..)` model (Decision 2). Tests:
  - "Locked loadout", "Unlocked loadout";
  - "Locked level", "Opened level";
  - "Records after runs";
  - "Milestone list";
  - the saving note shown.
- [x] 5.3 The `bevy_ui` view of the model, click handling with refusals logged, and Enter to start. Tests:
  - "Start" with Scout, from a profile with Floor 5;
  - "Pools from the profile" with a fresh profile;
  - clicking a locked choice changes nothing.
- [x] 5.4 The end banner from `LastRecord`, and the HUD's level (Decision 6). Tests:
  - "Run won", "Run lost" with "Press R to continue";
  - "New milestone", "Level opened";
  - "Ladder level" in the HUD at levels 2 and 0, with every existing HUD test unchanged.

## 6. Developer tools (`crates/app/src/dev/`)

- [x] 6.1 `skip_screen` from `MINESWEPT_LOADOUT`, `MINESWEPT_LEVEL` and `MINESWEPT_SCRIPT`; override runs not recorded; `MINESWEPT_PROFILE`; `Memory` for scripts without it (Decision 5). Update the module docs and the existing override tests. Tests:
  - "Scout in the app" and "Level in the app" start at once, as does the run after R;
  - "Override not recorded";
  - "Profile at a path";
  - "Script with no profile path".
- [x] 6.2 The script steps `menu`, `loadout:NAME`, `level:N` and `start`, `dump` on the screen, and `state` reporting `Profile`. Update the step docs. Tests for parsing each step, and refusals for unknown names and levels.
- [x] 6.3 Run the app, unsandboxed, with `MINESWEPT_PROFILE` in the scratchpad:
  - "Screen dump" on a fresh profile;
  - "Locked choice";
  - play a run to its end from `start` and check the banner, then `menu dump` for the records;
  - "Choose and start" with a profile file holding Floor 5;
  - "Damaged file" and "Newer file" with hand-written files;
  - screenshots of the screen at the default window size and at a small one.

  Done: on a fresh profile `menu dump` showed both loadouts and levels 1 to 5 locked, `level:3` was refused and logged, `start` played seed 0 to a loss on floor 5, recorded at once, with the banner naming Reach floor 3, Reach floor 5 and Clear 2 elites, and `menu dump` then showed the records. With that profile, `menu loadout:scout start hud` gave 0 hint charges, and the untouched run left by R wasn't recorded. A damaged file was kept as `profile-damaged.txt` with the note; a version 9 file stayed byte-for-byte, with progress unsaved. Screenshots, taken once the display was awake, at 1280 by 800 and 800 by 560: the first small one ran Records and Milestones off both sides and cut the title, so the two lists now wrap one under the other when they don't fit, and the screen is centred by auto margins so a short window cuts only its bottom. The default size looks as before. A flaky test (Start played a frame late when the screen's systems happened to run after `start_new_game`) led to an explicit order: the game's systems run after `ScreenSystems`. After the review on the pull request: moves and choices made in the frame the player leaves are dropped (`staying`), so they can't bring the abandoned run back; the button rows wrap too, so every loadout is in reach at 440 pixels wide; and a profile file that isn't text is set aside, byte for byte, as a damaged one, instead of turning saving off.

## 7. Browser and docs

- [x] 7.1 Build the web preview (`scripts/build-web.sh web-preview`), serve it locally, and check "Reload" in a browser: record a run, reload, and see it counted. If no browser can be driven from here, ask the user to check it, and record who checked it here.

  Done: no browser could be driven from here, so the user checked it on 2026-12-15 with the preview served from `target/web`. They started a run, revealed a tile and pressed R, and the screen showed Runs 1; after a reload it still did.
- [x] 7.2 README:
  - the profile screen and the new flow (R, Enter);
  - where the profile is saved on each platform, and the damaged, newer and unavailable cases;
  - `MINESWEPT_PROFILE`, `skip_screen` behaviour for the overrides and scripts, and the new script steps;
  - the Status section for v0.6.
- [x] 7.3 Run `scripts/ci.sh`, and record the results here.

  `scripts/ci.sh`: all checks passed. App tests: 127 with the `dev` feature. Clippy is clean for the player build, the `dev` build and `wasm32`.

## 8. Workflow follow-up

- [x] 8.1 Push `feature/profile-screen` and open a pull request into `develop`, once the user approves. After the merge, archive the change: create the new `profile-screen` and `profile-saving` main specs by hand, and sync the `run-view`, `dev-tools` and `ladder` deltas.
