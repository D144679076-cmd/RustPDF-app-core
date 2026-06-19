//! Command + undo/redo stack.
//!
//! Every user edit is modelled as a [`Command`] describing the *intent*. The
//! [`History`] stack records applied commands so the UI can offer undo/redo.
//!
//! The engine ([`pdf_core::editor::PdfEditor`]) is mutated through
//! [`crate::session::Session::edit`]; this module records what happened and in
//! what order. Re-applying on redo and reverting on undo is delegated to an
//! `apply`/`revert` executor supplied by the app, because the concrete
//! engine call for each command depends on which feature set is compiled in.
//!
//! Keeping the stack as plain data (no closures, `Clone`-able) makes it cheap
//! to snapshot for tests and to display in a future "edit history" panel.

use crate::tools::{AnnotKind, Rgba};

/// One reversible user action.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Replace the text of a block on a page.
    ReplaceText {
        page: usize,
        block_id: u64,
        before: String,
        after: String,
    },
    /// Add an annotation of `kind` at a PDF-space rect `[x0, y0, x1, y1]`.
    AddAnnotation {
        page: usize,
        kind: AnnotKind,
        rect: [f64; 4],
        color: Rgba,
    },
    /// Delete an annotation by its object id.
    DeleteAnnotation { page: usize, obj_id: u64 },
    /// Set an AcroForm field value.
    SetField {
        name: String,
        before: String,
        after: String,
    },
    /// Rotate a page by a multiple of 90°.
    RotatePage { page: usize, degrees: i32 },
    /// Delete a page.
    DeletePage { page: usize },
    /// Reorder a page from one index to another.
    MovePage { from: usize, to: usize },
}

impl Command {
    /// A short label for the undo/redo menu item ("Undo Highlight").
    pub fn label(&self) -> &'static str {
        match self {
            Command::ReplaceText { .. } => "Edit Text",
            Command::AddAnnotation { .. } => "Add Annotation",
            Command::DeleteAnnotation { .. } => "Delete Annotation",
            Command::SetField { .. } => "Fill Field",
            Command::RotatePage { .. } => "Rotate Page",
            Command::DeletePage { .. } => "Delete Page",
            Command::MovePage { .. } => "Move Page",
        }
    }
}

/// A bounded undo/redo history.
#[derive(Clone, Debug, Default)]
pub struct History {
    done: Vec<Command>,
    undone: Vec<Command>,
}

impl History {
    /// Record a freshly-applied command. Clears the redo stack.
    pub fn push(&mut self, cmd: Command) {
        self.done.push(cmd);
        self.undone.clear();
    }

    /// Whether there is anything to undo.
    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    /// Whether there is anything to redo.
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    /// Pop the most recent command for the app to revert. Moves it to the redo
    /// stack. Returns `None` when there is nothing to undo.
    pub fn undo(&mut self) -> Option<Command> {
        let cmd = self.done.pop()?;
        self.undone.push(cmd.clone());
        Some(cmd)
    }

    /// Pop the most recently undone command for the app to re-apply. Returns
    /// `None` when there is nothing to redo.
    pub fn redo(&mut self) -> Option<Command> {
        let cmd = self.undone.pop()?;
        self.done.push(cmd.clone());
        Some(cmd)
    }

    /// Label of the next undo target, for the menu ("Undo Edit Text").
    pub fn undo_label(&self) -> Option<&'static str> {
        self.done.last().map(Command::label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Command {
        Command::RotatePage {
            page: 0,
            degrees: 90,
        }
    }

    #[test]
    fn push_enables_undo_and_clears_redo() {
        let mut h = History::default();
        assert!(!h.can_undo());
        h.push(sample());
        assert!(h.can_undo());
        assert!(!h.can_redo());
    }

    #[test]
    fn undo_then_redo_round_trips() {
        let mut h = History::default();
        h.push(sample());
        let undone = h.undo().unwrap();
        assert_eq!(undone, sample());
        assert!(h.can_redo());
        let redone = h.redo().unwrap();
        assert_eq!(redone, sample());
        assert!(h.can_undo());
    }

    #[test]
    fn new_push_clears_redo() {
        let mut h = History::default();
        h.push(sample());
        h.undo();
        h.push(Command::DeletePage { page: 1 });
        assert!(!h.can_redo());
    }
}
