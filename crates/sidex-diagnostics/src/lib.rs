#![forbid(unsafe_code)]
#![warn(clippy::pedantic)]
#![doc = include_str!("../README.md")]
//!
//! ## Diagnostics
//!
//! *Diagnostics* such as errors, warnings, or hints are represented by [`Diagnostic`].
//! Every such diagnostic consists of a message and a severity ([`Severity`]) which is
//! either [`Error`][Severity::Error], [`Warning`][Severity::Warning], or
//! [`Hint`][Severity::Hint]. In addition, diagnostics track:
//!
//! - The [`Location`] where they have been created (useful for debugging).
//! - An optional [`ir::Span`] indicating the primary source span the diagnostic is about.
//! - A list of [labels][Label] indicating contextual source spans the diagnostic is
//!   about.
//! - An optional help message with additional information.
//!
//! Here is an example for the creation of an error diagnostic:
//!
//! ```
//! # use sidex_diagnostics::Diagnostic;
//! Diagnostic::error("This is a custom error message!")
//!     .with_help("Try X instead of Y.");
//! ```
//!
//! For convenience, diagnostics can also be created from any [`Error`][std::error::Error]
//! with the [`Into`] conversion trait. In particular, this enables the usage of `?` to
//! turn arbitrary errors which may occur into diagnostics. Note that unless explicitly
//! set, the resulting diagnostics do not have a primary source span. In fact, they
//! represent an error independent of any Sidex source file.
//!
//!
//! ## Emitting Diagnostics
//!
//! Diagnostics are *emitted* with the [`emit`][Diagnostic::emit] method. Emitting
//! requires an active *diagnostic context* ([`DiagnosticCtx`]). A diagnostic context is
//! responsible for collecting multiple diagnostics. Here is an example:
//!
//! ```
//! # use sidex_diagnostics::{Diagnostic, DiagnosticCtx};
//! let ctx = DiagnosticCtx::new();
//! ctx.exec(|| Diagnostic::error("This is a custom error message!").emit());
//! assert_eq!(ctx.report().diagnostics().count(), 1);
//! ```
//!
//! Merely creating a diagnostic will do nothing if the diagnostic is not emitted. Among
//! other things, this means that intermittent error diagnostics can be handled as usual
//! via [`Result`] without them being collected and displayed.
//!
//! Trying to emit a diagnostic outside of an active diagnostic context will panic.
//!
//! Most functionality of Sidex assumes to be executed in an active diagnostic context.
//!
//!
//! ## Reports
//!
//! To display diagnostics, a *report* ([`Report`]) is produced from a context with the
//! [`report`][DiagnosticCtx::report] method.
//!
//! A report can then be rendered to the standard error output using its
//! [`eprint`][Report::eprint] method.

use std::error::Error;
use std::fmt;
use std::io;
use std::panic::Location;
use std::sync::Mutex;

use scoped_tls::scoped_thread_local;
use sidex_ir as ir;

mod render;

scoped_thread_local!(
    /// Scoped thread-local storage for the active diagnostic context.
    static CTX: DiagnosticCtx
);

/// A *diagnostic context* for collecting diagnostics.
#[derive(Default)]
pub struct DiagnosticCtx {
    /// The diagnostics emitted so far.
    diagnostics: Mutex<Vec<Diagnostic>>,
}

impl DiagnosticCtx {
    /// Creates a new diagnostic context.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Executes the given *closure* within this diagnostic context.
    pub fn exec<R, C: FnOnce() -> R>(&self, closure: C) -> R {
        CTX.set(self, closure)
    }

    /// Turns the context into a report.
    ///
    /// # Panics
    ///
    /// Panics if another thread panicked while emitting a diagnostic.
    pub fn report(self) -> Report {
        Report {
            diagnostics: self.diagnostics.into_inner().expect(LOCK_INVARIANT),
        }
    }

    /// Adds a diagnostic to the context.
    fn emit(&self, diagnostic: Diagnostic) -> DiagnosticIdx {
        let mut diagnostics = self.diagnostics.lock().expect(LOCK_INVARIANT);
        diagnostics.push(diagnostic);
        DiagnosticIdx(diagnostics.len() - 1)
    }
}

/// Reason why locking the diagnostics of a context succeeds.
const LOCK_INVARIANT: &str = "no code panics while holding the lock";

/// A *diagnostic report* is a collection of diagnostics.
///
/// Note that a report can only be created via a diagnostic context.
#[derive(Debug)]
pub struct Report {
    diagnostics: Vec<Diagnostic>,
}

impl Report {
    /// The diagnostics of the report.
    pub fn diagnostics(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter()
    }

    /// Indicates whether there has been an error.
    #[must_use]
    pub fn has_error(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }

    /// Prints the report on the standard error output.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to the standard error output fails.
    pub fn eprint(&self, sources: &[ir::Source]) -> io::Result<()> {
        self.write_to(sources, io::stderr())
    }

    /// Prints the report on the standard output.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to the standard output fails.
    pub fn print(&self, sources: &[ir::Source]) -> io::Result<()> {
        self.write_to(sources, io::stdout())
    }

    /// Writes the complete report to the given *writer*.
    fn write_to<W: io::Write>(&self, sources: &[ir::Source], mut writer: W) -> io::Result<()> {
        let mut cache = render::Cache::new(sources);
        for diagnostic in self.diagnostics() {
            render::render(&mut cache, diagnostic, &mut writer)?;
        }
        Ok(())
    }
}

/// A *diagnostic index* uniquely identifying a diagnostic in a diagnostic context.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DiagnosticIdx(usize);

impl From<Diagnostic> for DiagnosticIdx {
    fn from(diagnostic: Diagnostic) -> Self {
        diagnostic.emit()
    }
}

impl Error for DiagnosticIdx {}

impl fmt::Display for DiagnosticIdx {
    /// Formats the diagnostic if its context is active, or else the raw index.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !CTX.is_set() {
            return fmt::Debug::fmt(self, f);
        }
        CTX.with(|ctx| {
            let diagnostics = ctx.diagnostics.lock().expect(LOCK_INVARIANT);
            fmt::Display::fmt(&diagnostics[self.0], f)
        })
    }
}

/// A *diagnostic severity* indicating the severity of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Severity {
    /// The diagnostic is an error.
    Error,
    /// The diagnostic is a warning.
    Warning,
    /// The diagnostic is a hint.
    Hint,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// A *diagnostic* with a *severity* and a *message*.
#[derive(Debug)]
pub struct Diagnostic {
    /// The diagnostic severity.
    severity: Severity,
    /// The diagnostic message.
    message: String,
    /// The location where the diagnostic has been created.
    created_at: Location<'static>,
    /// The primary source span the diagnostic is about.
    span: Option<ir::Span>,
    /// Labels indicating contextual source spans the diagnostic is about.
    labels: Vec<Label>,
    /// An optional help message.
    help: Option<String>,
}

impl Diagnostic {
    /// Creates a new diagnostic with the given *severity* and *message*.
    #[must_use]
    #[track_caller]
    pub fn new<M: Into<String>>(severity: Severity, message: M) -> Self {
        Self {
            severity,
            message: message.into(),
            created_at: *Location::caller(),
            span: None,
            labels: Vec::new(),
            help: None,
        }
    }

    /// The severity of the diagnostic.
    #[must_use]
    pub fn severity(&self) -> Severity {
        self.severity
    }

    /// The message of the diagnostic.
    #[must_use]
    pub fn message(&self) -> &str {
        self.message.as_str()
    }

    /// Indicates whether the diagnostic is an error.
    #[must_use]
    pub fn is_error(&self) -> bool {
        matches!(self.severity, Severity::Error)
    }

    /// Creates a new error diagnostic with the given *message*.
    #[must_use]
    #[track_caller]
    pub fn error<M: Into<String>>(message: M) -> Self {
        Self::new(Severity::Error, message)
    }

    /// Creates a new warning diagnostic with the given *message*.
    #[must_use]
    #[track_caller]
    pub fn warning<M: Into<String>>(message: M) -> Self {
        Self::new(Severity::Warning, message)
    }

    /// Creates a new hint diagnostic with the given *message*.
    #[must_use]
    #[track_caller]
    pub fn hint<M: Into<String>>(message: M) -> Self {
        Self::new(Severity::Hint, message)
    }

    /// The span of the diagnostic.
    #[must_use]
    pub fn span(&self) -> Option<&ir::Span> {
        self.span.as_ref()
    }

    /// Sets the span of the diagnostic.
    pub fn set_span(&mut self, span: Option<ir::Span>) {
        self.span = span;
    }

    /// Sets the span of the diagnostic.
    #[must_use]
    pub fn with_span(mut self, span: Option<ir::Span>) -> Self {
        self.set_span(span);
        self
    }

    /// Sets the span of the diagnostic and, if there is one, labels it with
    /// the given *message*.
    ///
    /// Definitions of programmatically generated schemas have no span.
    #[must_use]
    pub fn with_labeled_span<M: Into<String>>(self, span: Option<ir::Span>, message: M) -> Self {
        match span {
            Some(span) => {
                self.with_span(Some(span.clone()))
                    .with_label(Label::new(span, message))
            }
            None => self,
        }
    }

    /// Adds a label to the diagnostic.
    pub fn add_label(&mut self, label: Label) {
        self.labels.push(label);
    }

    /// Adds a label to the diagnostic.
    #[must_use]
    pub fn with_label(mut self, label: Label) -> Self {
        self.add_label(label);
        self
    }

    /// Sets the help message of the diagnostic.
    #[must_use]
    pub fn with_help<M: Into<String>>(mut self, message: M) -> Self {
        self.help = Some(message.into());
        self
    }

    /// Emits the diagnostic in the active diagnostic context.
    ///
    /// # Panics
    ///
    /// This function panics when called outside of a diagnostic context.
    #[track_caller]
    #[allow(clippy::must_use_candidate)]
    pub fn emit(self) -> DiagnosticIdx {
        assert!(
            CTX.is_set(),
            "Cannot emit diagnostic outside of diagnostic context!"
        );
        CTX.with(|ctx| ctx.emit(self))
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.severity, self.message)
    }
}

impl<E: 'static + Send + Sync + Error> From<E> for Diagnostic {
    #[track_caller]
    fn from(error: E) -> Self {
        Self::error(error.to_string())
    }
}

// `?` converts only once, so it cannot go through `Diagnostic` to the boxed error
// type of `Result`.
impl<E: 'static + Send + Sync + Error> From<E> for Box<Diagnostic> {
    #[track_caller]
    fn from(error: E) -> Self {
        Box::new(Diagnostic::from(error))
    }
}

/// A *diagnostic label* with a source span and a message.
#[derive(Debug)]
pub struct Label {
    /// The source span.
    span: ir::Span,
    /// The message.
    message: String,
}

impl Label {
    /// Creates a new label.
    #[must_use]
    pub fn new<M: Into<String>>(span: ir::Span, message: M) -> Self {
        Self {
            span,
            message: message.into(),
        }
    }

    /// The span of the label.
    #[must_use]
    pub fn span(&self) -> &ir::Span {
        &self.span
    }

    /// The message of the label.
    #[must_use]
    pub fn message(&self) -> &str {
        self.message.as_str()
    }
}

/// A result type with a boxed [`Diagnostic`] as error type.
///
/// Boxing keeps the `Result` small, although a diagnostic carries spans, labels,
/// and a help message.
pub type Result<T> = std::result::Result<T, Box<Diagnostic>>;
