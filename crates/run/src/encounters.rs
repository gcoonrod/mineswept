//! Encounters: rooms without a board. The map decides which rooms are
//! encounters and of which kind ([`Map::encounter`](crate::Map::encounter));
//! this module says what each kind offers.
//!
//! An encounter room is cleared as soon as it is entered, and its options
//! open at once. The player may choose one ([`RunAction::Choose`]) or move
//! on, which leaves the encounter behind.
//!
//! Every option is a trade: a [`Cost`] paid, then a [`Gain`]. Rest and
//! treasure cost nothing; choice events ([`Event`]) trade something the run
//! holds for something else. An option is refused when the run cannot pay
//! its cost or its gain would be empty: see [`RunView::can_choose`].
//!
//! [`RunAction::Choose`]: crate::RunAction::Choose
//! [`RunView::can_choose`]: crate::RunView::can_choose

pub use crate::map::{ENCOUNTER_CHANCE, ENCOUNTER_KINDS, ENCOUNTER_WEIGHTS, Encounter};

/// The health a rest heals, never above the run's maximum. A tuning value.
pub const REST_HEAL: u8 = 2;

/// The gold a treasure gives. A tuning value.
pub const TREASURE_GOLD: u32 = 30;

/// Shrine: the health offered for a relic. A tuning value.
pub const SHRINE_HEALTH: u8 = 1;
/// Sapper: the price of lessons, in gold. A tuning value.
pub const SAPPER_LESSONS_GOLD: u32 = 20;
/// Sapper: the hint charges lessons give. A tuning value.
pub const SAPPER_LESSONS_HINTS: u8 = 2;
/// Sapper: the gold paid for one hint charge's notes. A tuning value.
pub const SAPPER_NOTES_GOLD: u32 = 20;
/// Prospector: the health digging them out costs. A tuning value.
pub const PROSPECTOR_HEALTH: u8 = 1;
/// Prospector: the gold they give. A tuning value.
pub const PROSPECTOR_GOLD: u32 = 45;
/// Herbalist: the price of a remedy, in gold. A tuning value.
pub const HERBALIST_REMEDY_GOLD: u32 = 15;
/// Herbalist: the health a remedy heals. A tuning value.
pub const HERBALIST_REMEDY_HEAL: u8 = 2;
/// Herbalist: the health a hint charge trades for. A tuning value.
pub const HERBALIST_TRADE_HEAL: u8 = 1;
/// Tinker: the price of a trinket (a relic), in gold. A tuning value.
pub const TINKER_GOLD: u32 = 30;
/// Idol: the health prying out its eyes costs. A tuning value.
pub const IDOL_HEALTH: u8 = 1;
/// Idol: the hint charges its eyes give. A tuning value.
pub const IDOL_HINTS: u8 = 2;

/// What choosing an option costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cost {
    /// Nothing.
    None,
    /// This much gold.
    Gold(u32),
    /// This much health; refused if it would take the last health.
    Health(u8),
    /// One hint charge.
    HintCharge,
}

/// What choosing an option gives, once its cost is paid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gain {
    /// This much gold.
    Gold(u32),
    /// Heal this much health, up to the maximum. Refused at full health.
    Heal(u8),
    /// This many hint charges.
    HintCharges(u8),
    /// The relic the encounter named when it opened
    /// ([`RunView::encounter_relic`](crate::RunView::encounter_relic)).
    /// Refused when no relic is left to gain.
    Relic,
}

/// One of an encounter's options: its label, what it costs and what it
/// gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EncounterOption {
    /// What the player does, such as "Rest" or "Buy lessons".
    pub label: &'static str,
    /// What it costs.
    pub cost: Cost,
    /// What it gives.
    pub gain: Gain,
}

/// A one-off choice event: someone or something that offers a trade. Each
/// appears at most once in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Event {
    /// An old shrine: blood for a relic.
    Shrine,
    /// A retired sapper: lessons for gold, or gold for notes.
    Sapper,
    /// A trapped prospector: health for gold.
    Prospector,
    /// A herbalist: healing for gold or a hint charge.
    Herbalist,
    /// A tinker: a relic for gold.
    Tinker,
    /// An idol with gem eyes: health for hint charges.
    Idol,
}

/// How many events there are: at least one per floor, so the map can give
/// each floor its own (see [`Map::encounter`](crate::Map::encounter)).
pub const EVENT_COUNT: usize = 6;

const _: () = assert!(EVENT_COUNT >= crate::FLOOR_COUNT);

impl Event {
    /// Every event, in the order the map shuffles them.
    pub const ALL: [Self; EVENT_COUNT] = [
        Self::Shrine,
        Self::Sapper,
        Self::Prospector,
        Self::Herbalist,
        Self::Tinker,
        Self::Idol,
    ];

    /// Its name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Shrine => "Shrine",
            Self::Sapper => "Sapper",
            Self::Prospector => "Prospector",
            Self::Herbalist => "Herbalist",
            Self::Tinker => "Tinker",
            Self::Idol => "Idol",
        }
    }

    /// A line saying who or what it is.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Shrine => "An old shrine, its basin dry. Something is left on the altar.",
            Self::Sapper => "A retired sapper, glad of company, trades in what they know.",
            Self::Prospector => {
                "A prospector is pinned under fallen rock, a fat purse at their belt."
            }
            Self::Herbalist => "A herbalist has set out remedies on a cloth.",
            Self::Tinker => "A tinker's cart, hung with odd trinkets.",
            Self::Idol => "A stone idol stares from the wall with gem eyes.",
        }
    }

    /// What it offers, in the order the player sees them.
    #[must_use]
    pub const fn options(self) -> &'static [EncounterOption] {
        match self {
            Self::Shrine => &[EncounterOption {
                label: "Offer blood",
                cost: Cost::Health(SHRINE_HEALTH),
                gain: Gain::Relic,
            }],
            Self::Sapper => &[
                EncounterOption {
                    label: "Buy lessons",
                    cost: Cost::Gold(SAPPER_LESSONS_GOLD),
                    gain: Gain::HintCharges(SAPPER_LESSONS_HINTS),
                },
                EncounterOption {
                    label: "Sell notes",
                    cost: Cost::HintCharge,
                    gain: Gain::Gold(SAPPER_NOTES_GOLD),
                },
            ],
            Self::Prospector => &[EncounterOption {
                label: "Dig them out",
                cost: Cost::Health(PROSPECTOR_HEALTH),
                gain: Gain::Gold(PROSPECTOR_GOLD),
            }],
            Self::Herbalist => &[
                EncounterOption {
                    label: "Buy a remedy",
                    cost: Cost::Gold(HERBALIST_REMEDY_GOLD),
                    gain: Gain::Heal(HERBALIST_REMEDY_HEAL),
                },
                EncounterOption {
                    label: "Trade a hint",
                    cost: Cost::HintCharge,
                    gain: Gain::Heal(HERBALIST_TRADE_HEAL),
                },
            ],
            Self::Tinker => &[EncounterOption {
                label: "Buy a trinket",
                cost: Cost::Gold(TINKER_GOLD),
                gain: Gain::Relic,
            }],
            Self::Idol => &[EncounterOption {
                label: "Pry out its eyes",
                cost: Cost::Health(IDOL_HEALTH),
                gain: Gain::HintCharges(IDOL_HINTS),
            }],
        }
    }

    /// Whether one of its options gains a relic, so that entering it names
    /// one.
    #[must_use]
    pub fn offers_relic(self) -> bool {
        self.options()
            .iter()
            .any(|option| option.gain == Gain::Relic)
    }
}

impl Encounter {
    /// What this encounter offers, in the order the player sees them: none
    /// for a puzzle (see [`crate::puzzles`]).
    #[must_use]
    pub const fn options(self) -> &'static [EncounterOption] {
        match self {
            Self::Rest => &[EncounterOption {
                label: "Rest",
                cost: Cost::None,
                gain: Gain::Heal(REST_HEAL),
            }],
            Self::Treasure => &[EncounterOption {
                label: "Open",
                cost: Cost::None,
                gain: Gain::Gold(TREASURE_GOLD),
            }],
            Self::Event(event) => event.options(),
            // A puzzle asks a question on its board instead.
            Self::Puzzle => &[],
        }
    }

    /// Its name: the kind, or the event's name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rest => "Rest",
            Self::Treasure => "Treasure",
            Self::Event(event) => event.name(),
            Self::Puzzle => "Puzzle",
        }
    }
}
