use bae_gpui_bae_kit::{
    bridge_edition_terms, bridge_medium_label,
    bridge_words::PressingText,
    strings::Strings,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeDurationUnits, BridgeEditionLabel, BridgeFactTerm, BridgeMedium, BridgeReleaseArea,
};
use gpui::{div, prelude::FluentBuilder, px, Div, ParentElement, Pixels, Rgba, Styled};

/// The level of detail the album page's head shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlbumSketchLevel {
    Less,
    More,
}

/// A sketch of the open album's head with no cover, for the setting that says
/// how much detail it shows: the title and artist as bars, the release's
/// edition and copy lines in words at More, then Play, Details and ⋯ as plain
/// shapes. A reader hears nothing of it.
pub struct GpuiAlbumSketch(pub AlbumSketchLevel);

/// The head is drawn at its own size and shrunk by this into its box.
const ZOOM: f32 = 0.44;

impl GpuiAlbumSketch {
    pub fn element(self, theme: GpuiTheme, strings: &Strings) -> Div {
        let bar = |width: f32, height: f32, fill: Rgba| {
            div()
                .w(scaled(px(width)))
                .h(scaled(px(height)))
                .rounded(scaled(ThemeRadius::BAR))
                .bg(fill)
        };
        let shape = |width: f32, fill: Rgba| {
            div()
                .w(scaled(px(width)))
                .h(scaled(px(18.)))
                .rounded(scaled(ThemeRadius::CHIP))
                .bg(fill)
        };
        let detail = GpuiThemeTextStyle::DETAIL;
        let line_height = scaled(detail.line_height.expect("detail line height"));
        let lines = (self.0 == AlbumSketchLevel::More).then(|| {
            detail
                .styled_div(true)
                .flex()
                .flex_col()
                .text_size(scaled(detail.size))
                .line_height(line_height)
                .whitespace_nowrap()
                .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                .child(sample_edition_line(strings))
                .child(sample_copy_line(strings))
        });
        div()
            .w(px(112.))
            .h(px(52.))
            .flex()
            .items_center()
            .overflow_hidden()
            .rounded(ThemeRadius::CONTROL)
            .bg(theme.surfaces().background)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(scaled(ThemeSpace::COMPACT))
                    .px(scaled(ThemeSpace::EDGE))
                    .child(bar(104., 14., theme.color(GpuiThemeColor::TEXT_PRIMARY)))
                    .child(bar(68., 7., theme.color(GpuiThemeColor::TEXT_SECONDARY)))
                    .when_some(lines, |sketch, lines| sketch.child(lines))
                    .child(
                        div()
                            .flex()
                            .gap(scaled(ThemeSpace::INLINE))
                            .pt(scaled(ThemeSpace::INLINE))
                            .child(shape(38., theme.accent_colors().selection))
                            .child(shape(38., theme.surfaces().tile))
                            .child(shape(18., theme.surfaces().tile)),
                    ),
            )
    }
}

fn scaled(length: Pixels) -> Pixels {
    length * ZOOM
}

// The sample lines are formed as a release's are, so they read in the person's
// language.
fn sample_edition_line(strings: &Strings) -> String {
    let terms = bridge_edition_terms(
        None,
        vec![BridgeEditionLabel {
            name: Some("Harbor Records".into()),
            catalog_numbers: vec!["HR-1042".into()],
        }],
        Some(BridgeReleaseArea::Country { code: "US".into() }),
    );
    PressingText::line(&terms, strings)
}

fn sample_copy_line(strings: &Strings) -> String {
    let media = [BridgeFactTerm::Worded { label: bridge_medium_label(BridgeMedium::Cd) }];
    let length = BridgeDurationUnits::MinutesOnly { minutes: 52 };
    PressingText::copy_line(&media, &[], Some(&length), strings)
}
