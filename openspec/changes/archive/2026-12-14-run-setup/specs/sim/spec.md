## ADDED Requirements

### Requirement: Run setup in simulated runs
The `runs` subcommand SHALL take `--loadout` (`standard`, `scout` or `hoarder`, default `standard`), and `--relics` and `--events`: comma-separated names giving the relic and event pools, each full by default. Every run of the batch SHALL use that setup, and SHALL be reproducible from its seed, agent, path policy, options and setup. The report's header SHALL name the loadout when it isn't Standard, and any pool that isn't full. An unknown name SHALL exit with status 2.

#### Scenario: Default setup unchanged
- **WHEN** `runs --runs 50` is run with and without `--loadout standard`
- **THEN** both print identical statistics

#### Scenario: Loadout run
- **WHEN** `runs --loadout hoarder --runs 50` is run
- **THEN** the header names the Hoarder loadout, and gold spent per run is above 0

#### Scenario: Pools named
- **WHEN** `runs --relics heart,purse,satchel,charm --events herbalist,prospector,tinker --runs 50` is run
- **THEN** the header names both pools, and the batch's runs gain only those relics

#### Scenario: Unknown name
- **WHEN** `runs --loadout knight` or `runs --relics sword` is run
- **THEN** it reports the unknown name and exits with status 2
