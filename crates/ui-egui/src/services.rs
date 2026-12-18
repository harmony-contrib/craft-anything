//! Host-provided services for embedded platforms (e.g. OpenHarmony `FilesPlugin` and `UrlClient`).

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

/// One file-type filter for a host file dialog (`extensions` are lowercase without a leading dot).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDialogFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

impl FileDialogFilter {
    /// Build a filter from a display name and lowercase extension list.
    pub fn new(name: impl Into<String>, extensions: &[&str]) -> Self {
        Self { name: name.into(), extensions: extensions.iter().map(|ext| (*ext).to_owned()).collect() }
    }
}

/// An asynchronous file or folder dialog request for non-blocking hosts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileDialogRequest {
    OpenFile { title: String, filters: Vec<FileDialogFilter>, multiple: bool },
    OpenFolder { title: String },
    SaveFile { title: String, suggested_name: String, filters: Vec<FileDialogFilter> },
}

/// The host's answer to a [`FileDialogRequest`]: picked path(s) (empty when cancelled), or an error message.
pub type FileDialogAnswer = Result<Vec<PathBuf>, String>;

/// Asynchronous file dialog callback polled once per frame without blocking the UI thread.
pub type FileDialogFn = Box<dyn Fn(FileDialogRequest) -> Receiver<FileDialogAnswer>>;

/// Host URL opener callback (e.g. OpenHarmony `UrlClient`).
pub type OpenUrlFn = Box<dyn Fn(&str)>;

/// Optional platform services injected by an embedding host.
#[derive(Default)]
pub struct Services {
    /// Non-blocking file/folder picker service. When set, [`crate::CraftApp::pick`] and
    /// [`crate::CraftApp::export_report`] delegate to it and poll the returned receiver each frame.
    pub file_dialog: Option<FileDialogFn>,
    /// Optional external URL opener. When set, URL opens delegate to it instead of `egui::Context::open_url`.
    pub open_url: Option<OpenUrlFn>,
}
