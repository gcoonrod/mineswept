# Mineswept

A roguelite with meta-progression built on minesweeper, written in Rust with Bevy.

Descend a branching dungeon whose map is itself a fogged minesweeper board. Clear
board rooms, visit shops, meet NPCs, collect relics, and carry progress between runs.

## Status

v0.6 (meta-progression): runs on desktop and in the browser, descending six
floors of a fogged dungeon map, with health, elite rooms, and danger numbers
and scouted rooms to read the way ahead. Rooms pay gold to spend in shops on
healing, hint charges and relics, lasting effects that elite rooms also
offer. Each middle floor has an encounter room: a rest, a treasure, a
one-off event offering a trade, or a small puzzle with one safe tile to
find. A profile, saved on desktop and in the browser, carries progress
between runs: runs earn milestones that unlock relics, events and the Scout
and Hoarder loadouts, and wins open a five-level difficulty ladder, all
chosen on a profile screen before each run. A minesweeper solver gives hints
and checks every puzzle, and a headless simulator plays seeded boards and
whole runs; the floors, the economy, the encounters and the ladder are tuned
with it. The
roadmap is in [`openspec/config.yaml`](openspec/config.yaml); planned work lives
in [`openspec/changes/`](openspec/changes/) and finished work in
[`openspec/specs/`](openspec/specs/).

## Workspace layout

```
Cargo.toml          workspace manifest: shared version, edition, lints, web profile
rust-toolchain.toml pinned toolchain (Rust 1.100.1), with the wasm target
.cargo/config.toml  the `cargo dev` alias
.github/workflows/  CI (runs scripts/ci.sh)
crates/
  core/             mineswept-core: board, rules, seeded RNG
  app/              mineswept-app: the game, rendered with Bevy
  solver/           mineswept-solver: proofs and mine chances from a player's view
  run/              mineswept-run: a seeded run across a fogged dungeon map, with health
  meta/             mineswept-meta: the player profile kept across runs, its milestones and unlocks, and its save format
  sim/              mineswept-sim: headless play of boards and runs by agents, statistics, replays
scripts/
  build-web.sh      browser build into target/web/
  ci.sh             every check CI runs
```

**Engine-free rule:** game rules live in crates that never depend on a game
engine (`core`, `solver`, `run`, `meta` and `sim`). Only the frontend crate (`app`)
depends on Bevy. Frontends drive the rules with actions and render the events
they return.

Build and test with `cargo test --workspace`. A clean build of `app` takes
about two minutes; incremental builds take about a second. On Linux and macOS,
`--features dynamic_linking` speeds up incremental builds a little more.

## Playing

```
cargo run -p mineswept-app            # add --release for a faster game
```

The game opens, in a 1280x800 window, on the profile screen. There you choose
the next run's loadout and [ladder level](#ladder) from those your
[profile](#profile) has unlocked; locked ones are greyed, saying what opens
them. Start (or Enter) begins a run (see [Runs](#runs)) with a random seed.
The screen also shows your records and every milestone, earned or not, with
what it unlocks, and a note if your profile can't be saved. Every run comes
back to it, and it keeps your last choice while the game runs.

A run starts in the first room's 9x9 board with 3 health. Each mine
you reveal costs 1 health and is drawn as detonated, and the board goes on.
Clearing a room earns 18 gold, an elite included. The HUD shows the floor, your health, your gold, the
board's counters, your hint charges and the run's seed, and says when a room
is an elite.

Once a room's board is cleared, the map is shown: one row per floor, with
floor 1 at the bottom. Rooms you haven't entered are fogged. Rooms you've
entered show their danger number, the count of elite rooms around them;
elites are red-violet, shops teal, rests violet, treasures amber, events
brick red, puzzles olive green, and the current room has a gold frame. Each room you
enter also scouts one room beside it: that room stays fogged but shows its
danger number in grey, so you can tell which rooms ahead are risky. Click one of
the highlighted rooms above yours to enter it. At 0 health, the run is lost.

Above floor 6 sits the boss room, crimson and marked `B` from the start,
reached from any room on floor 6. Its 16x16 board hides 40 mines, one of
them the boss: it counts 2 in the numbers, so they go up to 9. Ordinary
mines there cost health as anywhere, but revealing the boss loses the run
outright, whatever health is left. Once every safe tile is open, the HUD
asks for the boss: click (either button) the covered tile you think hides
it. The right tile wins the run; any other loses it. Hints are refused while
the board waits for the mark.

Floors 2 to 5 each have a shop, marked `$` on the map once it is within two
floors above, and two columns either side of, a room you've entered. A shop
room has an ordinary board; once you clear it, the shop opens beside the map:

| Item | Price | Stock |
|---|---|---|
| Hint charge | 15 gold | 2 |
| Full healing: back to your maximum health | 20 gold | 1 |
| A relic, in half of shops | 30 gold | 1 |

Click an item to buy it. Items you can't buy (sold out, too dear, or healing
at full health) are greyed. The shop closes when you enter the next room.

Floors 2 to 5 also each have an encounter room, a room without a board. Its
kind stays hidden until you enter it, and entering it clears it at once: the
map stays up, with the encounter's options in a panel beside it. Click an
option to take it, or click the next room to leave it behind.

| Encounter | Option |
|---|---|
| Rest | Rest: heal 2 health, up to your maximum (greyed at full health) |
| Treasure | Open: gain 30 gold |

About half of encounter rooms are instead one-off events: someone or
something offering a trade. Each event appears at most once in a run.

| Event | Option | Cost | Gain |
|---|---|---|---|
| Shrine | Offer blood | 1 health | a relic, named in the panel |
| Sapper | Buy lessons | 20 gold | 2 hint charges |
| | Sell notes | 1 hint charge | 20 gold |
| Prospector | Dig them out | 1 health | 45 gold |
| Herbalist | Buy a remedy | 15 gold | 2 health |
| | Trade a hint | 1 hint charge | 1 health |
| Tinker | Buy a trinket | 30 gold | a relic, named in the panel |
| Idol | Pry out its eyes | 1 health | 2 hint charges |

Options you can't take are greyed: too little gold, no hint charge, healing
at full health, no relic left to gain, or a health cost when you have no
more to spare, since an event never takes your last health. Encounter rooms
earn no room gold; what they offer is their reward.

About a fifth of encounter rooms are puzzles instead: a small board, 6 × 6
with 8 mines, already solved except for three safe tiles and every mine. The
numbers and the mine count prove at least one of the covered tiles safe.
The HUD names the reward: 40 gold, 2 hint charges, or a named relic. Reveal
one covered tile to answer. A safe tile solves the puzzle and pays its
reward; a mine fails it, which costs nothing, not even health. You can flag
tiles first, but chords and hints are refused. Answer before moving on: then,
as after any board, the map comes back.

Relics are lasting effects, each owned at most once and listed in the HUD.
Clearing an elite room offers three you don't own:
click one in the "Pick a relic" panel beside the map to take it, or enter
the next room to take none. Half of all shops, on any floor, stock a relic.

| Relic | Effect |
|---|---|
| Heart | +1 maximum and current health |
| Purse | +5 gold for each room cleared |
| Satchel | +2 hint charges when taken |
| Charm | The first mine you reveal on each board costs no health |
| Spyglass | Each room you enter scouts the rooms on both sides |
| Compass | Shops show on the map from three floors away instead of two |
| Lantern | After a board's first reveal, one more safe tile opens, one with no mines around it when there is one |
| Detector | After a board's first reveal, one hidden mine is flagged |

Boards and the map are shown at full size when they fit; when the window is
too small, the view zooms out just enough to show all of it below the HUD.
The web build fills the browser page in the same way.

| Input | Action |
|---|---|
| Left click | Reveal a hidden tile; on a revealed number, chord |
| Right click | Flag or unflag a hidden tile |
| Middle click | Chord: reveal around a number whose flags are all placed |
| R | Leave the run for the profile screen, at any time (a single board restarts at once) |
| Enter | On the profile screen: start the run |
| H | Hint: frame one tile and describe it in the HUD, until your next action. In a run, spends a hint charge |

A hint is the first of these that exists, from the solver's analysis of what
you can see:

| Hint | Frame | HUD |
|---|---|---|
| A hidden tile proven safe | green | `hint: safe` |
| A flagged tile proven safe: the flag is wrong | magenta | `hint: wrong flag` |
| Nothing proven: the hidden, unflagged tile least likely to be a mine | amber | `hint: guess, 12% mine` |

A new board's hint is its centre, since the first reveal is always safe. A
run starts with 2 hint charges, and each new hint spends one: pressing H again
before your next action shows the same hint for free. With no charges left,
the HUD says "no hints left". On single boards (`MINESWEPT_BOARD`), hints are
free and the HUD counts those used.

## Developer tools

`cargo dev` runs the game with the `dev` feature, which adds the tools below.
Player builds (without the feature) contain none of them and ignore these
variables.

| Variable | Effect |
|---|---|
| `MINESWEPT_SEED=N` | Seed of the first run (or single board) |
| `MINESWEPT_BOARD=W,H,M` | Play single boards, W by H with M mines, instead of runs; invalid values warn and keep runs |
| `MINESWEPT_LOADOUT=standard\|scout\|hoarder` | Every run, restarts included, starts at once with this [loadout](#runs) and every relic and event; an unknown value warns and keeps `standard` |
| `MINESWEPT_LEVEL=0..5` | Every run, restarts included, starts at once at this [ladder level](#ladder); anything else warns and keeps level 0 |
| `MINESWEPT_PROFILE=PATH` | Read and save the [profile](#saving-the-profile) at PATH instead of yours |
| `MINESWEPT_PRESENT=vsync\|novsync\|fifo\|immediate\|mailbox` | How frames are presented (default `vsync`) |
| `MINESWEPT_FPS_CAP=N` | Frame-rate cap when vsync is off (default 120) |
| `MINESWEPT_NO_GUESS=1` | With `MINESWEPT_BOARD` only: every board is swapped, at the first reveal, for one that can be won without guessing (see [No-guess boards](#no-guess-boards)); the HUD then shows its seed. Runs warn and ignore it |
| `MINESWEPT_DIAG=1` | Logs fps and frame time, focus changes, click-to-screen latency |
| `MINESWEPT_SCRIPT="..."` | Runs the steps below, then exits (exit code 1 on a bad step) |

`MINESWEPT_LOADOUT`, `MINESWEPT_LEVEL` and `MINESWEPT_SCRIPT` skip the
profile screen: every run, R included, starts at once with the overrides'
setup, and none is recorded in the profile (a run at a level the profile
hasn't opened would make it unreadable). A scripted run without
`MINESWEPT_PROFILE` plays a fresh profile that is never saved, so scripts
never touch yours. `menu` opens the screen from a script; a run started
there with `start` is recorded like a player's.

Script steps are separated by spaces and each runs once animation is idle
(including the pause on a cleared room before the map):

| Step | Effect |
|---|---|
| `rX,Y` `fX,Y` `cX,Y` | Send a reveal, flag toggle or chord on tile (X,Y) directly |
| `LX,Y` `RX,Y` `MX,Y` | Click tile (X,Y) with the left, right or middle button, through normal pointer handling |
| `key:r` `key:h` | Press the restart or hint key |
| `menu` | Leave the run for the profile screen, as R does, even when an override skips it |
| `loadout:NAME` `level:N` | Click that loadout (any case) or ladder level on the profile screen, through normal pointer handling. A locked one is refused and the refusal logged |
| `start` | Click Start on the profile screen |
| `solve` | Play the solver's moves until the current board is won or the game is over, marking the boss on a boss board; nothing in a room without a board; in a puzzle, one proven safe reveal, its answer |
| `enter:C` | Enter the room in column C (0 to 4) on the next floor directly |
| `pick:C` | Click that room on the map screen, through normal pointer handling |
| `buy:hint` `buy:heal` `buy:relic` | Click that item in the open shop's panel, through normal pointer handling. With no such row, the refusal is logged |
| `take:NAME` | Click the relic NAME (any case, e.g. `take:heart`) in the open offer panel. With no such row, the refusal is logged |
| `choose:N` | Click option N (from 1) in the open encounter panel. With no such row, the refusal is logged |
| `dump` | Log the tiles as drawn: `#` hidden, `F` flag, `.` empty, digits, `*` mine, `X` wrong flag, then in a puzzle its goal and reward or its outcome (`puzzle:`). On the map screen, log the map, top floor first, after the boss room's line (`BB`, or `B?` once reachable): `##` fogged, `??` reachable, `o3` / `e1` / `S3` / `r1` / `t0` / `v2` / `p1` an entered ordinary / elite / shop / rest / treasure / event / puzzle room and its danger number, `s2` a scouted room's number, `$$` a known shop (`$?` reachable, `$2` scouted), then the current room, the open shop's stock and relic, the open relic offer (`offer:`), the open encounter (`encounter:`) with one line per option, its cost and gain and whether it can be chosen, and the relics owned (`relics:`). On the profile screen, log the loadouts and levels (`*` chosen, `(locked)`), what the chosen level adds, the records, the milestones (`[x]` earned) and any note about saving |
| `hud` | Log the HUD and banner text |
| `state` | Log `Profile` (the profile screen), `Playing` (a board), `Map` or `GameOver` |
| `shot:PATH` | Save a screenshot to PATH and wait until it is written |

For example:

```
MINESWEPT_SEED=42 MINESWEPT_SCRIPT="L4,4 dump R0,0 hud state" cargo dev
MINESWEPT_SEED=7 MINESWEPT_SCRIPT="solve dump pick:2 hud" cargo dev
MINESWEPT_PROFILE=/tmp/p.txt MINESWEPT_SCRIPT="menu dump loadout:scout start hud" cargo dev
```

Scripted runs need a GPU and a window. Over Screen Sharing, vsync follows the
screen-sharing frame rate (about 30 fps); use `MINESWEPT_PRESENT=novsync` there.

## Simulation

`mineswept-sim` plays boards without a window. Agents see only what a player
sees and choose one action at a time; every game is reproducible from its board
size, seed and agent.

```
cargo run --release -p mineswept-sim -- run --games 10000
cargo run --release -p mineswept-sim -- run --agent solver --board 30,16,99
cargo run --release -p mineswept-sim -- run --agent random --board 16,16,40 --seed 7
cargo run --release -p mineswept-sim -- run --agent solver --board 30,16,99 --no-guess
cargo run --release -p mineswept-sim -- play --seed 13804888775535289832 --out lost.replay
cargo run --release -p mineswept-sim -- replay lost.replay
```

| Command | Does |
|---|---|
| `run [--agent A] [--board W,H,M] [--games N] [--seed S] [--no-guess\|--boss]` | plays N games (default 1000) whose seeds are drawn from base seed S (default 0), and prints statistics |
| `play [--agent A] [--board W,H,M] --seed S [--out FILE] [--no-guess\|--boss]` | plays the game with seed S and writes its replay to FILE, or to stdout |
| `replay FILE` | plays a replay again and checks it ends as recorded |
| `runs [--agent A] [--path P] [--runs N] [--seed S] [--hints] [--skip-buy hint,heal,relic] [--buy-first hint\|heal\|relic] [--profile FILE] [--loadout L] [--relics R,...] [--events E,...] [--level N]` | plays N whole runs (default 1000) from base seed S (default 0), and prints run statistics: see [Simulated runs](#simulated-runs) |
| `progress [--agent A] [--path P] [--runs N] [--seed S]` | plays N runs (default 200) from base seed S (default 0) with one new profile, each from the content unlocked so far, and prints the run that earned each milestone: see [Progress](#progress) |

`--no-guess` plays each game on a [no-guess board](#no-guess-boards) searched
from the game's seed, and the report adds how many were found and the attempts
per board. `--boss` plays each game on a [boss board](#boss-boards), and can't
be combined with `--no-guess`.

Boards are `W,H,M` as for `MINESWEPT_BOARD`, default `9,9,10`. Invalid arguments
exit with status 2 and a usage summary; a replay that doesn't match, or can't be
read, exits with status 1.

**Agents:**
- `solver`: plays every tile the solver (`crates/solver`) proves safe, and
  when nothing is proven, uncovers the tile least likely to hold a mine. Never
  flags.
- `rules` (default): plays whatever a single number proves (all its hidden
  neighbours are mines, or all are safe), and guesses at random only when
  nothing is proven. A baseline for the solver to beat. It reads every mine
  as counting 1, so on a boss board it can deduce wrongly beside the boss.
- `fallible`: plays tiles the solver proves safe, and when nothing is
  proven, reveals a random hidden tile next to a number, as a player who
  deduces well but guesses blind. Between `rules` and `solver`, and the
  reference player for tuning the economy (see [Simulated runs](#simulated-runs)).
- `random`: reveals a random covered tile every turn. The floor.

Measured win rates (release build, base seed 0; 10,000 games, or 1,000 on
30,16,99):

| Board | `solver` | `rules` |
|---|---|---|
| 9,9,10 | 95.8% (95% CI 95.4% to 96.2%), 0.1 guesses per game | 80.3% (79.5% to 81.1%), 0.8 guesses |
| 16,16,40 | 86.3% (85.6% to 87.0%), 0.5 guesses | 48.6% (47.6% to 49.6%), 2.0 guesses |
| 30,16,99 | 51.0% (47.9% to 54.1%), 2.6 guesses | 2.2% (1.5% to 3.3%), 4.2 guesses |

Each action is marked deduced or guessed; a board's first reveal is always safe,
so it never counts as a guess. A game that plays a refused action, or reaches
four actions per tile, ends as abandoned.

`run` reports wins, losses and abandoned games, the win rate with a 95% Wilson
confidence interval, actions and guesses per game, the share of safe tiles
uncovered when a game was lost, and the seeds of the first five losses (pass one
to `play --seed` to look at it):

```
agent rules, board 9,9,10, 10000 games, base seed 0
won          8029  80.3%  (95% CI 79.5% to 81.1%)
lost         1971
abandoned       0
actions per game      25.3
guesses per game       0.8
uncovered at loss    70.0%
first losses (game seeds): 13804888775535289832, 4211859015901796865, ...
```

**Replays** are plain text, one line per item:

```
mineswept-replay 1
board 9,9,10
seed 13804888775535289832
agent rules
reveal 1,8
flag 8,0
...
result lost
```

The version line comes first, then `board`, `seed`, a `boss` line for a boss
board, and `agent`, then one action per line (`reveal X,Y`, `flag X,Y` toggles
a flag, `chord X,Y`, `mark X,Y` the boss mark), then `result` (`won`, `lost` or
`abandoned`). A replay without the `boss` line, such as one recorded before boss
boards existed, is an ordinary board. Blank lines and `#` comments are ignored, so a
replay can be annotated by hand. Errors name the line at fault. A replay of a
no-guess game records the board's actual seed, with a comment naming the base
seed it was found from.

### No-guess boards

A board is no-guess when, from its first reveal, it can be won by uncovering
only tiles the solver proves safe. Where mines go depends on the seed and the
first tile revealed, so the generator (`mineswept_solver::find_no_guess`) takes
a base seed and a first tile, and tries seeds in a fixed order: the base seed
itself, then a sequence drawn from it, up to 1,000. The result is an ordinary
seed, so a no-guess board plays and replays like any other.

Measured in a release build, from 1,000 base seeds with a central first reveal:

| Board | Attempts, mean / largest | Time per board, mean / largest |
|---|---|---|
| 9,9,10 | 1.10 / 4 | 0.05 ms / 0.2 ms |
| 16,16,40 | 1.44 / 6 | 0.37 ms / 1.6 ms |
| 30,16,99 | 6.44 / 40 | 7.68 ms / 53.0 ms |

The `solver` agent wins every no-guess board, without a guess. In the game,
with single boards (`MINESWEPT_BOARD`), `MINESWEPT_NO_GUESS=1` swaps each
board at the player's first reveal, keeping any flags already placed. Player
builds include the solver only for hints.

### Boss boards

A boss board has one **boss mine** among its mines, and it **counts 2** in the
numbers around it: a 3 beside the boss and one other mine. Revealing the boss
always loses, even where other mines only cost health. Once every safe tile is
uncovered the board isn't won yet: it **waits for the boss mark**, one tile
marked as the boss. The right tile wins, any other loses.

The boss is drawn after the mines, from a stream of its own (the board's seed
mixed with a fixed salt), so a boss board has the same mines as the ordinary
board of its seed. It is drawn among the **findable** mines, those whose
uncovered neighbours differ from every other mine's, so the numbers can always
tell it apart once the board is cleared. On a board too crowded for any to be
findable it is drawn among all the mines; the board reports it
(`boss_findable`), and the simulator counts it.

The solver counts every layout of the mines and the boss consistent with the
view: mine chances as before, and each covered tile's chance of being the boss.
Once a board waits for the mark, its recommendation is the mark, and the
simulator's game loop plays it whatever the agent. Measured in a release build,
1,000 games each from base seed 0, against the same seeds without a boss:

| Agent | Board | Boss boards | Ordinary | Lost on the boss | Wrong marks | Not findable |
|---|---|---|---|---|---|---|
| `solver` | 16,16,40 | 84.9% (82.5% to 87.0%) | 85.5% | 2 | 0 | 0 |
| `fallible` | 16,16,40 | 74.2% (71.4% to 76.8%) | 74.7% | 9 | 0 | 0 |
| `solver` | 30,16,99 | 50.2% (47.1% to 53.3%) | 51.0% | 3 | 0 | 0 |
| `fallible` | 30,16,99 | 12.7% (10.8% to 14.9%) | 15.6% | 5 | 0 | 0 |

A boss batch's report adds three lines: games lost on the boss, wrong marks,
and bosses not findable. Boss boards aren't in the game yet: a boss room ends
the first act in a later release.

### Simulated runs

`runs` plays whole [runs](#runs): the agent plays each room's board, and a path
policy chooses the next room once a room is cleared. A run is reproducible from
its seed, agent and path policy; a refused action, or a room reaching four
actions per tile, abandons it.

```
cargo run --release -p mineswept-sim -- runs --runs 2000
cargo run --release -p mineswept-sim -- runs --agent rules --path random --runs 2000
cargo run --release -p mineswept-sim -- runs --agent rules --hints --runs 2000
```

With `--hints`, the agent spends a hint charge instead of each guess while any
are left, and plays the hint. Offered relics, the agent takes the first in
the order Heart, Charm, Lantern, Detector, Spyglass, Compass, Purse, Satchel.
In an open shop it buys, with `--hints`, hint charges while it can afford
them, then healing when hurt, then the relic. In an encounter room it takes the
first option it can, but pays health only at full health: so it rests when
hurt, always opens treasure, and, for example, sells a Sapper its notes when
it can't afford lessons. Then it moves on. A puzzle it plays like any
board, without hints; its first reveal is the answer, which the `solver`
always gets right. Puzzle moves count as neither guesses nor mine hits.
`--buy-first` names an
item it buys before any other whenever it can. `--skip-buy` names items it
never buys, to measure what each purchase is worth. `--profile FILE` records
every run in a new [profile](#profile), summarised from the batch's setup,
and writes it to FILE after the batch; the statistics printed are the same. `--loadout standard|scout|hoarder`,
`--relics` and `--events` (comma-separated names, such as
`heart,purse,satchel,charm` and `herbalist,prospector,tinker`) set every
run's [setup](#runs), and `--level N` (0 to 5) the [ladder level](#ladder);
the header names any part that isn't the default, and an unknown name or a
level above 5 exits with status 2. `--profile` needs level 0, since a new
profile hasn't opened the others.

**Path policies:**
- `cautious` (default): takes the reachable room least likely to be an elite,
  from the danger numbers and shops seen (`mineswept_run::elite_chances`,
  exact for the map generator's rules). A known shop is never an elite. Ties go to the room nearest the middle column, then
  to the lower column.
- `random`: picks any reachable room.

The agent defaults to `solver` for runs. The report gives wins with a 95%
interval, losses and abandoned runs, how many runs ended on each floor, health
left after a win, mines hit, elites entered, guesses, hints used, gold
earned and spent, hint charges, healing and relics bought and relics gained
per run, floors cleared per run, shop visits per run, the share of visits with
a purchase and the share that left wanting (an item it wanted and couldn't
afford), encounter rooms entered, rests taken, treasure gold, events
entered and event options chosen, and puzzles entered and solved per run,
and the seeds
of the first five lost runs. A run seed is not a `--seed` for `runs`, which is
a base seed that run seeds are drawn from: `play_run(seed, agent, path, options)`
(with the `RunOptions` of `--hints`, `--skip-buy`, `--buy-first` and the setup) replays that run exactly, and `MINESWEPT_SEED=<seed> cargo dev` opens the
same map and boards in the game:

```
agent solver, path cautious, 2000 runs, base seed 0
won           989  49.5%  (95% CI 47.3% to 51.6%)
lost         1011
abandoned       0
ended on floor         1     2     3     4     5     6     7
runs                   0     8    64   188   251   466    34
boss reached 1023: beaten 989, lost on the boss 2, wrong marks 0, lost to health 32
health left after a win   2.13
mines hit per run         2.83
elites entered per run    0.39
guesses per run          14.19
hints used per run        0.00
gold earned per run        77.9
gold spent per run         29.6
charges bought per run    0.00
healing bought per run    0.55
relics gained per run     0.86
relics bought per run     0.62
floors cleared per run    5.58
shop visits per run       1.49
visits with a purchase   66.5%
visits left wanting      10.3%
encounters per run        0.80
rests taken per run       0.02
treasure gold per run       4.8
events per run            0.31
event choices per run     0.23
puzzles per run           0.16
puzzles solved per run    0.16
first losses (run seeds): 4211859015901796865, ...
```

Measured over 2,000 runs from base seed 0, in a release build (about 10 s for
the `solver`, under 1 s for `rules`):

| Agent, path | Won | Ended on floors 1 to 4 | Floors cleared per run | Elites entered per run | Encounters per run | Events per run | Puzzles per run | Healing bought per run | Relics gained per run |
|---|---|---|---|---|---|---|---|---|---|
| `solver`, `cautious` | 49.5% (47.3% to 51.6%) | 13.0% | 5.58 | 0.39 | 0.80 | 0.31 | 0.16 | 0.55 | 0.86 |
| `solver`, `cautious`, `--hints` | 40.9% (38.8% to 43.1%) | 14.8% | 5.34 | 0.39 | 0.79 | 0.31 | 0.16 | 0.23 | 0.28 |
| `solver`, `random` | 23.4% (21.5% to 25.3%) | 35.5% | 4.38 | 1.16 | 0.70 | 0.27 | 0.15 | 0.28 | 0.93 |
| `fallible`, `cautious` | 0.9% (0.6% to 1.4%) | 71.3% | 2.76 | 0.20 | 0.55 | 0.22 | 0.12 | 0.20 | 0.38 |
| `fallible`, `cautious`, `--hints` | 7.4% (6.4% to 8.7%) | 43.3% | 3.76 | 0.29 | 0.68 | 0.27 | 0.14 | 0.10 | 0.16 |
| `fallible`, `random`, `--hints` | 2.0% (1.5% to 2.7%) | 70.8% | 2.79 | 0.81 | 0.53 | 0.21 | 0.11 | 0.06 | 0.23 |
| `rules`, `random` | 0.0% (0.0% to 0.2%) | 87.7% | 2.18 | 0.64 | 0.43 | 0.17 | 0.08 | 0.17 | 0.18 |
| `rules`, `cautious` | 0.0% (0.0% to 0.2%) | 76.5% | 2.68 | 0.19 | 0.54 | 0.21 | 0.11 | 0.43 | 0.24 |
| `rules`, `cautious`, `--hints` | 0.0% (0.0% to 0.2%) | 71.5% | 2.86 | 0.21 | 0.58 | 0.23 | 0.12 | 0.10 | 0.10 |

A hint's guess is the tile least likely to hold a mine, which is the one the
`solver` picks anyway, so hints never help it. With `--hints` it spends its
gold on charges it doesn't need instead of healing and relics: it wins less.
The `fallible` agent guesses blind, so hints help it most: from 2.76 to 3.76
floors cleared per run.

Encounter rooms replace boards: a run enters 0.4 to 0.8 of them, and so
plays fewer boards. That raised the `solver`'s cautious win rate from 52.3%
to 57.5%, and one or two more mines on each of floors 2 to 6 brought it back
inside the target. Events then moved it from 52.8% to 50.5%, still inside
the target: half as many encounters are treasures now, and the simulated
player pays health for an event's offer whenever it is at full health.
Puzzles moved it to 51.1%: the `solver` solves every one, so for it a puzzle
is a free reward, but only about one run in six meets one.

The [boss room](#runs) moved it to 49.5%. Of the 1,023 runs that reach it,
989 (96.7%) beat the boss: 32 run out of health on its board, 2 reveal the
boss, and none marks the wrong tile: the `solver` marks the likeliest tile,
and once every safe tile is open the numbers almost always pin the boss
down. The report's `boss reached` line
counts those endings, and floor 7 in `ended on floor` is the boss room.

The `random` agent loses every run on floor 1. Reading the map pays:
[scouted](#runs) danger numbers and known shops let cautious paths enter
about a third as many elites as random ones, which is worth 26 points of
wins to the `solver`. Elites earn no more gold than other rooms and have
half again as many mines, so their relic offers don't make them worth
seeking out.

**Economy.** The `economy` test measures what each shop item is worth to
the `fallible` agent on cautious paths with hints, on forced buys: runs that
buy the item first whenever they can (`--buy-first`) against runs that never
buy it (`--skip-buy`). Healing and the relic are measured with hint charges
skipped in both sets, so their gold isn't taken from charges. The gain in
floors cleared per run, divided by the item's purchases per run when bought
first, must be at least 0.05 floors per purchase for hint charges and the
relic, and 0.04 for healing, on each of base seeds 0, 1 and 2. Hint charges
gain about 0.11 to 0.12, the relic 0.08 to 0.10 and healing about 0.06.

The agent normally buys hint charges first, so it buys a relic in only about
one run in 25. Measuring "buy everything" against "skip the item" then rests
on a few dozen runs, with an error of about ±0.15 floors per purchase: the
relic read anywhere from 0.00 to 0.10 on the same game. Forced buys measure
every item on hundreds of purchases. They also showed that healing +1 was
worth only about 0.04 floors, with or without encounters, so healing now
restores full health. Every shop visit buys something, and about 65% leave
wanting something they couldn't afford. Shop relics come as often on every floor: when they came mostly on
floors 4 and 5, too few floors were left for them to pay off.

`cargo test --release -p mineswept-sim -- --ignored` checks the tuning
target (`difficulty`): the `solver` with cautious paths wins 45% to 55% of
these runs and beats the boss in at least 80% of the runs that reach it,
never marking the wrong tile, and the `rules` agent with random paths ends more than half of
them on floors 1 to 4. It also checks that cautious paths enter at most three
quarters as many elites as random ones (`scouting_pays`), and the economy
targets above, with the `solver`'s cautious paths winning at least 20 points
more than random ones (`economy`). The `economy` targets must hold on base
seeds 0, 1 and 2, each on its own. Last, Scout and Hoarder each win within 5 points of
Standard (`loadouts_balanced`, see [Runs](#runs)).


### Progress

`progress` plays one new [profile](#profile) through a sequence of runs. Each
run uses the profile's Standard setup as it stands after the runs before it,
so the pools grow as milestones unlock content, and each run is recorded
before the next. It prints the run, counted from 1, that earned each
milestone, then the wins and the final pools.

```
cargo run --release -p mineswept-sim -- progress
cargo run --release -p mineswept-sim -- progress --agent fallible
```

From base seed 0 with cautious paths and no hints:

| Milestone | `solver` | `fallible` |
|---|---|---|
| Floor 3 | run 1 | run 1 |
| Floor 5 | run 1 | run 4 |
| Two elites | run 28 | not earned |
| Three puzzles | run 15 | run 25 |
| Three relics | run 115 | not earned |
| Hoard | run 21 | run 21 |
| Win | run 1 | not earned |

The target, checked by the ignored release test `progression`, is that the
`solver` earns every milestone within 200 runs. Three relics comes last:
the cautious solver avoids elites, which offer relics, and buys few. The
`fallible` agent never wins without hints, so it earns four in 200 runs.

## Runs

`mineswept-run` holds a run: a seeded descent through a dungeon map, one
room per floor, played as one game. The game plays runs (see
[Playing](#playing)).

```
boss          B            B  the boss room, above the middle of floor 6
floor 6   ? ? ? ? ?
floor 5   ? ? ? ? ?        ?  fogged room
floor 4   ? $ ? ? ?        1  entered room: its danger number
floor 3   ? ? ? $ ?       ~1  scouted room: its danger number, kind hidden
floor 2   ? ? ? @$0        $  known shop ($0: scouted, with its number)
floor 1   ? ? 1~1 ?        @  current room; next: floor 3, one of the
                              3 rooms above it
```

(Seed 0 after two rooms; the current room's own number is 2. The `$0`, a
scouted shop, proves the rooms straight above and above-right safe. The `~1`
on floor 1 puts exactly one elite beside the current room on floor 2, so its
2 needs one more: the room above-left is an elite. The shop straight above is
safe in any case: shops are never elites.)

| Floor | Board | Mines | Elite mines |
|---|---|---|---|
| 1 | 9x9 | 10 | (no elites) |
| 2 | 9x9 | 14 | 21 |
| 3 | 12x12 | 28 | 42 |
| 4 | 16x16 | 51 | 76 |
| 5 | 16x16 | 57 | 85 |
| 6 | 30x16 | 108 | 162 |
| 7 (boss) | 16x16 | 40, one the boss | (no elites) |

- **Map:** a grid 5 rooms wide, with one row per floor. The run starts in the
  middle room of floor 1. Once a room's board is won, the player moves on to
  a room touching it on the next floor: diagonally left, straight ahead or
  diagonally right. Every room on floor 6 leads to the boss room, floor 7,
  above the middle column, alone on its floor: it has no danger number, is
  never an elite and earns no gold. Its board is a boss board
  (`Board::with_boss`, see [Boss boards](#boss-boards)), the same at every
  ladder level. Marking the boss wins the run; revealing it, or marking
  another tile, loses it with health left, and that reveal costs no health
  nor uses Charm. Detector never flags the boss.
- **Encounters:** floors 2 to 5 each have one encounter room, in a column
  with neither an elite nor the shop, chosen uniformly among those: a rest, a
  treasure, an event or a puzzle, with weights 1, 1, 2 and 1. Except for a
  puzzle, it has no board: entering it clears it and
  opens its options (`RunEvent::EncounterOpened`), and `RunAction::Choose`
  takes one, at most one per encounter. Board actions and hints are refused
  there. Entering the next room leaves the encounter behind. Rest heals 2
  (`encounters::REST_HEAL`), refused at full health; treasure gives 30 gold
  (`encounters::TREASURE_GOLD`). Every option is a cost (nothing, gold,
  health or a hint charge) and a gain (gold, healing, hint charges or a
  relic), refused when the run can't pay, the health cost would take the
  last health (`RunRejection::TooHurt`), or the gain would be empty
  (`FullHealth`, `NoRelicLeft`). Events (`encounters::Event`) are listed in
  [Playing](#playing), with each cost and gain a named tuning constant. A
  relic gain is drawn among the relics not owned when the event opens
  (`RunView::encounter_relic`). After the encounter draws, the map shuffles
  the six events once and gives each floor its own, so none repeats and
  tuning one floor never changes another's event. Encounter rooms earn no
  room gold, so Purse adds nothing there. Whether a floor has an encounter and the odds of each
  kind are tuning tables (`ENCOUNTER_CHANCE`, `ENCOUNTER_WEIGHTS`); the map
  makes the same draws whatever they hold, so changing them moves nothing
  else on a seed's map. An encounter's kind stays hidden until it is
  entered, and danger numbers never count encounters.
- **Puzzles:** a puzzle room (`puzzles`) opens a puzzle
  (`RunEvent::PuzzleOpened`, `RunView::puzzle`), whose board
  `RunView::board` gives. It is 6 × 6 with 8 mines
  (`puzzles::PUZZLE_CONFIG`), with every safe tile revealed but three.
  `RunAction::Board` plays it: flags toggle, and the first reveal is the
  answer (`RunEvent::PuzzleAnswered`), then the room is cleared. A safe tile
  gains the reward, drawn with equal odds: 40 gold, 2 hint charges, or a relic
  named on entry, which becomes gold when every relic is owned. A mine costs
  nothing. Chords, later actions and hints are refused (`PuzzleChord`,
  `PuzzleAnswered`, `NoHintsInPuzzles`), and so is moving on before
  answering. Puzzles are generated from the seed and the room: candidate
  boards are tried in a fixed order, and the first is kept whose exact
  analysis by the solver proves a covered tile safe. This is why `run`
  depends on `mineswept-solver`, which, like `run`, is engine-free.
- **Elites:** floor 1 has none, and every later floor has 1 or 2. An elite
  room's board is the floor's size with half again as many mines.
- **Danger numbers and fog:** a room's kind stays hidden until the player
  enters it. Each room entered shows its danger number: how many of its up
  to 8 neighbouring rooms are elites, like a minesweeper number.
- **Scouting:** each room scouts the room to its left or right on its floor,
  as the seed decides (edge rooms scout inward). Entering it shows the
  scouted room's danger number, but not its kind. A room's own number counts
  the three rooms above it alike; the scouted number overlaps them
  differently, and that is what tells them apart.
- **Gold and hints:** clearing a room earns 18 gold, an elite included. A
  run starts with 2 hint charges; `RunAction::Hint` spends one, and the
  frontend shows the hint, computed from the board view.
- **Shops:** floors 2 to 5 each have one shop, in a column without an elite,
  chosen uniformly among those. A shop room has the floor's ordinary board,
  and danger numbers count only elites. The player sees a shop once it is
  within two floors above, and two columns either side of, a room entered.
  Winning a shop room's board opens the shop, after its gold: 2 hint
  charges at 15 gold and 1 healing at 20, which restores full health. `RunAction::Buy` is refused,
  changing nothing, outside an open shop, for an item sold out, at full
  health for healing, or without the gold. Entering the next room closes
  the shop. Each shop stocks a relic with chance 50%
  (`relics::SHOP_RELIC_CHANCE`), drawn among those the run doesn't own, at
  30 gold.
- **Relics:** winning an elite's board offers up to 3
  relics the run doesn't own (`RunEvent::RelicsOffered`), after its gold;
  `RunAction::TakeRelic` takes one, and entering the next room drops the
  offer. Each relic acts at fixed points, all listed in
  `mineswept_run::relics`: when taken (Heart, Satchel), on a room's gold
  (Purse), on each mine hit (Charm), after a board's first reveal (Lantern,
  then Detector, each a `RunEvent::RelicUsed` before its board events), and
  in the map view (Spyglass, Compass, which `elite_chances` takes into
  account). Offers, shop relics and Lantern's and Detector's tiles are drawn
  from the run's seed and the room, so a run still replays exactly.
- **Elite chances:** `elite_chances` gives each room on the next floor its
  exact chance of being an elite, from the kinds, danger numbers and shops
  the player has seen. A shop's column is drawn among the columns without an
  elite, so a known shop, or the rooms in sight that are not shops, say
  something about the elites too. So does an entered room on a floor with an
  encounter: the encounter takes one of the columns with neither an elite nor
  the shop, so it is likelier in a room where fewer such columns are left.
- **Health:** a run starts with 3, its maximum; Heart raises both by 1.
  Each mine revealed costs 1, and the board
  goes on with the mine shown as detonated; a detonated mine counts as a flag
  for chording. At 0 health the run is lost.
- **Seeds:** the map, and each room's board seed, depend only on the run's
  seed and the room's place on the map, so a seed always gives the same map
  and the same board in each room, whatever path leads there.
- **Setup:** a run is created from its seed and a setup (`RunSetup`): a
  relic pool, an event pool and a loadout. Offers, shops, events and puzzles
  draw only pooled relics, and the map places only pooled events: an event
  room whose event is outside the pool holds the next pooled event not yet
  placed, or a treasure when none is left. A pool only filters, so it never
  moves another draw. The default setup, every relic and event with the
  Standard loadout, is the game as before (`Run::new`).
- **Loadouts:** what a run starts with. A loadout's relic is owned from the
  start, whatever the pool, and never offered.

  | Loadout | Starts with | `solver` wins |
  |---|---|---|
  | Standard | 2 hint charges | 49.5% (47.3% to 51.6%) |
  | Scout | Compass, no hint charges | 50.6% (48.5% to 52.8%) |
  | Hoarder | 60 gold, no hint charges | 50.4% (48.3% to 52.6%) |

  Every loadout starts with 3 health. Loadouts are meant as sidegrades: with
  the `solver` and cautious paths over 2,000 runs, each wins within 5 points
  of Standard (the ignored release test `loadouts_balanced`). That agent
  never spends hints, so it barely values what Scout and Hoarder give up. An
  earlier draft, Scout with Spyglass and Hoarder trading 1 maximum health,
  missed by +16 and −20 points.
- **Replay:** the run's seed, its setup and the actions played reproduce it
  exactly (`Run::replay_with`, or `Run::replay` for the default setup).

The mine counts are tuned with [simulated runs](#simulated-runs): the
`solver` agent, taking the safest-looking room, wins about half its runs, and
the `rules` agent ends most runs by floor 4, with encounter rooms taking
the place of some boards.

### Ladder

A run is played at a ladder level from 0 to 5 (`RunSetup.level`,
`crates/run/src/ladder.rs`). Level 0 is the game as described above, and
every seed plays as it did before levels. Each level adds one modifier, and
keeps those of the levels below:

| Level | Adds | `solver` wins |
|---|---|---|
| 0 | nothing | 49.5% (47.3% to 51.6%) |
| 1 | shop prices +25%, rounded up: hint 19, healing 25, relic 38 | 48.3% (46.1% to 50.5%) |
| 2 | 2 or 3 elites on every floor after the first, instead of 1 or 2 | 33.5% (31.4% to 35.5%) |
| 3 | 10% more mines on floors 4 to 6 (57, 63, 119); their elite boards follow | 20.0% (18.3% to 21.8%) |
| 4 | no starting hint charges | 20.0% (18.3% to 21.8%) |
| 5 | maximum health 2 (3 with Heart) | 7.8% (6.8% to 9.1%) |

The rates are the `solver` with cautious paths over 2,000 runs from seed 0
(the ignored release test `ladder`). The order climbs gently, with the
biggest step, a third of the health, last: an earlier order with −1 health
at level 1 dropped the first level to 30%. The `solver` never spends hints,
so it can't feel level 4, and the test exempts that level from falling;
players who use hints do feel it. Scout and Hoarder already start without
hints, so from level 4 Hoarder's 60 gold is pure gain over Standard.

At level 2 and above, the extra elite is one more draw, so the rest of the
map (scout sides, shops, encounters) differs from level 0's for the same
seed. Elite chances stay exact at every level. Level 0 is always open, and
a win at level N opens level N + 1 (see [Profile](#profile)).

## Profile

A profile is what a player keeps across runs (`crates/meta`). A run's events
are folded into a summary: the ladder level it was played at, whether it was
won, lost or abandoned, the deepest floor reached, and the elites cleared
and puzzles solved. A profile adds summaries up into records: runs played and
won, elites cleared and puzzles solved in total, and runs, wins and the best
floor for each ladder level. An abandoned run counts as played, not won.
A summary also holds the relics owned and gold held at the end, the
loadout's included. The simulator can write one too (`runs --profile FILE`).

### Saving the profile

The game records a run started from the profile screen as soon as it is won
or lost, before its last events finish playing, and when you leave it with
R, as abandoned, if you made at least one move. A run you quit mid-way isn't
recorded: there is no resume yet. The end banner names each milestone the
run earned, with what it unlocks, and the level its win opened.

The profile is saved after every run recorded:

| Platform | Where |
|---|---|
| macOS | `~/Library/Application Support/Mineswept/profile.txt` |
| Linux | `$XDG_DATA_HOME/mineswept/profile.txt`, or `~/.local/share/mineswept/profile.txt` |
| Windows | `%APPDATA%\Mineswept\profile.txt` |
| Browser | the page's local storage, key `mineswept-profile` |

On desktop a save writes `profile.txt.tmp` and then renames it over the
profile, so the file is always whole. At launch:

- nothing saved: a fresh profile;
- a profile that can't be read: it is kept as `profile-damaged.txt` (in the
  browser, the key `mineswept-profile-damaged`), replacing any kept before,
  and a fresh profile is saved in its place;
- a profile from a newer version of the game: it is left untouched, and you
  play a fresh profile that isn't saved;
- storage that can't be read or found (no home folder, no local storage):
  you play a fresh profile that isn't saved.

The profile screen says which happened. A save that fails is noted there
and retried after the next run. Browser storage belongs to the page's
address, so a local server and a hosted page keep separate profiles, and
clearing the site's data clears it.

**Ladder levels.** Level 0 is always open, and a won run at level N opens
level N + 1, up to 5 (`Profile::levels_unlocked`). This follows from the
per-level records alone, so the save format needs no new lines.
`Profile::setup(loadout, level)` refuses a loadout or a level not yet
unlocked.

**Milestones and unlocks.** A new profile has the fresh content: the relics
Heart, Purse, Satchel and Charm, the events Herbalist, Prospector and
Tinker, and the Standard loadout. Recording a run earns, once and for good,
each milestone it meets, at any level and with any loadout, and each
milestone unlocks content (`mineswept_meta::Milestone`):

| Milestone | Met by | Unlocks |
|---|---|---|
| Floor 3 | a run reaching floor 3 | Spyglass |
| Floor 5 | a run reaching floor 5 | Compass and the Scout loadout |
| Two elites | a run clearing 2 elite boards | Detector |
| Three puzzles | 3 puzzles solved over all runs | Sapper |
| Three relics | a run ending with 3 relics | Shrine |
| Hoard | a won or lost run ending with 100 gold or more | Idol and the Hoarder loadout |
| Win | a won run | Lantern |

`Profile::setup(loadout)` gives the [run setup](#runs) a profile allows: its
unlocked pools with that loadout, or an error if the loadout is locked. With
every milestone, the Standard setup is the default setup. Unlocking adds
variety, not power: with the `solver` and cautious paths over 2,000 runs,
the fresh pools win 53.2% against 49.5% with every relic and event, and the
`fallible` agent with hints wins 7.0% against 7.4%. See [Progress](#progress)
for how soon each milestone comes.

A profile is saved as versioned text, one record per line:

```
mineswept-profile 2
runs 1000
wins 510
elites 124
puzzles 146
level 0 runs 1000 wins 510 best 6
milestone floor-3
milestone floor-5
milestone two-elites
milestone three-puzzles
milestone three-relics
milestone hoard
milestone win
```

Blank lines and lines starting with `#` are ignored. Reading is strict: an
unknown key or milestone, a malformed, repeated or out-of-order line, or
records that disagree (more wins than runs, totals that differ from the
levels, a best floor outside 1–6, a level above 5, or runs at a level no
win at the level below opened) is an error naming the line, if it has one. Milestones
must agree with the records: Floor 3, Floor 5, Three puzzles and Win are
present exactly when the records show them, Two elites needs 2 elites in
total, and Three relics and Hoard need a run. A file from a newer format
version is reported as such, so it can be kept rather than overwritten.
Version 1 files, which have no milestone lines, still read, with the
milestones their records show, and are written back as version 2.

## Web build

```
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130   # must match wasm-bindgen in Cargo.lock
./scripts/build-web.sh
python3 -m http.server --directory target/web 8000  # then open http://localhost:8000
```

The script checks the `wasm-bindgen-cli` version, builds with the size-tuned
`web` profile and writes `index.html`, the JS glue and the `.wasm` (about
27 MB, 7 MB gzipped) into `target/web/`. The fat LTO in that profile takes a
few minutes even when only the game's code changed.

`./scripts/build-web.sh web-preview` builds with the `web-preview` profile
instead, as CI does: no LTO, so it rebuilds in seconds, at about 43 MB (9 MB
gzipped).

## Continuous integration

`scripts/ci.sh` runs the same checks as CI, cheapest first, and stops at the
first failure with `FAILED: <check>`:

| Check | Command |
|---|---|
| `fmt` | `cargo fmt --all --check` |
| `clippy (player)` | `cargo clippy --locked --profile ci --workspace --all-targets -- -D warnings` |
| `clippy (dev)` | the same with `--features mineswept-app/dev` |
| `test` | `cargo test --locked --profile ci --workspace --features mineswept-app/dev` |
| `wasm check` | `cargo check --locked --profile ci --target wasm32-unknown-unknown -p mineswept-app` |

The `ci` profile builds dependencies unoptimised and without debuginfo, which
is several times faster from a cold cache than the dev profile (whose
dependencies are optimised for smooth local play).

| Mode | Runs |
|---|---|
| `scripts/ci.sh` | every check above |
| `scripts/ci.sh lint` | `fmt`, `clippy (player)`, `clippy (dev)` |
| `scripts/ci.sh test` | `test` |
| `scripts/ci.sh web` | `scripts/build-web.sh web-preview` (see [Web build](#web-build)), then checks its output |

Every build uses `Cargo.lock` as committed: if a manifest change needs a
lockfile update, run a plain `cargo build` and commit the result.

On GitHub, [`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs the
`lint`, `test` and `web` modes as three parallel jobs on pushes to `develop`,
`main` and `release/**`, on pull requests into `develop` and `main`, and on
manual runs. The web build stands in for the `wasm check`. A newer push cancels
the older run. Pushes and manual runs save each job's build cache; pull requests
restore the one saved by `develop`. With a warm cache a run takes a few
minutes; after `Cargo.lock` or the pinned toolchain in `rust-toolchain.toml` changes, the first run
rebuilds every dependency and takes longer.

The `web` job's output is attached to each run as the `mineswept-web` artifact
(kept 14 days): download it from the run's summary page, unzip it and serve it
as in [Web build](#web-build). It's the quick `web-preview` build, not the
size-tuned one.

To change the scripts or the workflow, lint them with
`shellcheck scripts/*.sh` and `actionlint` (`brew install shellcheck actionlint`).
Third-party actions are pinned to commit SHAs, with the release tag in a comment.

## Workflow

- **Planning:** [OpenSpec](https://github.com/Fission-AI/OpenSpec). Each change in
  `openspec/changes/` is one Kanban card.
- **Branching:** git-flow. Work happens on `feature/<change-name>` branches off
  `develop`; releases are cut on `release/x.y.z`, merged to `main` and tagged.
- **Versioning:** [semver](https://semver.org/), `0.x` until the save format is stable.
  `develop` carries the next release's version with a `-dev` suffix (now `0.5.0-dev`);
  the release branch drops the suffix.
