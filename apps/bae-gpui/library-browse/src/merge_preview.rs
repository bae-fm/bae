use bae_gpui_bae_kit::{
    bridge_words::Title,
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeCoverImageSource, BridgeImageRef, BridgeMergePreview, BridgeMergeSection, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use bae_gpui_components::{Artwork, ArtworkMask};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, ElementId, Entity, InteractiveElement,
    IntoElement, ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Window,
};

/// The side of a person's round picture.
const PICTURE: Pixels = px(28.);

/// What a merge shows before it merges: the two people side by side, each with its picture (an
/// empty one for a person bae has no picture of) and the sections its page has with their counts,
/// a + between them, an arrow, then the one page they become, outlined in the accent, with every
/// section of both under the name the person keeps.
#[derive(IntoElement)]
pub struct GpuiMergePreview<H: ImageCore> {
    preview: BridgeMergePreview,
    /// The name the merged page keeps.
    kept_name: SharedString,
    images: ImageStore<H>,
    strings: Entity<Strings>,
    theme: GpuiTheme,
}

/// One card of the preview.
struct Card<'a> {
    /// Names the card among the three.
    id: &'static str,
    name: SharedString,
    picture: Option<&'a BridgeImageRef>,
    sections: &'a [BridgeMergeSection],
    /// The merged page's card, whose sections run beside one another.
    merged: bool,
}

impl<H: ImageCore> GpuiMergePreview<H> {
    /// The preview of `preview`, whose merged page keeps the name `kept_name`.
    pub fn new(
        preview: BridgeMergePreview,
        kept_name: SharedString,
        images: ImageStore<H>,
        strings: Entity<Strings>,
        theme: GpuiTheme,
    ) -> Self {
        Self { preview, kept_name, images, strings, theme }
    }

    fn card(&self, card: Card<'_>, window: &mut Window, cx: &mut App) -> AnyElement {
        let Card { id, name, picture, sections, merged } = card;
        let theme = self.theme;
        let direction = TextDirection::translated(self.strings.read(cx));
        let picture = self.picture((ElementId::from(id), "picture").into(), picture, window, cx);
        let lines: Vec<_> =
            sections.iter().map(|section| self.line(section, direction, cx)).collect();
        let top = direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::RELATED)
            .child(div().flex_none().child(picture))
            .child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .font_weight(GpuiThemeTextStyle::STRONG.weight)
                    .min_w_0()
                    .truncate()
                    .child(shot_text(name.clone(), cx)),
            );
        let lines = if merged {
            direction.row(div()).flex_wrap().gap_x(ThemeSpace::GROUP).gap_y(ThemeSpace::HAIRLINE)
        } else {
            div().flex().flex_col().gap(ThemeSpace::HAIRLINE)
        }
        .children(lines);
        // One person's card reads whole before the next one's.
        div()
            .id(ElementId::from(id))
            .role(Role::Group)
            .aria_label(name)
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .px(ThemeSpace::INLINE)
            .py(ThemeSpace::RELATED)
            .rounded(ThemeRadius::CARD)
            .bg(theme.surfaces().well)
            .relative()
            .when(!merged, |card| card.flex_1().min_w_0())
            .child(top)
            .child(lines)
            // The outline takes no room, so the three cards place their words alike.
            .when(merged, |card| {
                card.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(ThemeRadius::CARD)
                        .border(px(1.5))
                        .border_color(theme.accent()),
                )
            })
            .into_any_element()
    }

    fn picture(
        &self,
        id: ElementId,
        picture: Option<&BridgeImageRef>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.theme;
        let Some(image) = picture else {
            return div()
                .size(PICTURE)
                .rounded_full()
                .bg(theme.surfaces().elevated)
                .into_any_element();
        };
        let style = Artwork { mask: ArtworkMask::Round, ..Artwork::square(PICTURE, theme) };
        let source = BridgeCoverImageSource::Library { image: image.clone() };
        let images = &self.images;
        self.strings.clone().update(cx, |strings, cx| {
            style.load(id, Some(source.into()), ImageTurn::Visible, images, strings, window, cx)
        })
    }

    /// A section's title and how many tiles or rows it lists.
    fn line(&self, section: &BridgeMergeSection, direction: TextDirection, cx: &App) -> Div {
        let strings = self.strings.read(cx);
        let title = section.kind.title(strings).into_owned();
        let count = strings.integer(i128::from(section.count));
        direction
            .row(GpuiThemeTextStyle::DETAIL.styled_div(true))
            .gap(ThemeSpace::COMPACT)
            .child(
                div()
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(title, cx)),
            )
            .child(
                div()
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_TERTIARY))
                    .child(shot_text(count, cx)),
            )
    }

    /// The + between the two people and the arrow to what they become, which say nothing to a
    /// reader.
    fn sign(&self, sign: &'static str) -> Div {
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex()
            .items_center()
            .justify_center()
            .text_color(self.theme.color(GpuiThemeColor::TEXT_TERTIARY))
            .child(sign)
    }
}

impl<H: ImageCore> RenderOnce for GpuiMergePreview<H> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let direction = TextDirection::translated(self.strings.read(cx));
        let (first, second) = (&self.preview.first, &self.preview.second);
        let merged = &self.preview.merged;
        let first = Card {
            id: "merge-first",
            name: first.head.name.clone().into(),
            picture: first.head.picture.as_ref(),
            sections: &first.sections,
            merged: false,
        };
        let second = Card {
            id: "merge-second",
            name: second.head.name.clone().into(),
            picture: second.head.picture.as_ref(),
            sections: &second.sections,
            merged: false,
        };
        let merged = Card {
            id: "merge-merged",
            name: self.kept_name.clone(),
            picture: merged.picture.as_ref(),
            sections: &merged.sections,
            merged: true,
        };
        let first = self.card(first, window, cx);
        let second = self.card(second, window, cx);
        let merged = self.card(merged, window, cx);
        // The two people's cards are as tall as the taller one, with the sign between them.
        let both = direction
            .row(div())
            .gap(ThemeSpace::RELATED)
            .child(first)
            .child(self.sign("+"))
            .child(second);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(both)
            .child(self.sign("↓"))
            .child(merged)
    }
}
