# Design

## Context

- **`crates/run`:**
  - `Run { seed, map, path, board, health, status }`, with `apply(RunAction) -> Result<Vec<RunEvent>, RunRejection>` and `Run::replay`;
  - `RunAction` has `Board(Action)` and `Enter(usize)`; `RunEvent` is `#[non_exhaustive]`; `RunRejection` has four variants;
  - the crate depends only on `mineswept-core` (the solver is a dev-dependency, "the run itself never uses the solver").
- **`crates/solver`:** `hint(BoardView) -> Option<Hint>` gives a `Hint { pos, kind }`, where `kind` is `Safe`, `WrongFlag`, or `Guess(chance)`.
- **`crates/app`:**
  - `hint.rs` keeps a `Hints { shown, used }` resource;
  - `hint_on_key` computes `hint(game.board_view())` and counts it only when it differs from the hint already shown;
  - `hud.rs::hud_text` formats `Hints {used}`;
  - `Game` wraps `Play::Run(Run)` or `Play::Board(Board)`, with `act` and `enter`;
  - `anim::flow` maps run events to screen flow, and its wildcard arm covers new events.
- **`crates/sim`:**
  - `play_run(seed, agent, path)` asks the board agent for a `Move { action, guess }` and applies `RunAction::Board`;
  - `RunBatchReport` aggregates the records, and `runs` has its own `Flags` set.

**Crates touched:** `run` (rules), `app` (input and HUD), and `sim`. Rules stay out of Bevy. No new dependencies.

## Goals / Non-Goals

**Goals:**
- Hint charges as a run resource, spent through the action list so replays stay exact.
- Gold earned when rooms are cleared, ready for shops and relics to spend.
- A simulator player that spends hints, measured, to set up the `economy-tuning` card.

**Non-Goals:** spending gold, shops, relics, retuning floors, and changing hints on single boards.

## Decisions

### The run counts charges; the frontend computes the hint

```rust
pub const STARTING_HINTS: u8 = 2;
pub const ROOM_GOLD: u32 = 10;
pub const ELITE_GOLD: u32 = 25;

pub enum RunAction { Board(Action), Enter(usize), Hint }
pub enum RunEvent  { /* ... */ HintUsed { charges: u8 }, GoldEarned { amount: u32, total: u32 } }
pub enum RunRejection { /* ... */ NoHintCharges, NothingToHint }
impl RunView<'_> { pub fn gold(&self) -> u32; pub fn hint_charges(&self) -> u8; }
```

- **What `RunAction::Hint` does:**
  - It checks, in order, that the run is not over, that the board is not won (`NothingToHint`), and that a charge is left (`NoHintCharges`).
  - It then decrements the charges and returns `[HintUsed { charges }]`. It does not touch the board.
  - A hint on a board not yet started is allowed and costs a charge, which is the player's choice.
- **Why the run doesn't compute the hint:** the hint is a pure function of the board view, so frontends compute it with `mineswept_solver::hint`. The `run` crate then needs no solver dependency, and a replay still reproduces the charges exactly.
- **Alternative:** have `RunAction::Hint` return the hint itself. Rejected, because it would pull the solver into `run` for no gain in reproducibility.

### Gold on clearing

- When a board is won and the run isn't lost, `RoomCleared` is followed by `GoldEarned { amount, total }`. That is 10 gold for an ordinary room and 25 for an elite (`map.kind(position)`). On the last floor, `RunWon` comes after it.
- The event-order doc on `RunEvent` is updated.
- Gold is a `u32`, which can't overflow: at most 6 rooms × 25 per run.
- The amounts are constants to be tuned by `economy-tuning`.

### App

- **`Game`** gains `use_hint() -> Result<(), String>`. In a run it applies `RunAction::Hint`; on a single board it always succeeds.
- **`hint_on_key`:** it computes the next hint as now. If it equals the hint shown, nothing happens. Otherwise, in a run, it calls `use_hint`:
  - on `Ok`, it shows the hint;
  - on `NoHintCharges`, it shows no frame and sets `Hints.out_of_charges`, which the HUD turns into "no hints left" until the next action.
  - On single boards, `used` is counted as now.
- **The HUD's run lines:** `Hints {used}` becomes `Hints {charges}`, and `Gold {gold}` is added after health. Single-board text is unchanged.
- **`anim::flow`:** `HintUsed` and `GoldEarned` fall into the `Stay` arm. A test checks this.
- **Script check:** `key:h` and `hud` show the charges going down. A third `key:h` on a fresh board with 0 charges shows "no hints left".

### Simulator

- **The hint option:** `play_run` gains a `hints: bool` option. When the agent's move is a guess, the option is on and `run.view().hint_charges() > 0`, it:
  1. applies `RunAction::Hint`;
  2. computes `hint(board view)`;
  3. plays `Reveal(pos)` for `Safe` or `Guess`, or `ToggleFlag(pos)` for `WrongFlag`;
  4. counts the hint in the record.

  Agents aren't told: their next move is computed from the new view, as usual.
- **The record and report** gain `hints_used`, `gold` and their means. The `runs` CLI gains the `--hints` switch, and the report's header line says `hints on` when it's set.
- **Signature:** `play_run(seed, agent, path, hints)` replaces the current one, and its callers and tests are updated. A `RunOptions` struct isn't worth adding for one boolean.
- **Measurements:** the rules agent with hints, under both path policies, is recorded in tasks.md and the README. It is the reference player for `economy-tuning`. The `difficulty` test, the solver without hints, is unaffected and must still pass.

## Risks / Trade-offs

- **[Two charges may make hints feel stingy]** → This is a starting value. Shops (`shop-rooms`) sell charges, and the number gets tuned in `economy-tuning`.
- **[A charge spent on an unstarted board]** It reveals only the centre, which wastes a charge. → The player's choice, and documented. A later card can make that hint free if play shows it matters.
- **[Gold with nothing to buy]** For one card, gold only goes up. → Accepted: shops are the next card.
