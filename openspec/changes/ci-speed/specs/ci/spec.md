# Spec Delta

## MODIFIED Requirements

### Requirement: Web build check
The check command SHALL also offer a web mode that performs a playable web build fast enough to run on every hosted run, and fails unless the page, its script and the game module are all produced. The full size-tuned web build SHALL remain available as a separate command.

#### Scenario: Web mode
- **WHEN** the check command is run in web mode on a clean tree
- **THEN** the web build output contains the page, its script and the game module, and the command exits with status 0

#### Scenario: Full web build still available
- **WHEN** a developer runs the web build command with no options
- **THEN** it produces the full size-tuned web build

## ADDED Requirements

### Requirement: Hosted run time
When the hosted CI service already holds the compiled dependencies from an earlier run, a hosted run SHALL finish within 5 minutes of starting. A run that must compile the dependencies from scratch, after the dependency lockfile or the toolchain changes, is exempt.

#### Scenario: Pull request with a warm cache
- **WHEN** a pull request into `develop` changes only project code, after a run on `develop` with the same lockfile and toolchain has finished
- **THEN** every job of the pull request's run finishes within 5 minutes of the run starting

#### Scenario: Dependencies change
- **WHEN** a change updates the dependency lockfile
- **THEN** the run may take longer than 5 minutes, and runs after it are back under 5 minutes once a run on `develop` has finished with the new lockfile
