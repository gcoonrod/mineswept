# profile Specification

## Purpose

What a player keeps across runs: the summary of each run, the records a profile adds up from those summaries, and the versioned text format the profile is saved in.

## Requirements

### Requirement: Run summaries
A run SHALL be summarised from its events and the ladder level it was played at. A summary SHALL hold:
- the level;
- how the run ended: won after `RunWon`, lost after `RunLost`, and abandoned when the events hold neither;
- the deepest floor reached, counted from 1, where the start room's floor is floor 1;
- the number of elite rooms whose boards were won;
- the number of puzzles answered with a safe tile.

The same events and level SHALL always give the same summary.

#### Scenario: Won run
- **WHEN** a run's events end with `RunWon` on the last of 6 floors
- **THEN** its summary says won, with floor 6 reached

#### Scenario: Lost run
- **WHEN** a run's events end with `RunLost` while on floor 3
- **THEN** its summary says lost, with floor 3 reached

#### Scenario: Abandoned run
- **WHEN** a run's events hold neither `RunWon` nor `RunLost`
- **THEN** its summary says abandoned, with the deepest floor whose room was entered

#### Scenario: Elites and puzzles counted
- **WHEN** a run won 2 elite boards, solved 1 puzzle and failed another
- **THEN** its summary counts 2 elites cleared and 1 puzzle solved

### Requirement: Profile records
A profile SHALL keep these totals: runs played, runs won, elites cleared and puzzles solved. For each ladder level played at, it SHALL also keep runs played, runs won and the best floor reached. A new profile SHALL have every record at 0 and no levels.

#### Scenario: New profile
- **WHEN** a profile is created
- **THEN** its four totals are 0 and it has no levels

### Requirement: Recording a run
Recording a summary in a profile SHALL:
- add 1 to runs played in total and at the summary's level;
- add 1 to runs won, in both places, when the run was won;
- add the summary's elites and puzzles to the totals;
- raise the level's best floor to the summary's floor if it is deeper;
- earn the milestones the run meets, as the unlocks capability says, and report those newly earned.

Abandoned runs SHALL count as played and SHALL NOT count as won.

#### Scenario: First run recorded
- **WHEN** a lost run at level 0 reaching floor 3, with 1 elite cleared, is recorded in a new profile
- **THEN** the profile has 1 run played, 0 won, 1 elite cleared, level 0 with 1 run, 0 won and best floor 3, and the Floor 3 milestone

#### Scenario: Best floor only rises
- **WHEN** a level 0 run reaching floor 2 is recorded in a profile whose level 0 best floor is 4
- **THEN** the level 0 best floor stays 4 and runs played rises by 1

#### Scenario: Abandoned run recorded
- **WHEN** an abandoned run is recorded
- **THEN** runs played rises by 1 and runs won does not

### Requirement: Profile save format
A profile SHALL be saved as UTF-8 text, one record per line. The first line SHALL be `mineswept-profile` followed by the format version, which is 2. The lines after it SHALL be:
- `runs N`, `wins N`, `elites N` and `puzzles N` for the totals, each exactly once;
- `level L runs N wins N best F` for each level played at, in increasing order of L;
- the milestone lines.

Writing SHALL produce exactly these lines, so equal profiles give equal text.

#### Scenario: Written profile
- **WHEN** a profile with 12 runs, 3 wins, 15 elites, 7 puzzles, level 0 with 12 runs, 3 wins and best floor 6, and the milestones Floor 3, Floor 5, Three puzzles and Win is written
- **THEN** the text is the header line `mineswept-profile 2` followed by `runs 12`, `wins 3`, `elites 15`, `puzzles 7`, `level 0 runs 12 wins 3 best 6`, `milestone floor-3`, `milestone floor-5`, `milestone three-puzzles` and `milestone win`

#### Scenario: New profile written
- **WHEN** a new profile is written
- **THEN** the text has the header and the four totals at 0, and no level or milestone lines

### Requirement: Reading a saved profile
Reading the text a profile was written as SHALL give back an equal profile. Blank lines and lines starting with `#` SHALL be ignored. Reading SHALL fail, saying what is wrong and on which line, when the text has no header or a different first word, or has an unknown key, a malformed or out-of-range number, a missing or repeated total, or a repeated or out-of-order level.

#### Scenario: Round trip
- **WHEN** any profile built by recording summaries is written and read back
- **THEN** the profile read equals the profile written

#### Scenario: Unknown key
- **WHEN** a saved profile has a line `gems 4`
- **THEN** reading fails, naming the line and the unknown key

#### Scenario: Comments ignored
- **WHEN** a saved profile has blank lines and lines starting with `#` between its records
- **THEN** it reads as the same profile as without them

### Requirement: Damaged and newer profiles
Reading SHALL fail with a newer-version error, apart from every other error, when the version is above 2, so that a newer build's file is not overwritten. Reading SHALL fail, naming what disagrees, when the records disagree: more wins than runs, totals that differ from the sums over levels, a level's best floor outside 1 to the number of floors, a level above 5, or runs at a level above 0 with no won run at the level below it.

#### Scenario: Newer version
- **WHEN** text starting `mineswept-profile 3` is read
- **THEN** reading fails with a newer-version error naming version 3

#### Scenario: Records disagree
- **WHEN** a saved profile has `runs 5` and a single level line with `runs 4`
- **THEN** reading fails, saying the totals differ from the levels

#### Scenario: Level no win opened
- **WHEN** a saved profile has runs at level 2 and no won run at level 1
- **THEN** reading fails, saying a level was played before it was opened

#### Scenario: Level above the ladder
- **WHEN** a saved profile has a line for level 6
- **THEN** reading fails, naming the line and saying the level is above the ladder

### Requirement: Reading version 1 profiles
Text in format version 1, which has no milestone lines, SHALL still be read. The profile read SHALL have the milestones that follow from its records (Floor 3, Floor 5, Three puzzles, Win) and none of the others. Writing it SHALL give version 2.

#### Scenario: Version 1 profile
- **WHEN** a version 1 profile with 1 win, 2 puzzles and a best floor of 6 is read
- **THEN** it has Floor 3, Floor 5 and Win, and not Three puzzles, Two elites, Three relics or Hoard

### Requirement: Summaries from a setup
A run SHALL be summarised from its setup as well as its events and level; without a setup, the default setup is used. Besides the records summaries already hold, a summary SHALL hold the number of relics owned at the end, the loadout's relic included, and the gold held at the end: the loadout's gold, changed by every gold event in order.

#### Scenario: Relics and gold at the end
- **WHEN** a Scout run takes 2 relics and ends holding 45 gold
- **THEN** its summary counts 3 relics owned and 45 gold

#### Scenario: Summary matches the run
- **WHEN** any played run is summarised from its setup and events
- **THEN** the summary's relics and gold equal what the run's view shows at its end

### Requirement: Milestone lines
After the level lines, a saved profile SHALL have one `milestone NAME` line for each milestone earned, in the milestones' order. NAME SHALL be `floor-3`, `floor-5`, `two-elites`, `three-puzzles`, `three-relics`, `hoard` or `win`. Reading SHALL fail, naming the line, on an unknown name, or a repeated or out-of-order milestone.

#### Scenario: Milestones written
- **WHEN** a profile with the milestones Floor 3 and Win is written
- **THEN** its last lines are `milestone floor-3` and `milestone win`

#### Scenario: Unknown milestone
- **WHEN** a saved profile has a line `milestone dragon`
- **THEN** reading fails, naming the line and the unknown milestone

### Requirement: Milestones agree with records
Reading SHALL fail, naming the milestone, when a milestone that follows from the records (Floor 3, Floor 5, Three puzzles, Win) is present without the records for it or missing although the records hold it, or when Two elites is present with fewer than 2 elites in total, or Three relics or Hoard with no runs.

#### Scenario: Milestone without its record
- **WHEN** a saved profile has `wins 0` and a `milestone win` line
- **THEN** reading fails, saying the Win milestone disagrees with the records

#### Scenario: Missing milestone
- **WHEN** a saved profile has a level with best floor 4 and no `milestone floor-3` line
- **THEN** reading fails, saying the Floor 3 milestone disagrees with the records
