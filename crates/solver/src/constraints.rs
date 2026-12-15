//! Reads a player's view into the problem the solver works on.

use mineswept_core::{BoardStatus, BoardView, TileView};

/// One tile as the solver sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cell {
    /// Hidden or flagged: flags are not trusted.
    Covered,
    /// Uncovered, showing its number.
    Number(u8),
    /// A detonated mine, on a board that survives mine hits: a known mine.
    Mine,
    /// A supposed boss mine: a known mine counting 2 in its neighbours'
    /// numbers. Never read from a view: the timing spike's naive boss
    /// analysis supposes it.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "only the naive boss analysis in tests")
    )]
    Boss,
}

/// The parts of a view of a board in progress that the solver uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub width: u16,
    pub height: u16,
    pub mines: u32,
    /// Row-major.
    pub cells: Vec<Cell>,
    /// Whether one of the mines is a boss mine, counting 2 in the numbers.
    pub boss: bool,
}

impl Snapshot {
    /// The snapshot of `view`, or `None` unless the board is in progress,
    /// or a boss board waiting for the mark.
    pub fn from_view(view: BoardView<'_>) -> Option<Self> {
        if !matches!(
            view.status(),
            BoardStatus::InProgress | BoardStatus::AwaitingMark
        ) {
            return None;
        }
        let cells = view
            .tiles()
            .map(|(_, tile)| match tile {
                TileView::Revealed(number) => Cell::Number(number),
                // On a board in progress, only one that survives mine hits.
                TileView::Detonated => Cell::Mine,
                TileView::Hidden | TileView::Flagged => Cell::Covered,
            })
            .collect();
        Some(Self {
            width: view.width(),
            height: view.height(),
            mines: view.mine_count(),
            cells,
            boss: view.is_boss_board(),
        })
    }

    /// The indices of the up to eight tiles around `index`, ascending.
    pub fn neighbours(&self, index: usize) -> impl Iterator<Item = usize> + use<> {
        let width = usize::from(self.width);
        let height = usize::from(self.height);
        let (x, y) = (index % width, index / width);
        let xs = x.saturating_sub(1)..=(x + 1).min(width - 1);
        let ys = y.saturating_sub(1)..=(y + 1).min(height - 1);
        ys.flat_map(move |ny| xs.clone().map(move |nx| ny * width + nx))
            .filter(move |&other| other != index)
    }

    /// A snapshot from text: one line per row, `#` for a covered tile, `*`
    /// for a detonated mine and a digit for an uncovered number. Spaces are
    /// ignored. `mines` counts every mine, detonated ones included.
    #[cfg(test)]
    pub fn parse(text: &str, mines: u32) -> Self {
        let rows: Vec<Vec<Cell>> = text
            .lines()
            .map(|line| {
                line.chars()
                    .filter(|c| !c.is_whitespace())
                    .map(|c| match c {
                        '#' => Cell::Covered,
                        '*' => Cell::Mine,
                        digit => Cell::Number(
                            u8::try_from(digit.to_digit(10).expect("a digit or #"))
                                .expect("one digit"),
                        ),
                    })
                    .collect()
            })
            .filter(|row: &Vec<Cell>| !row.is_empty())
            .collect();
        let width = rows[0].len();
        assert!(rows.iter().all(|row| row.len() == width), "ragged rows");
        Self {
            width: u16::try_from(width).unwrap(),
            height: u16::try_from(rows.len()).unwrap(),
            mines,
            cells: rows.into_iter().flatten().collect(),
            boss: false,
        }
    }

    /// A snapshot of a board with mines at `mines`, where `mask` has `#` for
    /// each covered tile, `*` for a detonated mine and `.` for each uncovered
    /// one; the numbers are worked out from the mines.
    #[cfg(test)]
    pub fn from_layout(mask: &str, mines: &[(u16, u16)]) -> Self {
        let mut snapshot =
            Self::parse(&mask.replace('.', "0"), u32::try_from(mines.len()).unwrap());
        let width = usize::from(snapshot.width);
        let is_mine: Vec<bool> = (0..snapshot.cells.len())
            .map(|i| {
                mines.contains(&(
                    u16::try_from(i % width).unwrap(),
                    u16::try_from(i / width).unwrap(),
                ))
            })
            .collect();
        for index in 0..snapshot.cells.len() {
            if snapshot.cells[index] == Cell::Mine {
                assert!(is_mine[index], "a detonated tile without a mine");
            } else if snapshot.cells[index] != Cell::Covered {
                assert!(!is_mine[index], "a mine on an uncovered tile");
                let count = snapshot.neighbours(index).filter(|&n| is_mine[n]).count();
                snapshot.cells[index] = Cell::Number(u8::try_from(count).unwrap());
            }
        }
        snapshot
    }
}

/// "Exactly `mines` of these covered tiles hold a mine", from one number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Constraint {
    /// Variable ids, ascending.
    pub vars: Vec<usize>,
    pub mines: u32,
}

/// The covered tiles as variables, and the numbers as constraints on them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Problem {
    /// The tile index of each variable, ascending (row-major).
    pub covered: Vec<usize>,
    pub constraints: Vec<Constraint>,
    /// The constraints each variable appears in, ascending.
    pub var_constraints: Vec<Vec<usize>>,
    /// Variables in no constraint: covered tiles that touch no number.
    pub interior: Vec<usize>,
    /// The board's mine count, less the detonated mines.
    pub mines: u32,
}

impl Problem {
    pub fn new(snapshot: &Snapshot) -> Self {
        let mut var_of = vec![usize::MAX; snapshot.cells.len()];
        let mut covered = Vec::new();
        for (index, &cell) in snapshot.cells.iter().enumerate() {
            if cell == Cell::Covered {
                var_of[index] = covered.len();
                covered.push(index);
            }
        }
        let mut constraints = Vec::new();
        let mut var_constraints = vec![Vec::new(); covered.len()];
        for (index, &cell) in snapshot.cells.iter().enumerate() {
            let Cell::Number(number) = cell else {
                continue;
            };
            let vars: Vec<usize> = snapshot
                .neighbours(index)
                .map(|n| var_of[n])
                .filter(|&var| var != usize::MAX)
                .collect();
            if vars.is_empty() {
                continue;
            }
            let known: usize = snapshot
                .neighbours(index)
                .map(|n| match snapshot.cells[n] {
                    Cell::Mine => 1,
                    Cell::Boss => 2,
                    Cell::Covered | Cell::Number(_) => 0,
                })
                .sum();
            for &var in &vars {
                var_constraints[var].push(constraints.len());
            }
            constraints.push(Constraint {
                vars,
                // A real view never shows fewer than its detonated neighbours.
                mines: u32::from(number).saturating_sub(u32::try_from(known).unwrap_or(u32::MAX)),
            });
        }
        let interior = (0..covered.len())
            .filter(|&var| var_constraints[var].is_empty())
            .collect();
        Self {
            covered,
            constraints,
            var_constraints,
            interior,
            mines: snapshot.mines.saturating_sub(
                u32::try_from(
                    snapshot
                        .cells
                        .iter()
                        .filter(|&&c| matches!(c, Cell::Mine | Cell::Boss))
                        .count(),
                )
                .unwrap_or(u32::MAX),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use mineswept_core::{Action, Board, BoardConfig, Pos};

    use super::*;

    #[test]
    fn flags_read_as_covered() {
        let mut board = Board::new(BoardConfig::new(9, 9, 10), 42).unwrap();
        board.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
        let before = Snapshot::from_view(board.view()).unwrap();
        let hidden = board
            .view()
            .tiles()
            .find(|&(_, tile)| tile == TileView::Hidden)
            .unwrap()
            .0;
        board.apply(Action::ToggleFlag(hidden)).unwrap();
        assert_eq!(Snapshot::from_view(board.view()).unwrap(), before);
    }

    #[test]
    fn only_boards_in_progress() {
        let board = Board::new(BoardConfig::new(9, 9, 10), 1).unwrap();
        assert!(Snapshot::from_view(board.view()).is_none());
    }

    #[test]
    fn problem_from_text() {
        let snapshot = Snapshot::parse("1##\n11#\n###", 2);
        let problem = Problem::new(&snapshot);
        assert_eq!(problem.covered, [1, 2, 5, 6, 7, 8]);
        // (0,0) sees (1,0); (0,1) sees (1,0), (0,2), (1,2); (1,1) sees all
        // six covered tiles.
        assert_eq!(problem.constraints.len(), 3);
        assert_eq!(problem.constraints[0].vars, [0]);
        assert_eq!(problem.constraints[1].vars, [0, 3, 4]);
        assert_eq!(problem.constraints[2].vars, [0, 1, 2, 3, 4, 5]);
        assert_eq!(problem.interior, [] as [usize; 0]);
    }

    #[test]
    fn layout_numbers() {
        let snapshot = Snapshot::from_layout("#..\n...", &[(0, 0)]);
        assert_eq!(
            snapshot.cells,
            [
                Cell::Covered,
                Cell::Number(1),
                Cell::Number(0),
                Cell::Number(1),
                Cell::Number(1),
                Cell::Number(0)
            ]
        );
    }
}
