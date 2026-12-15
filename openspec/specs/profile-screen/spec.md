# profile-screen Specification

## Purpose

The screen the game opens on and returns to between runs: choosing the next run's loadout and ladder level, starting it, and seeing the profile's records, milestones and unlocks.

## Requirements

### Requirement: Profile screen
The game SHALL open on the profile screen, and return to it whenever a run is left: after a run ends, or when the player leaves one. The screen SHALL show the choice of the next run (a loadout and a ladder level), a Start button, the profile's records and its milestones. No board or map SHALL be shown or accept actions while it is open.

#### Scenario: Launch
- **WHEN** the game starts with a fresh profile
- **THEN** the profile screen is shown, with Standard and level 0 chosen, and no board

#### Scenario: Back after a run
- **WHEN** a run ends and the player presses R
- **THEN** the profile screen is shown, with the records counting that run

### Requirement: Choosing a loadout
The screen SHALL list every loadout. Those the profile has unlocked SHALL be choosable by clicking. A locked one SHALL be drawn as unavailable, with the title of the milestone that unlocks it, and clicking it SHALL change nothing.

#### Scenario: Locked loadout
- **WHEN** a profile without the Floor 5 milestone shows the screen
- **THEN** Scout is unavailable and says "Reach floor 5", and clicking it leaves Standard chosen

#### Scenario: Unlocked loadout
- **WHEN** a profile with the Hoard milestone shows the screen and the player clicks Hoarder
- **THEN** Hoarder is chosen

### Requirement: Choosing a level
The screen SHALL list the ladder levels 0 to 5. Levels the profile has opened SHALL be choosable by clicking; a level not yet opened SHALL be drawn as unavailable, saying which level must be won to open it, and clicking it SHALL change nothing. The screen SHALL show what the chosen level adds, in the ladder's words.

#### Scenario: Locked level
- **WHEN** a fresh profile shows the screen
- **THEN** only level 0 is available, level 1 says to win level 0, and clicking it leaves level 0 chosen

#### Scenario: Opened level
- **WHEN** a profile with a won run at level 0 shows the screen and the player clicks level 1
- **THEN** level 1 is chosen, and the screen shows that it adds pricier shops

### Requirement: Starting a run
Clicking Start, or pressing Enter, on the profile screen SHALL start a new run with a new random seed, from the setup the profile gives for the chosen loadout and level: its relic and event pools, that loadout and that level.

#### Scenario: Start
- **WHEN** a profile with the Floor 5 milestone chooses Scout at level 0 and clicks Start
- **THEN** a run starts on floor 1, owning Compass, with 0 hint charges

#### Scenario: Pools from the profile
- **WHEN** a fresh profile starts a run
- **THEN** the run's relic pool holds only Heart, Purse, Satchel and Charm, and its event pool only Herbalist, Prospector and Tinker

### Requirement: Choice kept for the session
The screen SHALL keep the last loadout and level chosen while the game runs, so that after a run the same choice is preselected. It SHALL NOT be saved: each launch starts with Standard and level 0.

#### Scenario: Same choice again
- **WHEN** the player starts a run at level 1, the run ends, and the player presses R
- **THEN** the screen shows level 1 chosen

### Requirement: Records shown
The screen SHALL show the profile's runs played, runs won, elites cleared and puzzles solved, and for each level played its runs, wins and best floor.

#### Scenario: Records after runs
- **WHEN** a profile has recorded one lost run at level 0 that reached floor 3
- **THEN** the screen shows 1 run, 0 wins, and level 0 with 1 run, 0 wins and best floor 3

### Requirement: Milestones shown
The screen SHALL list every milestone with its title, whether it is earned, and the names of the content it unlocks.

#### Scenario: Milestone list
- **WHEN** a profile has earned only Floor 3
- **THEN** the screen shows "Reach floor 3" as earned, unlocking Spyglass, and the other six as not earned
