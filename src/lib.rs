//! # pdf-app-core
//!
//! Platform-agnostic application core shared by the `pdf-desktop` and
//! `pdf-mobile` Dioxus apps. It owns everything that is *not* window- or
//! OS-specific:
//!
//! - [`session`] — open/close a document, dirty tracking, save bytes.
//! - [`viewport`] — zoom, scroll, page layout, DPR-aware scaling.
//! - [`tools`] — the editor tool state machine.
//! - [`commands`] — undo/redo stack over [`pdf_core`] editor operations.
//! - [`render_service`] — the `pdfpage://` protocol handler + tile/thumb cache.
//! - [`theme`] — the Claude-inspired design tokens (light + dark).
//! - [`components`] — shared Dioxus RSX components (Acrobat-style layout).
//!
//! Both apps depend on [`pdf_core`] as a native Rust crate — there is no WASM
//! and no hand-written FFI on this path. The engine runs in-process on every
//! target (desktop x86_64/aarch64, iOS aarch64, Android aarch64/armv7).
//!
//! The only pixels that leave Rust as an image are the rendered PDF *pages*,
//! delivered to the webview through the [`render_service`] custom protocol.
//! All application chrome is native Dioxus RSX styled with [`theme`].

pub mod commands;
pub mod components;
pub mod render_service;
pub mod session;
pub mod theme;
pub mod tools;
pub mod viewport;

/// Re-export of the underlying engine so apps can depend on one crate.
pub use pdf_core;

/// Crate-wide result alias mirroring the engine's error type.
pub type Result<T> = core::result::Result<T, pdf_core::error::PdfError>;
