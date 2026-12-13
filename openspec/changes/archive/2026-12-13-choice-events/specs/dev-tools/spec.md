## ADDED Requirements

### Requirement: Encounter inspection
In `dump`, entered rooms SHALL be marked by encounter kind, events apart from rests and treasures. When an encounter is open, the map SHALL be followed by its name and its options, each with its cost and gain and whether it can be chosen.

#### Scenario: Dump in an event
- **WHEN** a script enters an event room and runs `dump`
- **THEN** the logged map marks the room as an event, and is followed by the event's name and its options, each with its cost and gain, and whether it can be chosen
