//! The files a release has that are no track, such as a rip log: a ruled Files heading, then one
//! line per file, a hairline between lines.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, DamageWords, ShownFileSize},
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgeMappingFile, BridgeMappingFileRow, BridgeMappingRole,
};
use bae_gpui_bae_kit_views::{GpuiDivider, Presentations, WindowAction};
use gpui::{
    div, AnyElement, App, Entity, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window,
};

use crate::{
    clipped_rows::ClippedRows,
    form_heading::GpuiFormHeading,
    import_mapping_actions::{OpenDocument, SheetCaptionActions},
    import_sheet_caption::GpuiImportSheetCaption,
    release_file_row::{GpuiReleaseFileRow, ReleaseFileAction},
    source_audition_button::AuditionActions,
};

/// The files a list shows, and what a person can do with them.
#[derive(Clone)]
pub enum ReleaseFileList {
    /// A release's files, among them each sheet that carves no track.
    Release { rows: Rc<[BridgeMappingFileRow]>, sheets: SheetCaptionActions },
    /// The files of a skipped folder but its images, whose audio plays before an import.
    SkippedFolder { files: Rc<[BridgeMappingFile]>, open: OpenDocument, audition: AuditionActions },
}

#[derive(IntoElement)]
pub struct GpuiReleaseFiles {
    pub list: ReleaseFileList,
    pub stack: Entity<Presentations>,
    pub strings: Entity<Strings>,
    pub theme: GpuiTheme,
    /// Off while the release takes no change.
    pub enabled: bool,
}

impl RenderOnce for GpuiReleaseFiles {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let title = text!(self.strings.read(cx), Localizable, "Files").into_owned();
        let heading = GpuiFormHeading { title: title.into(), theme: self.theme };
        let count = self.list.count();
        let lines = Rc::new(self);
        let kinds = lines.clone();
        let rows = ClippedRows::new(
            "release-files",
            count,
            move |row| kinds.list.kind(row),
            move |row| lines.line(row),
        );
        div().flex().flex_col().w_full().gap(ThemeSpace::RELATED).child(heading).child(rows)
    }
}

impl ReleaseFileList {
    fn count(&self) -> usize {
        match self {
            Self::Release { rows, .. } => rows.len(),
            Self::SkippedFolder { files, .. } => files.len(),
        }
    }

    /// The parts of a line that set its height, one bit each: a sheet's caption, a file's Play
    /// button or damage, and the hairline over every line but the first.
    fn kind(&self, row: usize) -> usize {
        let (sheet, play, damaged) = match self {
            Self::Release { rows, .. } => match &rows[row] {
                BridgeMappingFileRow::File { file } => (false, false, is_damaged(file)),
                BridgeMappingFileRow::Sheet { .. } => (true, false, false),
            },
            Self::SkippedFolder { files, .. } => {
                let file = &files[row];
                (false, file.audition.is_some(), is_damaged(file))
            }
        };
        [sheet, play, damaged, row > 0]
            .into_iter()
            .fold(0, |kind, part| 2 * kind + usize::from(part))
    }
}

fn is_damaged(file: &BridgeMappingFile) -> bool {
    matches!(file.role, BridgeMappingRole::DamagedImage | BridgeMappingRole::DamagedAudio { .. })
}

impl GpuiReleaseFiles {
    fn line(self: &Rc<Self>, row: usize) -> AnyElement {
        LineView { files: self.clone(), row }.into_any_element()
    }
}

/// One line of the list, built when it is near what shows.
#[derive(IntoElement)]
struct LineView {
    files: Rc<GpuiReleaseFiles>,
    row: usize,
}

impl RenderOnce for LineView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { files, row } = self;
        match &files.list {
            ReleaseFileList::Release { rows, sheets } => match &rows[row] {
                BridgeMappingFileRow::File { file } => {
                    let open = open_action(file, &sheets.open).map(ReleaseFileAction::Open);
                    ruled(row, files.row(file, open, cx), files.theme, window)
                }
                // A sheet's caption draws its own hairline.
                BridgeMappingFileRow::Sheet { sheet } => GpuiImportSheetCaption {
                    sheet: sheet.clone(),
                    actions: sheets.clone(),
                    stack: files.stack.clone(),
                    strings: files.strings.clone(),
                    theme: files.theme,
                    enabled: files.enabled,
                }
                .into_any_element(),
            },
            ReleaseFileList::SkippedFolder { files: list, open, audition } => {
                let file = &list[row];
                let action = open_action(file, open).map(ReleaseFileAction::Open).or_else(|| {
                    let playable = file.audition.as_ref();
                    playable.map(|file| ReleaseFileAction::Audition(audition.action(file)))
                });
                ruled(row, files.row(file, action, cx), files.theme, window)
            }
        }
    }
}

impl GpuiReleaseFiles {
    fn row(
        &self,
        file: &BridgeMappingFile,
        action: Option<ReleaseFileAction>,
        cx: &App,
    ) -> GpuiReleaseFileRow {
        let strings = self.strings.read(cx);
        GpuiReleaseFileRow {
            id: SharedString::from(format!("release-file-{}", file.file_id)).into(),
            name: file.name.clone().into(),
            size: ShownFileSize::new(file.size).text(strings).into(),
            damage: file.role.damage_line(strings).map(SharedString::from),
            action,
            strings: self.strings.clone(),
            theme: self.theme,
            enabled: self.enabled,
        }
    }
}

/// What a click on a document's row does; other files open nothing.
fn open_action(file: &BridgeMappingFile, open: &OpenDocument) -> Option<WindowAction> {
    matches!(file.role, BridgeMappingRole::Document).then(|| {
        let (open, name, id) = (open.clone(), file.name.clone(), file.file_id.clone());
        Rc::new(move |window: &mut Window, cx: &mut App| open(name.clone(), id.clone(), window, cx))
            as WindowAction
    })
}

/// A file's row under the hairline that parts it from the line before it.
fn ruled(row: usize, line: GpuiReleaseFileRow, theme: GpuiTheme, window: &Window) -> AnyElement {
    let rule = (row > 0).then(|| GpuiDivider::horizontal().element(theme, window));
    div().flex().flex_col().w_full().children(rule).child(line).into_any_element()
}
