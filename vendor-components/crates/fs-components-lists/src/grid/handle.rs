//! What the program asks of a grid and tells it: the cursor, the cell the keys are in, the open rows.
//!
//! Pattern: Facade — the calls of the program on the handle `Grid`, apart from building it and from the person's input (`view.rs`).

use super::model::State;
use super::view::Grid;

impl Grid {
    /// The id of the cell of a row and a column (`<id>-cell-<row>-<column>`; a spanning cell has the id of the first column).
    pub fn cell_id(&self, row: &str, col: &str) -> String {
        format!("{}-cell-{row}-{col}", self.id)
    }

    /// Whether the keys are inside a cell.
    pub fn inside(&self) -> bool {
        self.slot().inside()
    }

    /// The keys come back out of the cell: what the content calls when it gets Escape (it has the keyboard, not the grid).
    pub fn leave_cell(&self) {
        let told = {
            let mut state = self.slot();
            let at = Self::cursor_of(&state);
            state.leave().then_some(at).flatten()
        };
        self.live.refresh_now();
        if let (Some((row, col)), Some(handler)) = (told, &self.on_leave) {
            handler(&row, &col);
        }
    }

    fn cursor_of(state: &State) -> Option<(String, String)> {
        let (row, col) = state.cursor();
        let at = state.shown().get(row)?.node;
        Some((state.key_of(at).to_owned(), state.col_key(col).to_owned()))
    }

    /// How many columns the grid has.
    pub fn column_count(&self) -> usize {
        self.slot().cols().len()
    }

    /// The cell the cursor is on: the key of its row and of its column.
    pub fn cursor(&self) -> Option<(String, String)> {
        let state = self.slot();
        let (row, col) = state.cursor();
        let shown = state.shown();
        let at = shown.get(row)?;
        Some((
            state.key_of(at.node).to_owned(),
            state.col_key(col).to_owned(),
        ))
    }

    /// Put the cursor on the cell with these keys (a row and a column); false when it is not there (or not shown).
    pub fn go_to(&self, row: &str, col: &str) -> bool {
        let mut state = self.slot();
        let Some(node) = state.find(row) else {
            return false;
        };
        let at = (0..state.cols().len()).find(|&i| state.col_key(i) == col);
        at.is_some_and(|c| state.go(node, c))
    }

    /// Whether the row with this key is open (a treegrid parent).
    pub fn is_open(&self, key: &str) -> bool {
        let state = self.slot();
        state.find(key).is_some_and(|n| state.is_open(n))
    }

    /// Open or close the row with this key from the program.
    pub fn set_open(&self, key: &str, open: bool) {
        let changed = {
            let mut state = self.slot();
            state.find(key).is_some_and(|n| state.set_open(n, open))
        };
        if changed {
            self.live.refresh_now();
        }
    }
}
