use crate::EditorState;

use super::Execute;

/// Command to append a single character to the search buffer and trigger a search.
#[derive(Clone, Debug, Copy)]
pub struct AppendCharToSearch(pub char);

impl Execute for AppendCharToSearch {
    /// Executes the command, appending the specified character to the search buffer
    /// and triggering a search based on the updated buffer.
    fn execute(&mut self, state: &mut EditorState) {
        state.search.push_char(self.0);
        state.search.trigger_search(&state.lines);
        if let Some(index) = state.search.first() {
            state.cursor = *index;
        }
    }
}

/// Command to remove the last character from the search buffer and trigger a search.
#[derive(Clone, Debug, Copy)]
pub struct RemoveCharFromSearch;

impl Execute for RemoveCharFromSearch {
    /// Executes the command, removing the last character from the search buffer
    /// and triggering a search based on the updated buffer.
    fn execute(&mut self, state: &mut EditorState) {
        state.search.remove_char();
        state.search.trigger_search(&state.lines);
    }
}

/// Command to find the first match of the search pattern behind the last cursor position.
#[derive(Clone, Debug)]
pub struct FindFirst;

impl Execute for FindFirst {
    /// Executes the command, finding the first match of the search pattern behind
    /// the last cursor position and setting the cursor to the found match.
    /// Switches to normal mode.
    fn execute(&mut self, state: &mut EditorState) {
        if let Some(index) = state.search.first() {
            state.cursor = *index;
        }
    }
}

/// Command to find the next search match and update the cursor position.
#[derive(Clone, Debug)]
pub struct FindNext;

impl Execute for FindNext {
    /// Executes the command, finding the next search match and updating the cursor position.
    /// Switches to normal mode.
    fn execute(&mut self, state: &mut EditorState) {
        if let Some(index) = state.search.next(&state.lines, state.cursor) {
            state.cursor = *index;
        }
    }
}

/// Command to find the previous search match and update the cursor position.
#[derive(Clone, Debug)]
pub struct FindPrevious;

impl Execute for FindPrevious {
    /// Executes the command, finding the previous search match and updating the cursor position.
    /// Switches to normal mode.
    fn execute(&mut self, state: &mut EditorState) {
        if let Some(index) = state.search.previous(&state.lines, state.cursor) {
            state.cursor = *index;
        }
    }
}

/// Command to select the currently active search match without advancing.
#[derive(Clone, Debug)]
pub struct SelectCurrentSearch;

impl Execute for SelectCurrentSearch {
    /// Executes the command by moving the cursor to the currently selected
    /// search match, if one exists.
    fn execute(&mut self, state: &mut EditorState) {
        if let Some(index) = state.search.current() {
            state.cursor = *index;
        }
    }
}

/// Command to clear to start of the search and switch into search mode.
#[derive(Clone, Debug)]
pub struct StartSearch;

impl Execute for StartSearch {
    /// Executes the command, starting the search state.
    fn execute(&mut self, state: &mut EditorState) {
        state.search.start(state.cursor);
    }
}
/// Command to clear the search state.
#[derive(Clone, Debug)]
pub struct StopSearch;

impl Execute for StopSearch {
    /// Executes the command, clearing the search state.
    fn execute(&mut self, state: &mut EditorState) {
        state.search.clear();
        state.cursor = state.search.start_cursor;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{DeleteLine, InsertChar};
    use crate::{Index2, Lines};

    /// A state with `pattern` already searched for, cursor on the first hit.
    fn searching(text: &str, pattern: &str) -> EditorState {
        let mut state = EditorState::new(Lines::from(text));
        StartSearch.execute(&mut state);
        for ch in pattern.chars() {
            AppendCharToSearch(ch).execute(&mut state);
        }
        FindFirst.execute(&mut state);
        state
    }

    fn insert(state: &mut EditorState, text: &str) {
        for ch in text.chars() {
            InsertChar(ch).execute(state);
        }
    }

    #[test]
    fn find_next_after_edit_lands_on_moved_hit() {
        let mut state = searching("foo\nbar foo\nfoo", "foo");
        assert_eq!(state.cursor, Index2::new(0, 0));
        // Insert text before the second hit: it moves from col 4 to col 6.
        state.cursor = Index2::new(1, 0);
        insert(&mut state, "xx");
        state.cursor = Index2::new(0, 0);
        FindNext.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(1, 6));
    }

    #[test]
    fn find_next_after_edit_skips_deleted_hit() {
        let mut state = searching("foo\nfoo\nfoo", "foo");
        state.cursor = Index2::new(1, 0);
        DeleteLine(1).execute(&mut state);
        state.cursor = Index2::new(0, 0);
        FindNext.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(1, 0));
        FindNext.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(0, 0));
    }

    #[test]
    fn find_next_after_edit_finds_new_hit() {
        let mut state = searching("foo\nbar", "foo");
        state.cursor = Index2::new(1, 0);
        insert(&mut state, "foo ");
        state.cursor = Index2::new(0, 0);
        FindNext.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(1, 0));
    }

    #[test]
    fn find_next_steps_from_cursor_not_from_last_hit() {
        let mut state = searching("foo a foo b foo c foo", "foo");
        assert_eq!(state.cursor, Index2::new(0, 0));
        // The cursor was moved by hand past the second hit.
        state.cursor = Index2::new(0, 14);
        FindNext.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(0, 18));
        // Between hits (not on one).
        state.cursor = Index2::new(0, 8);
        FindNext.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(0, 12));
    }

    #[test]
    fn find_next_wraps() {
        let mut state = searching("foo a foo", "foo");
        state.cursor = Index2::new(0, 6);
        FindNext.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(0, 0));
        state.cursor = Index2::new(0, 8);
        FindNext.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(0, 0));
    }

    #[test]
    fn find_previous_steps_from_cursor_and_wraps() {
        let mut state = searching("foo a foo b foo", "foo");
        state.cursor = Index2::new(0, 8);
        FindPrevious.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(0, 6));
        FindPrevious.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(0, 0));
        FindPrevious.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(0, 12));
    }

    #[test]
    fn find_previous_after_edit_lands_on_moved_hit() {
        let mut state = searching("foo\nbar foo\nbaz", "foo");
        state.cursor = Index2::new(1, 0);
        insert(&mut state, "xx");
        state.cursor = Index2::new(2, 0);
        FindPrevious.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(1, 6));
    }

    #[test]
    fn find_next_without_pattern_is_noop() {
        let mut state = EditorState::new(Lines::from("abc"));
        state.cursor = Index2::new(0, 1);
        FindNext.execute(&mut state);
        FindPrevious.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(0, 1));
    }

    #[test]
    fn find_next_without_matches_is_noop() {
        let mut state = searching("abc", "zzz");
        state.cursor = Index2::new(0, 1);
        FindNext.execute(&mut state);
        FindPrevious.execute(&mut state);
        assert_eq!(state.cursor, Index2::new(0, 1));
    }
}
