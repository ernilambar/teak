//! A file's text and the state that belongs to the file rather than to the way
//! it is shown.
//!
//! A [`Document`] owns the editor entity — the buffer, its undo history and the
//! language — plus the path, the language choice, the on-disk format and the
//! bookkeeping that keeps saving honest: whether it is dirty, when the file was
//! last read, and whether it moved or vanished under the buffer.
//!
//! A [`super::tabs::OpenTab`] is a *view* of a document: its preview, its Find
//! Results rows and the subscriptions that tie it to this window. Splitting the
//! two is what keeps a tab's presentation from owning the file's state, and it
//! is the seam a second view (a column, a diff tab) will sit on.
//!
//! Why one document per tab, for now: gpui-component's `EditorState` is both the
//! text and the selection, and its undo history lives inside it. Two views of
//! one file that each had their own caret would need a buffer shared below that
//! entity, which the engine does not expose. Until then a second view of a path
//! shares this document's `EditorState` (and therefore its caret), so tabs that
//! show the same file within a window are deduplicated rather than duplicated.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use gpui_kit::base::input::{
    GutterDecoration, GutterDecorationCollection, LineDecoration, LineDecorationCollection,
    LineDecorationProvider,
};
use gpui_kit::component::input::EditorState;
use gpui_kit::{App, Entity, SharedString};

use super::files::TextFormat;
use super::line_change_background;
use crate::git::LineKind;

/// A file as the editor knows it, independent of the tab showing it.
pub(super) struct Document {
    pub(super) path: Option<PathBuf>,
    pub(super) title: SharedString,
    pub(super) language: SharedString,
    /// True when the language was picked in the status bar, so saving or
    /// renaming must not re-derive it from the file extension.
    pub(super) language_override: bool,
    pub(super) dirty: bool,
    /// The file's modification time when last read or written, compared on
    /// activation and before saving to spot edits made by other programs.
    pub(super) disk_modified: Option<SystemTime>,
    /// A later on-disk version the user chose to keep the buffer over. Compared
    /// only to stop the same change asking again; saving still warns, because
    /// [`Self::disk_modified`] stays behind.
    pub(super) dismissed_disk_change: Option<SystemTime>,
    /// True when the file is gone from disk while the buffer still holds its
    /// text. The tab marks itself and saving asks before writing it back.
    pub(super) deleted_on_disk: bool,
    /// The device and inode of the file when last read or written, so a path
    /// spelled another way (a symlink, another case) finds this document.
    file_id: Option<(u64, u64)>,
    pub(super) format: TextFormat,
    /// The buffer and its undo history. A view renders this entity; it does not
    /// own it.
    pub(super) editor: Entity<EditorState>,
    /// The changed-line marks under the gutter, created the first time git has
    /// something to say about this file. The editor reserves the gutter strip
    /// while a collection exists, so every file git has looked at keeps the
    /// same gutter width, marked or not.
    gutter: Option<GutterDecorationCollection>,
    /// The changed-line backgrounds across whole rows, created alongside the
    /// gutter the first time git has something to say about this file. Unlike
    /// the gutter strip, a collection is only worth creating once there is a
    /// line to paint; an empty provider clears the bands.
    line_decorations: Option<LineDecorationCollection>,
}

/// Supplies the changed-line backgrounds an editor paints.
///
/// The editor asks on every frame for the visible rows only, so the provider
/// turns that window into a slice of the sorted rows rather than walking a
/// large file's marks. Colors come from `cx`, so a theme switch repaints.
struct GitLineBackgrounds {
    /// Zero-based buffer rows with the change they carry, in ascending order.
    rows: Rc<Vec<(usize, LineKind)>>,
}

impl LineDecorationProvider for GitLineBackgrounds {
    fn line_decorations(&self, rows: Range<usize>, cx: &App) -> Vec<LineDecoration> {
        let start = self.rows.partition_point(|(row, _)| *row < rows.start);
        let end = self.rows.partition_point(|(row, _)| *row < rows.end);
        self.rows[start..end]
            .iter()
            .map(|(row, kind)| {
                LineDecoration::new(*row).with_background(line_change_background(*kind, cx))
            })
            .collect()
    }
}

impl Document {
    pub(super) fn new(
        path: Option<PathBuf>,
        title: SharedString,
        language: SharedString,
        format: TextFormat,
        editor: Entity<EditorState>,
    ) -> Self {
        let disk_modified = path.as_deref().and_then(super::files::modified_time);
        let file_id = path.as_deref().and_then(crate::paths::file_id);
        Self {
            path,
            title,
            language,
            language_override: false,
            dirty: false,
            disk_modified,
            dismissed_disk_change: None,
            deleted_on_disk: false,
            file_id,
            format,
            editor,
            gutter: None,
            line_decorations: None,
        }
    }

    /// The changed-line ranges the gutter currently marks, for tests.
    #[cfg(test)]
    pub(super) fn gutter_ranges(&self, cx: &App) -> Vec<std::ops::Range<usize>> {
        self.gutter
            .as_ref()
            .map(|gutter| gutter.get_ranges(cx))
            .unwrap_or_default()
    }

    /// Replaces the changed-line marks under the gutter, creating its collection
    /// on first use. An empty list empties the marks and keeps the strip, so
    /// line numbers do not shift when a file is saved back to `HEAD`.
    pub(super) fn set_gutter(&mut self, marks: Vec<GutterDecoration>, cx: &mut App) {
        if let Some(gutter) = self.gutter.clone() {
            gutter.set(marks, cx);
            return;
        }
        let gutter = self.editor.update(cx, |state, cx| {
            state.create_gutter_decorations_collection(marks, cx)
        });
        self.gutter = Some(gutter);
    }

    /// Replaces the changed-line backgrounds across whole rows, creating the
    /// collection on first use. Empty `rows` clears the bands and keeps the
    /// collection, so a save back to `HEAD` leaves nothing to repaint.
    pub(super) fn set_line_decorations(&mut self, rows: Vec<(usize, LineKind)>, cx: &mut App) {
        let Some(decorations) = self.line_decorations.clone() else {
            // Nothing to paint yet: a provider with no rows costs a frame
            // lookup per render and buys nothing, so create it when there is
            // something to show.
            if rows.is_empty() {
                return;
            }
            let provider = Rc::new(GitLineBackgrounds {
                rows: Rc::new(rows),
            });
            let decorations = self.editor.update(cx, |state, cx| {
                state.create_line_decorations_collection(provider, cx)
            });
            self.line_decorations = Some(decorations);
            return;
        };
        decorations.set_provider(
            Rc::new(GitLineBackgrounds {
                rows: Rc::new(rows),
            }),
            cx,
        );
    }

    pub(super) fn editor_id(&self) -> gpui_kit::EntityId {
        self.editor.entity_id()
    }

    /// The identity recorded for the file, for matching other spellings of it.
    pub(super) fn file_id(&self) -> Option<(u64, u64)> {
        self.file_id
    }

    /// The path as a plain `&Path`, for the many places that only compare it.
    pub(super) fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Re-derives the title and, unless the user chose one, the language after
    /// the file moved. `first_line` is the buffer's first line, which the
    /// language heuristic reads.
    pub(super) fn moved_to(&mut self, path: PathBuf, first_line: &str) {
        self.title = crate::paths::file_name(&path).into();
        if !self.language_override {
            self.language = crate::language::language_for(&path, first_line);
        }
        self.path = Some(path);
    }

    /// Takes the state a successful read or write leaves behind: the buffer is
    /// now what the disk holds.
    pub(super) fn synced_with_disk(&mut self, modified: Option<SystemTime>, format: TextFormat) {
        self.disk_modified = modified;
        // A save renames a new file into place, so the inode changes with it.
        self.file_id = self.path().and_then(crate::paths::file_id);
        self.dismissed_disk_change = None;
        self.deleted_on_disk = false;
        self.format = format;
    }

    /// True when saving this document would overwrite bytes the editor could
    /// not decode, which only matters while it still names that same path.
    pub(super) fn would_lose_bytes_to(&self, path: &Path) -> bool {
        self.format.lossy && self.path() == Some(path)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::SystemTime;

    use gpui_kit::component::input::EditorState;
    use gpui_kit::{AppContext as _, TestAppContext};

    use super::Document;
    use crate::app::files::TextFormat;
    use crate::app::test_support::open_app;

    fn document(cx: &mut TestAppContext, path: Option<&str>) -> Document {
        let (handle, _app) = open_app(cx);
        let editor = cx
            .update_window(handle, |_, window, cx| {
                cx.new(|cx| EditorState::new(window, cx))
            })
            .unwrap();
        Document::new(
            path.map(PathBuf::from),
            "untitled".into(),
            "Plain Text".into(),
            TextFormat::default(),
            editor,
        )
    }

    /// A synced document forgets the deletion and dismissal of the version it
    /// replaced, and adopts the format it was read in.
    #[gpui_kit::test]
    async fn syncing_with_disk_forgets_a_previous_conflict(cx: &mut TestAppContext) {
        let mut doc = document(cx, None);
        doc.deleted_on_disk = true;
        doc.dismissed_disk_change = Some(SystemTime::UNIX_EPOCH);
        let crlf = TextFormat {
            crlf: true,
            ..TextFormat::default()
        };

        doc.synced_with_disk(Some(SystemTime::UNIX_EPOCH), crlf);

        assert!(!doc.deleted_on_disk);
        assert_eq!(doc.dismissed_disk_change, None);
        assert!(doc.format.crlf);
        assert_eq!(doc.disk_modified, Some(SystemTime::UNIX_EPOCH));
    }

    /// A language picked in the status bar outlives a rename; otherwise the
    /// new extension decides.
    #[gpui_kit::test]
    async fn a_rename_keeps_the_chosen_language(cx: &mut TestAppContext) {
        let mut doc = document(cx, Some("/tmp/notes.txt"));
        doc.language_override = true;
        doc.language = "Markdown".into();

        doc.moved_to(PathBuf::from("/tmp/notes.py"), "");

        assert_eq!(doc.language.as_ref(), "Markdown");
        assert_eq!(doc.title.as_ref(), "notes.py");
        assert_eq!(doc.path(), Some(std::path::Path::new("/tmp/notes.py")));
    }

    #[gpui_kit::test]
    async fn a_rename_rederives_an_automatic_language(cx: &mut TestAppContext) {
        let mut doc = document(cx, Some("/tmp/notes.txt"));
        assert_eq!(doc.language.as_ref(), "Plain Text");

        doc.moved_to(PathBuf::from("/tmp/main.rs"), "fn main() {}");

        assert_eq!(doc.language.as_ref(), "Rust");
    }

    /// Overwriting undecodable bytes is only a risk for the file they came
    /// from; Save As elsewhere loses nothing.
    #[gpui_kit::test]
    async fn losing_bytes_depends_on_the_path(cx: &mut TestAppContext) {
        let mut doc = document(cx, Some("/tmp/broken.txt"));
        doc.format = TextFormat {
            lossy: true,
            ..TextFormat::default()
        };

        assert!(doc.would_lose_bytes_to(std::path::Path::new("/tmp/broken.txt")));
        assert!(!doc.would_lose_bytes_to(std::path::Path::new("/tmp/copy.txt")));
    }
}
