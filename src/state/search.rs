use jagged::Index2;

use crate::Lines;

use super::selection::Selection;

/// Represents the state of a search operation
/// Including the search pattern, matched indices and selected index.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct SearchState {
    pub(crate) start_cursor: Index2,
    pub(crate) pattern: String,
    pub(crate) matches: Vec<Index2>,
    pub(crate) selected_index: Option<usize>,
}

impl SearchState {
    pub(crate) fn len(&self) -> usize {
        self.pattern.len()
    }

    pub(crate) fn start(&mut self, start_cursor: Index2) {
        self.clear();
        self.start_cursor = start_cursor;
    }

    pub(crate) fn clear(&mut self) {
        self.pattern.clear();
        self.matches.clear();
    }

    pub(crate) fn trigger_search(&mut self, lines: &Lines) {
        let pattern: Vec<char> = self.pattern.chars().collect();
        if pattern.is_empty() {
            self.matches.clear();
            return;
        }
        self.matches = lines
            .match_indices(&pattern)
            .map(|(_, index)| index)
            .collect();
    }

    pub(crate) fn push_char(&mut self, ch: char) {
        self.pattern.push(ch);
    }

    pub(crate) fn remove_char(&mut self) {
        self.pattern.pop();
    }

    pub(crate) fn first(&mut self) -> Option<&Index2> {
        for (i, index) in self.matches.iter().enumerate() {
            if index >= &self.start_cursor {
                self.selected_index = Some(i);
                return Some(index);
            }
        }
        match self.matches.first() {
            Some(index) => {
                self.selected_index = Some(0);
                Some(index)
            }
            None => None,
        }
    }

    pub(crate) fn current(&self) -> Option<&Index2> {
        self.selected_index.and_then(|i| self.matches.get(i))
    }

    /// Moves to the first match strictly after `cursor`, wrapping to the first
    /// match. The matches are recomputed from `lines` first, so edits made since
    /// the pattern was typed are respected.
    pub(crate) fn next(&mut self, lines: &Lines, cursor: Index2) -> Option<&Index2> {
        self.trigger_search(lines);
        let i = self.matches.iter().position(|index| *index > cursor).or(
            if self.matches.is_empty() {
                None
            } else {
                Some(0)
            },
        )?;
        self.selected_index = Some(i);
        self.matches.get(i)
    }

    /// Moves to the last match strictly before `cursor`, wrapping to the last
    /// match. The matches are recomputed from `lines` first.
    pub(crate) fn previous(&mut self, lines: &Lines, cursor: Index2) -> Option<&Index2> {
        self.trigger_search(lines);
        let i = self
            .matches
            .iter()
            .rposition(|index| *index < cursor)
            .or(self.matches.len().checked_sub(1))?;
        self.selected_index = Some(i);
        self.matches.get(i)
    }
}

impl From<&SearchState> for Option<Selection> {
    fn from(value: &SearchState) -> Self {
        value
            .selected_index
            .and_then(|index| value.matches.get(index))
            .map(|&start| {
                let end = Index2::new(start.row, start.col + value.len().saturating_sub(1));
                Selection::new(start, end)
            })
    }
}
