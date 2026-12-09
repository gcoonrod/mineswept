# ci Specification

## Purpose

Checks every change to the project automatically, the same way on a developer's machine and on the hosted CI service, so broken formatting, lints, tests or web builds are caught before they reach `develop` or `main`.

## Requirements

### Requirement: Single check command
The project SHALL provide one command that runs every quick check and exits successfully only when all of them pass. The checks are formatting, lints with warnings as errors for both the player build and the developer build, all tests including those of the developer build, and a compile check of the game for the web target.

#### Scenario: Clean tree
- **WHEN** the check command is run on a tree where every check passes
- **THEN** it runs each check and exits with status 0

#### Scenario: Lint in the developer build only
- **WHEN** code compiled only with the developer feature has a lint warning
- **THEN** the check command fails

#### Scenario: Web-only compile error
- **WHEN** the game compiles natively but not for the web target
- **THEN** the check command fails

### Requirement: Failure reporting
The check command SHALL stop at the first failing check, report which check failed, and exit with a non-zero status.

#### Scenario: Formatting failure
- **WHEN** a source file is not formatted and the check command is run
- **THEN** it reports that the formatting check failed, runs no later checks, and exits non-zero

### Requirement: Locked dependencies
Every build and test run by the checks MUST use the committed dependency lockfile unchanged, and MUST fail if the lockfile would need updating.

#### Scenario: Stale lockfile
- **WHEN** a manifest adds a dependency without the lockfile being updated
- **THEN** the checks fail instead of updating the lockfile

### Requirement: Web build check
The check command SHALL also offer a web mode that performs a playable web build fast enough to run on every hosted run, and fails unless the page, its script and the game module are all produced. The full size-tuned web build SHALL remain available as a separate command.

#### Scenario: Web mode
- **WHEN** the check command is run in web mode on a clean tree
- **THEN** the web build output contains the page, its script and the game module, and the command exits with status 0

#### Scenario: Full web build still available
- **WHEN** a developer runs the web build command with no options
- **THEN** it produces the full size-tuned web build

### Requirement: Hosted triggers
The hosted CI service SHALL run the checks on every push to `develop`, `main` and release branches, and on every pull request into `develop` or `main`. A newer push to the same branch or pull request SHALL cancel a run still in progress for it.

#### Scenario: Pull request into develop
- **WHEN** a pull request into `develop` is opened or updated
- **THEN** the quick checks and the web build run and their results are shown on the pull request

#### Scenario: Superseded push
- **WHEN** a second push to the same branch arrives while the first push's run is in progress
- **THEN** the first run is cancelled and the second runs

### Requirement: Same checks locally and hosted
The hosted CI service SHALL run the checks through the same command developers run locally, so a passing local run predicts a passing hosted run apart from platform differences.

#### Scenario: Reproduce a hosted failure
- **WHEN** a hosted run fails a check
- **THEN** running the check command locally on the same commit fails the same check

### Requirement: Downloadable web build
Each hosted run that builds the web version SHALL publish the build output as a downloadable artifact, kept for at least 7 days.

#### Scenario: Download a build
- **WHEN** a hosted run's web build succeeds
- **THEN** its output can be downloaded from the run and served locally to play the game

### Requirement: Hosted run time
When the hosted CI service already holds the compiled dependencies from an earlier run, a hosted run SHALL finish within 5 minutes of starting. A run that must compile the dependencies from scratch, after the dependency lockfile or the toolchain changes, is exempt.

#### Scenario: Pull request with a warm cache
- **WHEN** a pull request into `develop` changes only project code, after a run on `develop` with the same lockfile and toolchain has finished
- **THEN** every job of the pull request's run finishes within 5 minutes of the run starting

#### Scenario: Dependencies change
- **WHEN** a change updates the dependency lockfile
- **THEN** the run may take longer than 5 minutes, and runs after it are back under 5 minutes once a run on `develop` has finished with the new lockfile
