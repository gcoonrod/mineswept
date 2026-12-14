## ADDED Requirements

### Requirement: Event pools
An event room SHALL hold only an event in the run's event pool. The map's shuffle of every event SHALL be drawn as before, whatever the pool. Going through the event rooms in floor order, each SHALL hold its floor's shuffled event if that event is pooled and not yet placed; otherwise the first pooled event not yet placed, in shuffled order; and when none is left, the room SHALL be a treasure instead. With the full pool, every map SHALL be the same as before pools existed.

#### Scenario: Only pooled events
- **WHEN** the maps of many seeds are generated with an event pool of Herbalist, Prospector and Tinker
- **THEN** no event room holds any other event, and no event appears twice in one map

#### Scenario: Pool used up
- **WHEN** a map with an event pool of one event has two event rooms
- **THEN** the first holds that event and the second is a treasure

#### Scenario: Full pool unchanged
- **WHEN** a seed's map is generated with the full event pool
- **THEN** it is the same as with no setup

#### Scenario: Pools don't move the map
- **WHEN** a seed's map is generated with any event pool
- **THEN** its elites, scout sides, shops and encounter columns are the same as with the full pool
