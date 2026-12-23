use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, DownloadKindWords, ShownFileSize, StatusTone, StorageActionWords},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme,
        ThemeOpacity, ThemeSize, ThemeSpace,
    },
    BridgeDownloadKind, BridgeFileDownload, BridgeFileProblem, BridgeFileUpload, BridgeMessage,
    BridgeReleaseStorageAction, BridgeStorageInspectorFile, BridgeUploadActivity,
    BridgeUploadFileState,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    shot_elements::{shot_selected, shot_text},
    view_work_counter::ViewWorkCounter,
    GpuiItem, StatusGlyph, WindowAction,
};
use bae_gpui_components::LineCut;
use gpui::{
    canvas, div, point, prelude::FluentBuilder, px, AnyElement, App, AppContext, Context, Entity,
    FocusHandle, IntoElement, ParentElement, PathBuilder, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window,
};

use crate::{progress_ring::RING_SIDE, GpuiProgressRing};

/// Gives the ring a row has just made the share of the file in `FilePlace`.
pub type FileShares = Rc<dyn Fn(&FilePlace, &Entity<GpuiProgressRing>, &mut App)>;

/// The height of each row of the file list: a line of body text in the row's padding.
pub(crate) fn file_row_height() -> Pixels {
    GpuiThemeTextStyle::BODY.line_height.expect("body line height") + ThemeSpace::RELATED * 2.
}

/// Where a file's bytes are going, without how far.
#[derive(Clone, PartialEq, Eq)]
pub enum FilePlace {
    Stored,
    Stopped(BridgeFileProblem),
    QueuedUpload,
    QueuedDownload(BridgeDownloadKind),
    Sending { file_id: String },
    Downloading { kind: BridgeDownloadKind, file_id: String },
}

impl FilePlace {
    pub fn of(file: &BridgeStorageInspectorFile) -> Self {
        if let Some(problem) = file.problem {
            return Self::Stopped(problem);
        }
        if let Some(upload) = &file.upload {
            return match upload.state {
                BridgeUploadFileState::Waiting => Self::QueuedUpload,
                BridgeUploadFileState::Uploading => {
                    Self::Sending { file_id: upload.file_id.clone() }
                }
            };
        }
        match &file.download {
            Some(BridgeFileDownload::Waiting { kind }) => Self::QueuedDownload(*kind),
            Some(BridgeFileDownload::Downloading { kind, file_id }) => {
                Self::Downloading { kind: *kind, file_id: file_id.clone() }
            }
            Some(BridgeFileDownload::Done) | None => Self::Stored,
        }
    }

    fn is_moving(&self) -> bool {
        matches!(self, Self::Sending { .. } | Self::Downloading { .. })
    }

    /// What the row's mark says, which leads the row's name.
    fn words(&self, strings: &Strings) -> Option<SharedString> {
        Some(match self {
            Self::Stored => return None,
            Self::Stopped(problem) => problem_words(*problem, strings),
            Self::QueuedUpload => BridgeUploadActivity::Queued.text(strings).into(),
            Self::QueuedDownload(kind) => kind.queued_label(strings).into_owned().into(),
            Self::Sending { .. } => text!(strings, Localizable, "Uploading").into_owned().into(),
            Self::Downloading { kind: BridgeDownloadKind::Pin, .. } => {
                text!(strings, Localizable, "Pinning").into_owned().into()
            }
            Self::Downloading { kind: BridgeDownloadKind::MoveToThisDevice, .. } => {
                BridgeReleaseStorageAction::MoveToThisDevice
                    .transfer_label(strings)
                    .into_owned()
                    .into()
            }
        })
    }
}

/// What a stopped file's mark says: the words of the inspector's notice for the same file.
fn problem_words(problem: BridgeFileProblem, strings: &Strings) -> SharedString {
    match problem {
        BridgeFileProblem::OriginalMissing => {
            text!(strings, Localizable, "Waiting for a file")
        }
        BridgeFileProblem::OriginalChanged => {
            text!(strings, Localizable, "Could not move to the cloud")
        }
    }
    .into_owned()
    .into()
}

/// One file in the storage inspector, on one line: a mark for where its bytes are going, its
/// name and its size.
pub struct GpuiFileRow {
    file: BridgeStorageInspectorFile,
    selected: bool,
    /// The ring of the file being sent or downloaded, with the place it was made for.
    ring: Option<(FilePlace, Entity<GpuiProgressRing>)>,
    shares: FileShares,
    focus: FocusHandle,
    press: WindowAction,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

impl GpuiFileRow {
    /// `press` selects the file.
    pub fn new(
        file: BridgeStorageInspectorFile,
        selected: bool,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        shares: FileShares,
        press: impl Fn(&mut Window, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        let mut row = Self {
            file,
            selected,
            ring: None,
            shares,
            focus: cx.focus_handle(),
            press: Rc::new(press),
            theme,
            strings,
        };
        row.make_ring(cx);
        row
    }

    pub fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    /// The ring while the file is being sent or downloaded.
    pub fn ring(&self) -> Option<&Entity<GpuiProgressRing>> {
        self.ring.as_ref().map(|(_, ring)| ring)
    }

    pub fn show(
        &mut self,
        file: BridgeStorageInspectorFile,
        selected: bool,
        cx: &mut Context<Self>,
    ) {
        if self.file == file && self.selected == selected {
            return;
        }
        self.file = file;
        self.selected = selected;
        self.make_ring(cx);
        cx.notify();
    }

    /// A file on its way has a ring, which keeps its share until the file's place changes.
    fn make_ring(&mut self, cx: &mut Context<Self>) {
        let place = FilePlace::of(&self.file);
        if !place.is_moving() {
            self.ring = None;
        } else if self.ring.as_ref().is_none_or(|(made_for, _)| *made_for != place) {
            let theme = self.theme.clone();
            let ring = cx.new(|cx| GpuiProgressRing::new(theme, cx));
            (self.shares)(&place, &ring, cx);
            self.ring = Some((place, ring));
        }
    }

    fn mark(&self, place: &FilePlace, theme: GpuiTheme, cx: &App) -> Option<AnyElement> {
        match place {
            FilePlace::Stored => None,
            FilePlace::Stopped(problem) => StatusGlyph {
                tone: match problem {
                    BridgeFileProblem::OriginalMissing => StatusTone::Warning,
                    BridgeFileProblem::OriginalChanged => StatusTone::Danger,
                },
                icon: GpuiThemeIcon {
                    size: GpuiThemeTextStyle::BODY.size,
                    weight: GpuiThemeTextStyle::BODY.weight,
                },
                muted: false,
                label: None,
            }
            .element(theme, cx),
            FilePlace::QueuedUpload | FilePlace::QueuedDownload(_) => {
                Some(queued_mark(theme).into_any_element())
            }
            FilePlace::Sending { .. } | FilePlace::Downloading { .. } => self.ring().map(|ring| {
                let size = StyleRefinement::default().size(RING_SIDE);
                ring.clone().cached(size).into_any_element()
            }),
        }
    }
}

impl Render for GpuiFileRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let place = FilePlace::of(&self.file);
        let mark = self.mark(&place, theme, cx);
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let size = ShownFileSize::new(self.file.file_size).text(strings);
        let name: SharedString = self.file.original_filename.clone().into();
        let words = place.words(strings);
        let separator = text!(strings, Core, "core.label.list_separator");
        let spoken: SharedString = [words.as_deref(), Some(name.as_ref()), Some(size.as_str())]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(&separator)
            .into();
        let help: SharedString = match (self.file.problem, &self.file.upload) {
            (Some(problem), _) => problem_words(problem, strings),
            (None, Some(BridgeFileUpload { pending: Some(pending), .. })) => {
                let reason = BridgeMessage { key: pending.reason.key.clone(), args: Vec::new() };
                strings.message(&reason).into_owned().into()
            }
            _ => name.clone(),
        };
        let name_color = match place {
            FilePlace::Stored | FilePlace::Stopped(_) => theme.color(GpuiThemeColor::TEXT_PRIMARY),
            FilePlace::QueuedUpload | FilePlace::QueuedDownload(_) => {
                theme.color(GpuiThemeColor::TEXT_SECONDARY)
            }
            FilePlace::Sending { .. } | FilePlace::Downloading { .. } => theme.accent(),
        };
        let content = div()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_overflow(LineCut::FileName.overflow())
            .text_color(name_color)
            .child(shot_text(name, cx));
        let item = GpuiItem {
            lead: mark,
            trail: Some(
                div()
                    .font(GpuiThemeTextStyle::BODY.tabular_font())
                    .child(shot_text(size, cx))
                    .into_any_element(),
            ),
            ..GpuiItem::new(content.into_any_element())
        }
        .element(theme, direction);
        let row = item
            .h(file_row_height())
            .w_full()
            .py(ThemeSpace::RELATED)
            .px(ThemeSpace::EDGE)
            .when(self.selected, |row| row.bg(theme.accent().opacity(ThemeOpacity::TINT)));
        let control =
            Control::new(SharedString::from(format!("file:{}", self.file.id)), spoken, &self.focus);
        let mut view = control.element(row, Role::Button, theme);
        if self.selected {
            view = view.aria_selected(true);
        }
        let view = view.tooltip(help_tip(help, theme));
        let press = self.press.clone();
        let button = control.pressed_button(view, false, move |window, cx| press(window, cx), cx);
        if self.selected {
            shot_selected(button, cx)
        } else {
            button
        }
    }
}

/// The dashed circle of a file that waits its turn.
fn queued_mark(theme: GpuiTheme) -> impl IntoElement {
    let color = theme.color(GpuiThemeColor::TEXT_SECONDARY);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let scale = bounds.size.width / RING_SIDE;
            let radius = px(6. * scale);
            let center = bounds.center();
            let radii = point(radius, radius);
            let (top, bottom) = (center - point(px(0.), radius), center + point(px(0.), radius));
            let mut path =
                PathBuilder::stroke(px(1.75 * scale)).dash_array(&[px(2. * scale), px(2. * scale)]);
            path.move_to(top);
            path.arc_to(radii, px(0.), false, true, bottom);
            path.arc_to(radii, px(0.), false, true, top);
            window.paint_path(path.build().expect("two half circles form a path"), color);
        },
    )
    .size(ThemeSize::LEAD)
    .flex_none()
}
