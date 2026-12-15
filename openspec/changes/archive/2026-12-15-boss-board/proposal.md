# Proposal: boss-board

Milestone: v0.7 content. The first of the boss's three cards, agreed in exploration:
- boss-board (this card): the board's rules, its solver and its simulator support;
- boss-room: a seventh floor with only the boss room, which every path reaches, and a run won by beating the boss;
- boss-view: the boss board in the app.

After them comes the Vault, a new encounter kind.

## Why

A run ends with an ordinary sixth floor: there is no climax. The agreed climax is a boss board unlike any other: one of its mines is the **boss mine**, which counts as **2** in the numbers around it. The player must work around a mine they can't see but can read in the numbers. Once every safe tile is open, they must name it with a single **boss mark**.

The board's floor 6 is already the classic expert size, 30 by 16 with 108 mines, so the boss can't just be bigger: it has to be different in kind. Every room is checked by the solver and tuned with the simulator, so the boss board's rules come first, together with a solver that understands them. The room, the run and the app build on this card.

## What Changes

- **Boss boards in core.** A board can be created as a boss board (ordinary boards stay the default, and every existing seed and replay is unchanged):
  - **The boss mine.** Mines are placed by the first reveal exactly as on an ordinary board with the same seed. One of them is then drawn as the boss mine, from the mines that can be told apart once the board is cleared (below).
  - **Heavy numbers.** The boss mine counts as 2 in its neighbours' numbers, so a number can be 9. It still counts as one mine in the board's mine count.
  - **Revealing the boss mine** loses the board, even on a board that survives mine hits. Ordinary mines behave as they do on any board.
  - **The mark.** When the last safe tile is revealed, the board isn't won yet: it **waits for the mark**. In that state, a new action, `MarkBoss(pos)` on a covered tile, ends the board: won if the tile is the boss mine, lost otherwise. Every other action is refused while it waits, and `MarkBoss` is refused at any other time.
  - **Findable bosses.** Once every safe tile is open, a mine's revealed neighbours are known. The boss is drawn only from mines with at least one safe neighbour, and with a set of safe neighbours that no other mine has. Then the numbers always point to exactly one mine at the end. If no mine qualifies, which needs a board too small or too crowded for the boss room, the boss is drawn from every mine, and the board says so.
  - **What the view shows:** that the board is a boss board, and the waiting state. After the board ends, the boss mine's position is shown too.

- **The solver reads boss boards.** A layout of a boss board is its mines plus which of them is the boss, and every consistent one counts equally.
  - **The method.** The solver supposes the boss is on each candidate tile in turn. Under each supposition, the numbers next to it drop by 2 and the rest is an ordinary board, which the existing analysis solves. The cases are then added up.
  - **Grouping the cases.** Tiles touching the same numbers are interchangeable candidates, so one case covers each group, and one covers every tile away from the numbers.
  - **Boss chances.** For each covered tile the analysis gives a chance of being the boss, alongside its chance of a mine, and proves the boss when only one tile can be it.
  - **Recommendations and hints.** While the board waits for the mark, the recommendation is to mark the proven boss. Until then, recommendations and hints work as on any board, now counting the boss. No hint is given while the board waits.
  - **Time limit.** The whole analysis stays within the existing search budget, and reports "not exact" when it runs out, as today.

- **The simulator plays boss boards.** `run` and `play` accept `--boss`.
  - Every agent marks the tile the solver proves to be the boss when its board waits for the mark.
  - Replays record that a board is a boss board, and older replays still read.
  - `--boss` with `--no-guess` is refused.
  - The batch report adds boss deaths: boards lost by revealing the boss mine, and lost marks.

- **Timing first.** A spike task times the boss analysis on boss-sized boards before the rest is built on it. The plan changes if it's too slow for the simulator.

Not in this card:
- the boss room, its board size, and what winning it means (boss-room);
- drawing the boss board in the app (boss-view);
- marking the boss early for a bonus (parked).

## Capabilities

### New Capabilities

- `boss-board`: the boss mine, heavy numbers, the waiting state and the mark, findable bosses, and what the view shows of them.

### Modified Capabilities

- `board`: Adjacency numbers, Winning, and the Action and event interface defer to `boss-board` on boss boards.
- `solver`: Consistent layouts include the boss; boss chances and proofs; the Recommended move while waiting for the mark.
- `hints`: no hint while a boss board waits for the mark.
- `sim`: `--boss` for `run` and `play`, the agents' marks, replays of boss boards, and boss lines in the batch report.

## Impact

- **Crates:**
  - `mineswept-core`: the boss-board constructor, the boss mine, the waiting status, the `MarkBoss` action, new events and rejections, and boss fields in the view and the game-over details.
  - `mineswept-solver`: the boss analysis, boss chances, recommendations and hints.
  - `mineswept-sim`: `--boss`.
- **No change** to `mineswept-run`, `mineswept-meta` or the app beyond what new enum variants require to compile. `BoardStatus` and `Action` gain variants, so exhaustive matches in run, sim and app need an arm. Nothing in them creates a boss board yet.
- **Compatibility:** ordinary boards are unchanged, bit for bit, so seeds, pins and replays all hold. The replay format gains an optional boss line and keeps its version.
