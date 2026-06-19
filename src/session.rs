//! Document session — the in-memory state of one open PDF.
//!
//! A [`Session`] owns the original bytes, the parsed [`pdf_core`] document for
//! read-only queries (page count, page sizes, search, outline) and, once the
//! user starts editing, a [`pdf_core::editor::PdfEditor`] for write-back.
//!
//! The session is deliberately UI-framework-agnostic: it holds no Dioxus
//! signals. The app wraps it in a `Signal<Session>` (or equivalent) and reacts
//! to its `revision` counter, which bumps on every mutation so views can
//! invalidate cached page renders.

use pdf_core::editor::PdfEditor;
use pdf_core::parser::objects::PdfDocument;

use crate::Result;

/// One open PDF document and its edit state.
pub struct Session {
    /// File name shown in the title bar (no path — privacy on mobile).
    pub display_name: String,
    /// Original on-disk bytes. Needed for incremental (`save_append`) saves.
    original_bytes: Vec<u8>,
    /// Parsed read-only view. Always present.
    doc: PdfDocument,
    /// Lazily-created editor. `Some` once the user makes a change.
    editor: Option<PdfEditor>,
    /// Page count, cached at open time.
    page_count: usize,
    /// True when there are uncommitted edits.
    dirty: bool,
    /// Monotonic counter bumped on every mutation; views watch it to know when
    /// to re-render a page (render caches key on `(revision, page, scale)`).
    revision: u64,
}

impl Session {
    /// Open a PDF from raw bytes for viewing.
    ///
    /// # Parameters
    /// - `display_name`: the file name to show in the UI.
    /// - `bytes`: the complete PDF file contents.
    ///
    /// # Returns
    /// A read-only session, or a [`pdf_core::error::PdfError`] if the bytes are
    /// not a valid PDF. Use [`Session::open_with_password`] for encrypted files.
    pub fn open(display_name: impl Into<String>, bytes: Vec<u8>) -> Result<Self> {
        let doc = PdfDocument::parse(bytes.clone())?;
        let page_count = doc.page_count()?;
        Ok(Self {
            display_name: display_name.into(),
            original_bytes: bytes,
            doc,
            editor: None,
            page_count,
            dirty: false,
            revision: 0,
        })
    }

    /// Open a password-protected PDF from raw bytes.
    ///
    /// # Parameters
    /// - `display_name`: the file name to show in the UI.
    /// - `bytes`: the complete encrypted PDF file contents.
    /// - `password`: the user or owner password.
    ///
    /// # Returns
    /// A read-only session, or an error if the password is wrong or the file is
    /// malformed.
    pub fn open_with_password(
        display_name: impl Into<String>,
        bytes: Vec<u8>,
        password: &[u8],
    ) -> Result<Self> {
        let doc = PdfDocument::parse_with_password(bytes.clone(), password)?;
        let page_count = doc.page_count()?;
        Ok(Self {
            display_name: display_name.into(),
            original_bytes: bytes,
            doc,
            editor: None,
            page_count,
            dirty: false,
            revision: 0,
        })
    }

    /// Number of pages in the document.
    pub fn page_count(&self) -> usize {
        self.page_count
    }

    /// Page size in PDF points as `(width, height)` from the page MediaBox.
    ///
    /// # Parameters
    /// - `page_index`: zero-based page number.
    pub fn page_size(&self, page_index: usize) -> Result<(f64, f64)> {
        use pdf_core::document::catalog::Catalog;
        use pdf_core::document::page::Page;
        let catalog = Catalog::from_document(&self.doc)?;
        let page_dict = catalog.get_page_dict(&self.doc, page_index)?;
        let page = Page::from_dict(&self.doc, &page_dict)?;
        Ok((page.media_box.width(), page.media_box.height()))
    }

    /// Borrow the read-only parsed document (for search, outline, rendering).
    pub fn document(&self) -> &PdfDocument {
        &self.doc
    }

    /// The display name of the open file.
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Whether the document has uncommitted edits.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// The current revision counter. Bumps on every mutation.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Borrow the editor mutably, creating it on first edit.
    ///
    /// Callers that mutate the document should go through [`Session::edit`] so
    /// that `dirty` and `revision` are updated consistently.
    fn editor_mut(&mut self) -> Result<&mut PdfEditor> {
        match self.editor {
            Some(ref mut editor) => Ok(editor),
            None => {
                // `Option::insert` returns `&mut T` without an unwrap/expect,
                // satisfying the no-panic rule.
                let editor = PdfEditor::open(self.original_bytes.clone())?;
                Ok(self.editor.insert(editor))
            }
        }
    }

    /// Run a mutation against the editor, marking the session dirty and bumping
    /// the revision counter on success.
    ///
    /// # Parameters
    /// - `f`: a closure receiving the [`PdfEditor`]; perform one logical edit.
    ///
    /// # Returns
    /// Whatever the closure returns, or the first error it raises (in which case
    /// the session is left unchanged).
    pub fn edit<T>(&mut self, f: impl FnOnce(&mut PdfEditor) -> Result<T>) -> Result<T> {
        let out = {
            let editor = self.editor_mut()?;
            f(editor)?
        };
        self.dirty = true;
        self.revision += 1;
        Ok(out)
    }

    /// Serialise the current document to PDF bytes.
    ///
    /// Uses an incremental (`save_append`) write when an editor exists, which
    /// preserves the original bytes and appends a new revision — fast and
    /// signature-friendly. When nothing has been edited, returns the original
    /// bytes unchanged.
    ///
    /// # Returns
    /// The saved PDF as a byte vector. After a successful save the session is
    /// marked clean.
    pub fn save(&mut self) -> Result<Vec<u8>> {
        let bytes = match self.editor.as_mut() {
            Some(editor) => editor.save_append(&self.original_bytes)?,
            None => self.original_bytes.clone(),
        };
        self.dirty = false;
        Ok(bytes)
    }
}
