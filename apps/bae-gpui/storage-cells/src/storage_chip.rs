//! What a release's storage column says, with a chip for files on the move.

use std::any::Any;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, LocalizedFailure, StorageActionWords, StorageWords},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        AppearanceColor, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeOpacity,
        ThemeRadius, ThemeSpace,
    },
    BridgeAwaitedOriginal, BridgeDownloadEntryStep, BridgeDownloadKind, BridgeError,
    BridgeOtherDevice, BridgeReleaseStorageAction, BridgeStorageRowStatus,
    BridgeUnavailableOriginals, BridgeUploadStep, LibraryHome,
};
use bae_gpui_bae_kit_store::{
    DownloadStore, FastValueArrival, FastValueGlide, LatestSource, OutboxStore,
};
use bae_gpui_bae_kit_views::{
    control::help_tip, line_width, shot_elements::shown_text, view_work_counter::ViewWorkCounter,
    GlideFrames,
};
use gpui::{
    canvas, div, fill, point, prelude::FluentBuilder, px, size, App, Bounds, ContentMask, Context,
    Div, Empty, Entity, InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Window,
};

/// The stores a chip follows and what it draws with.
#[derive(Clone)]
pub struct StorageChipParts {
    pub outbox: Entity<OutboxStore>,
    pub downloads: Entity<DownloadStore>,
    /// Where the library is kept, which a release there is named by.
    pub home: Entity<LibraryHome>,
    pub strings: Entity<Strings>,
    pub theme: Entity<GpuiWindowTheme>,
}

/// A release's storage as its row or its album page states it.
#[derive(Clone, Copy)]
pub struct StorageChipRelease<'a> {
    pub release_id: &'a str,
    pub status: &'a BridgeStorageRowStatus,
    /// Whether a change on its way names what it does, as a release's storage sheet does.
    pub long: bool,
}

/// What the chip shows of a release, without its words, which follow the language.
#[derive(Clone, PartialEq)]
enum Face {
    Word(Word),
    Transfer { release: String, transfer: Transfer, long: bool },
}

/// A word for a state that stands still.
#[derive(Clone, PartialEq)]
enum Word {
    /// This computer keeps the library and has the files.
    ThisComputer,
    /// This computer keeps the library and can't read these originals.
    Unavailable(BridgeUnavailableOriginals),
    /// This device alone has the audio.
    OtherDevice(BridgeOtherDevice),
    Local,
    Pinned,
    /// Where the library is kept.
    Home,
    Queued,
    QueuedToUpload,
    QueuedDownload(BridgeDownloadKind),
    /// The upload waits for this file.
    Waiting(String),
    /// The pin waits for this original on the computer that keeps the library.
    WaitingForOriginal(BridgeAwaitedOriginal),
    Error(Failure),
}

/// What failed, as the help tag of *Error* says it.
#[derive(Clone, PartialEq)]
enum Failure {
    /// The error a download failed with, whose line the tag says.
    Download(BridgeError),
    /// The file whose original changed, which stopped the move to the cloud.
    Changed(String),
}

#[derive(Clone, Copy, PartialEq)]
enum Transfer {
    Upload,
    Pin,
    MoveToThisDevice,
}

impl Face {
    fn of(release: StorageChipRelease) -> Self {
        let transfer = |transfer| Self::Transfer {
            release: release.release_id.to_owned(),
            transfer,
            long: release.long,
        };
        let queued_download = |kind| match release.long {
            true => Self::Word(Word::QueuedDownload(kind)),
            false => Self::Word(Word::Queued),
        };
        match release.status {
            BridgeStorageRowStatus::DownloadFailed { error }
            | BridgeStorageRowStatus::MoveToThisDeviceFailed { error } => {
                Self::Word(Word::Error(Failure::Download(error.clone())))
            }
            BridgeStorageRowStatus::MoveFailed { file_name } => {
                Self::Word(Word::Error(Failure::Changed(file_name.clone())))
            }
            BridgeStorageRowStatus::Uploading {
                step: BridgeUploadStep::WaitingForFile { file_name },
            } if !release.long => Self::Word(Word::Waiting(file_name.clone())),
            BridgeStorageRowStatus::Uploading { step: BridgeUploadStep::Sending } => {
                transfer(Transfer::Upload)
            }
            BridgeStorageRowStatus::Uploading {
                step: BridgeUploadStep::Queued | BridgeUploadStep::WaitingForFile { .. },
            } => match release.long {
                true => Self::Word(Word::QueuedToUpload),
                false => Self::Word(Word::Queued),
            },
            BridgeStorageRowStatus::Pinning { step: BridgeDownloadEntryStep::Queued } => {
                queued_download(BridgeDownloadKind::Pin)
            }
            BridgeStorageRowStatus::MovingToThisDevice {
                step: BridgeDownloadEntryStep::Queued,
            } => queued_download(BridgeDownloadKind::MoveToThisDevice),
            BridgeStorageRowStatus::Pinning { step: BridgeDownloadEntryStep::Running } => {
                transfer(Transfer::Pin)
            }
            BridgeStorageRowStatus::MovingToThisDevice {
                step: BridgeDownloadEntryStep::Running,
            } => transfer(Transfer::MoveToThisDevice),
            BridgeStorageRowStatus::WaitingToPin { original } => {
                Self::Word(Word::WaitingForOriginal(original.clone()))
            }
            BridgeStorageRowStatus::OnThisComputer { unavailable: None } => {
                Self::Word(Word::ThisComputer)
            }
            BridgeStorageRowStatus::OnThisComputer { unavailable: Some(unavailable) } => {
                Self::Word(Word::Unavailable(unavailable.clone()))
            }
            BridgeStorageRowStatus::OnOtherDevice { device } => {
                Self::Word(Word::OtherDevice(device.clone()))
            }
            BridgeStorageRowStatus::OnOneDevice => Self::Word(Word::Local),
            BridgeStorageRowStatus::Pinned => Self::Word(Word::Pinned),
            BridgeStorageRowStatus::InStorage => Self::Word(Word::Home),
        }
    }

    /// The release and transfer whose progress fills the chip.
    fn followed(&self) -> Option<(&str, Transfer)> {
        match self {
            Self::Transfer { release, transfer, .. } => Some((release, *transfer)),
            Self::Word(_) => None,
        }
    }
}

/// A release's storage: a word for a state that stands still, or a chip filled as far as the
/// release's upload, pin or move has come.
pub struct GpuiStorageChip {
    parts: StorageChipParts,
    face: Option<Face>,
    following: Option<Box<dyn Any>>,
    glide: FastValueGlide,
    frames: GlideFrames,
    _subscriptions: [Subscription; 3],
}

impl GpuiStorageChip {
    pub fn new(parts: StorageChipParts, cx: &mut Context<Self>) -> Self {
        let language = cx.observe(&parts.strings, |_, _, cx| cx.notify());
        let appearance = cx.observe(&parts.theme, |_, _, cx| cx.notify());
        let home = cx.observe(&parts.home, |_, _, cx| cx.notify());
        Self {
            parts,
            face: None,
            following: None,
            glide: FastValueGlide::default(),
            frames: GlideFrames::default(),
            _subscriptions: [language, appearance, home],
        }
    }

    /// Show `release`. A chip that changes to another release or transfer stops following the
    /// first one, and shows the new one's progress at once.
    pub fn bind(&mut self, release: StorageChipRelease, cx: &mut Context<Self>) {
        let face = Face::of(release);
        if self.face.as_ref() == Some(&face) {
            return;
        }
        if self.face.as_ref().and_then(Face::followed) != face.followed() {
            self.following = None;
            self.glide = FastValueGlide::default();
            if let Some((release, transfer)) = face.followed() {
                self.follow(release, transfer, cx);
            }
        }
        self.face = Some(face);
        cx.notify();
    }

    fn follow(&mut self, release: &str, transfer: Transfer, cx: &mut Context<Self>) {
        match transfer {
            Transfer::Upload => {
                let source = self.parts.outbox.read(cx).upload_progress(release);
                self.follow_source(source, |value| value.bar.fraction, cx);
            }
            Transfer::Pin => {
                let source = self.parts.downloads.read(cx).download_progress(release);
                self.follow_source(source, |value| value.fraction, cx);
            }
            Transfer::MoveToThisDevice => {
                let source = self.parts.downloads.read(cx).move_to_this_device_progress(release);
                self.follow_source(source, |value| value.fraction, cx);
            }
        }
    }

    fn follow_source<V: Clone + PartialEq + 'static>(
        &mut self,
        source: LatestSource<V>,
        fraction: fn(&V) -> f64,
        cx: &mut Context<Self>,
    ) {
        let chip = cx.weak_entity();
        let (current, following) = source.follow(move |value, cx| {
            // A released chip follows nothing more.
            chip.update_unless_released(cx, |chip, cx| {
                chip.fill(value.map(fraction), FastValueArrival::Pushed, cx);
                cx.notify();
            });
        });
        self.following = Some(Box::new(following));
        self.fill(current.as_ref().map(fraction), FastValueArrival::Current, cx);
    }

    fn fill(&mut self, fraction: Option<f64>, arrival: FastValueArrival, cx: &App) {
        let arrival = if cx.reduce_motion() { FastValueArrival::Current } else { arrival };
        let fraction = fraction.map(|fraction| fraction as f32);
        self.glide.set(fraction, arrival, cx.background_executor().now());
    }

    fn glide(&self) -> Option<&FastValueGlide> {
        Some(&self.glide)
    }
}

impl Word {
    fn text(&self, home: &LibraryHome, strings: &Strings) -> SharedString {
        match self {
            Self::ThisComputer => StorageWords::destination(strings),
            Self::Unavailable(unavailable) => unavailable.problem.text(strings).into(),
            Self::OtherDevice(device) => strings.message(&device.line()),
            Self::Local => text!(strings, Localizable, "Local"),
            Self::Pinned => text!(strings, Localizable, "Pinned"),
            Self::Home => home.name(strings),
            Self::Queued => text!(strings, Localizable, "Queued"),
            Self::QueuedToUpload => BridgeUploadStep::Queued.text(strings).into(),
            Self::QueuedDownload(kind) => StorageWords::queued_download(*kind, strings),
            Self::Waiting(_) | Self::WaitingForOriginal(_) => {
                text!(strings, Localizable, "Waiting")
            }
            Self::Error(_) => text!(strings, Localizable, "Error"),
        }
        .into_owned()
        .into()
    }

    fn color(&self) -> AppearanceColor {
        match self {
            Self::Waiting(_) | Self::WaitingForOriginal(_) | Self::Unavailable(_) => {
                GpuiThemeColor::WARNING
            }
            Self::Error(_) => GpuiThemeColor::DANGER,
            _ => GpuiThemeColor::TEXT_PRIMARY,
        }
    }

    /// What the help tag says, for a word that has one.
    fn help(&self, strings: &Strings) -> Option<SharedString> {
        match self {
            Self::Waiting(file) => {
                Some(text!(strings, Localizable, "Waiting for %@", file).into_owned().into())
            }
            Self::WaitingForOriginal(original) => Some(original.text(strings).into()),
            Self::Unavailable(unavailable) => Some(unavailable.file_name.clone().into()),
            Self::Error(failure) => failure.text(strings),
            _ => None,
        }
    }
}

impl Failure {
    fn text(&self, strings: &Strings) -> Option<SharedString> {
        Some(
            match self {
                Self::Download(error) => return error.localized_line(strings).map(Into::into),
                Self::Changed(file) => text!(
                    strings,
                    Localizable,
                    "Could not move: %@ changed after you imported it.",
                    file
                )
                .into_owned(),
            }
            .into(),
        )
    }
}

impl Transfer {
    fn label(self, long: bool, strings: &Strings) -> SharedString {
        match self {
            Self::Upload => text!(strings, Localizable, "Uploading"),
            Self::Pin => text!(strings, Localizable, "Pinning"),
            Self::MoveToThisDevice if long => {
                BridgeReleaseStorageAction::MoveToThisDevice.transfer_label(strings)
            }
            Self::MoveToThisDevice => text!(strings, Localizable, "Moving"),
        }
        .into_owned()
        .into()
    }
}

impl GpuiStorageChip {
    /// How wide the chip's word is on one line, with a filled chip's side padding.
    pub(crate) fn content_width(&self, window: &Window, cx: &App) -> Pixels {
        let Some(face) = &self.face else { return Pixels::ZERO };
        let strings = self.parts.strings.read(cx);
        let (words, style, padding) = match face {
            Face::Word(word) => (
                word.text(self.parts.home.read(cx), strings),
                GpuiThemeTextStyle::CELL,
                Pixels::ZERO,
            ),
            Face::Transfer { transfer, long, .. } => {
                let words = transfer.label(*long, strings);
                (words, GpuiThemeTextStyle::CHIP, ThemeSpace::COMPACT * 2.)
            }
        };
        let font = style.font_for(strings.locales().translation());
        line_width(words, font, style.size, window) + padding
    }
}

impl Render for GpuiStorageChip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(face) = &self.face else { return Empty.into_any_element() };
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let content = match face {
            Face::Word(word) => {
                let words = word.text(self.parts.home.read(cx), strings);
                let help = word.help(strings);
                GpuiThemeTextStyle::CELL
                    .styled_div(true)
                    .id("storage-chip")
                    .role(Role::Label)
                    .aria_value(words.clone())
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_color(theme.color(word.color()))
                    .when_some(help, |view, help| {
                        view.aria_description(help.clone()).tooltip(help_tip(help, theme))
                    })
                    .child(shown_text(words, cx))
                    .into_any_element()
            }
            Face::Transfer { transfer, long, .. } => {
                let words = transfer.label(*long, strings);
                let reduced = cx.reduce_motion();
                let now = cx.background_executor().now();
                let fraction = self.glide.sample(now, reduced);
                let moving = self.glide.is_moving(now, reduced);
                let direction = TextDirection::translated(strings);
                let color = theme.accent().opacity(ThemeOpacity::TINT_STRONG);
                let frames = self.frames.clone();
                let chip = cx.weak_entity();
                let filled = canvas(
                    |_, _, _| (),
                    move |bounds, (), window, cx| {
                        if let Some(fraction) = fraction {
                            let width = bounds.size.width * fraction;
                            let left = bounds.left()
                                + direction.left_edge(px(0.), width, bounds.size.width);
                            let shown = Bounds::new(
                                point(left, bounds.top()),
                                size(width, bounds.size.height),
                            );
                            window.with_content_mask(
                                Some(ContentMask { bounds: shown }),
                                |window| {
                                    window.paint_quad(
                                        fill(bounds, color).corner_radii(ThemeRadius::CHIP),
                                    );
                                },
                            );
                        }
                        frames.paint(
                            bounds.size.width,
                            fraction,
                            moving,
                            chip,
                            Self::glide,
                            window,
                            cx,
                        );
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full();
                transfer_chip_box(strings)
                    .relative()
                    .flex_none()
                    .rounded(ThemeRadius::CHIP)
                    .bg(theme.accent().opacity(ThemeOpacity::TINT))
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(filled)
                    .child(div().relative().child(shown_text(words, cx)))
                    .into_any_element()
            }
        };
        div().flex().h_full().min_w_0().items_center().child(content).into_any_element()
    }
}

/// The box of a transfer's chip around its one line of words, whose height a container that
/// lays the chip's room out without drawing the chip takes from it.
pub fn transfer_chip_box(strings: &Strings) -> Div {
    let style = GpuiThemeTextStyle::CHIP;
    style
        .styled_div(true)
        .font(style.font_for(strings.locales().translation()))
        .px(ThemeSpace::COMPACT)
        .py(ThemeSpace::LINE)
        .whitespace_nowrap()
}
