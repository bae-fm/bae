//! The design system component screenshot scenes.

#[cfg(target_os = "linux")]
mod gpui_accent_picker;
#[cfg(target_os = "linux")]
mod gpui_album_tile;
#[cfg(target_os = "linux")]
mod gpui_alert;
#[cfg(target_os = "linux")]
mod gpui_artist_group_heading;
#[cfg(target_os = "linux")]
mod gpui_artwork;
#[cfg(target_os = "linux")]
mod gpui_avatar;
#[cfg(target_os = "linux")]
mod gpui_back_button;
#[cfg(target_os = "linux")]
mod gpui_box;
#[cfg(target_os = "linux")]
mod gpui_button;
#[cfg(target_os = "linux")]
mod gpui_checkbox;
#[cfg(target_os = "linux")]
mod gpui_close_button;
#[cfg(target_os = "linux")]
mod gpui_content_unavailable;
#[cfg(target_os = "linux")]
mod gpui_copy_text;
#[cfg(target_os = "linux")]
mod gpui_disclosure;
#[cfg(target_os = "linux")]
mod gpui_divider;
#[cfg(target_os = "linux")]
mod gpui_error_details;
#[cfg(target_os = "linux")]
mod gpui_eyebrow;
#[cfg(target_os = "linux")]
mod gpui_facts_grid;
#[cfg(target_os = "linux")]
mod gpui_heart;
#[cfg(target_os = "linux")]
mod gpui_help_tag;
#[cfg(target_os = "linux")]
mod gpui_icon_button;
#[cfg(target_os = "linux")]
mod gpui_item;
#[cfg(target_os = "linux")]
mod gpui_library_heading;
#[cfg(target_os = "linux")]
mod gpui_logo;
#[cfg(target_os = "linux")]
mod gpui_menu;
#[cfg(target_os = "linux")]
mod gpui_modal_header;
#[cfg(target_os = "linux")]
mod gpui_more_menu;
#[cfg(target_os = "linux")]
mod gpui_note;
#[cfg(target_os = "linux")]
mod gpui_picture_choice;
#[cfg(target_os = "linux")]
mod gpui_picture_tile;
#[cfg(target_os = "linux")]
mod gpui_placeholder_line;
#[cfg(target_os = "linux")]
mod gpui_playlist_picture;
#[cfg(target_os = "linux")]
mod gpui_progress;
#[cfg(target_os = "linux")]
mod gpui_progress_line;
#[cfg(target_os = "linux")]
mod gpui_radio;
#[cfg(target_os = "linux")]
mod gpui_save_panel_format;
#[cfg(target_os = "linux")]
mod gpui_section;
#[cfg(target_os = "linux")]
mod gpui_segmented_control;
#[cfg(target_os = "linux")]
mod gpui_sheet;
#[cfg(target_os = "linux")]
mod gpui_sheet_footer;
#[cfg(target_os = "linux")]
mod gpui_site_mark;
#[cfg(target_os = "linux")]
mod gpui_spinner;
#[cfg(target_os = "linux")]
mod gpui_stars;
#[cfg(target_os = "linux")]
mod gpui_status_chip;
#[cfg(target_os = "linux")]
mod gpui_status_glyph;
#[cfg(target_os = "linux")]
mod gpui_step;
#[cfg(target_os = "linux")]
mod gpui_step_actions;
#[cfg(target_os = "linux")]
mod gpui_stepper;
#[cfg(target_os = "linux")]
mod gpui_switch;
#[cfg(target_os = "linux")]
mod gpui_window;

#[cfg(target_os = "linux")]
mod gpui_error_line;
#[cfg(target_os = "linux")]
mod gpui_form_field;
#[cfg(target_os = "linux")]
mod gpui_pin_field;
#[cfg(target_os = "linux")]
mod gpui_pop_up_button;
#[cfg(target_os = "linux")]
mod gpui_popover;
#[cfg(target_os = "linux")]
mod gpui_port_field;
#[cfg(target_os = "linux")]
mod gpui_presentations;
#[cfg(target_os = "linux")]
mod gpui_search_field;
#[cfg(target_os = "linux")]
mod gpui_text_field;
#[cfg(target_os = "linux")]
mod gpui_token;

#[cfg(target_os = "linux")]
pub use scenes::{capture_component, registry, ComponentDraw};

#[cfg(all(test, target_os = "linux"))]
mod element_list_tests;

#[cfg(target_os = "linux")]
mod scenes {
    use bae_gpui_bae_kit::theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace};
    use bae_gpui_bae_kit_views::shot_elements::shot_text;
    use bae_gpui_shot_staging::ShotStaging;
    use bae_gpui_shots_harness::{
        component_settle, BaeShotLook, BoardSize, CapturedShot, Scene, ShotRenderer,
    };
    use gpui::{div, AnyElement, App, IntoElement, ParentElement, Styled, Window};

    pub type ComponentDraw = fn(&mut Window, &mut App) -> AnyElement;

    pub(super) const fn component(name: &'static str, draw: ComponentDraw) -> Scene<ComponentDraw> {
        Scene { name, draw }
    }

    pub fn registry() -> impl Iterator<Item = Scene<ComponentDraw>> {
        super::gpui_window::SCENES
            .into_iter()
            .chain(super::gpui_album_tile::SCENES)
            .chain(super::gpui_artist_group_heading::SCENES)
            .chain(super::gpui_library_heading::SCENES)
            .chain(super::gpui_button::SCENES)
            .chain(super::gpui_checkbox::SCENES)
            .chain(super::gpui_switch::SCENES)
            .chain(super::gpui_stepper::SCENES)
            .chain(super::gpui_accent_picker::SCENES)
            .chain(super::gpui_back_button::SCENES)
            .chain(super::gpui_box::SCENES)
            .chain(super::gpui_close_button::SCENES)
            .chain(super::gpui_copy_text::SCENES)
            .chain(super::gpui_disclosure::SCENES)
            .chain(super::gpui_icon_button::SCENES)
            .chain(super::gpui_item::SCENES)
            .chain(super::gpui_note::SCENES)
            .chain(super::gpui_picture_choice::SCENES)
            .chain(super::gpui_progress_line::SCENES)
            .chain(super::gpui_radio::SCENES)
            .chain(super::gpui_section::SCENES)
            .chain(super::gpui_segmented_control::SCENES)
            .chain(super::gpui_content_unavailable::SCENES)
            .chain(super::gpui_divider::SCENES)
            .chain(super::gpui_alert::SCENES)
            .chain(super::gpui_modal_header::SCENES)
            .chain(super::gpui_menu::SCENES)
            .chain(super::gpui_popover::SCENES)
            .chain(super::gpui_help_tag::SCENES)
            .chain(super::gpui_more_menu::SCENES)
            .chain(super::gpui_pop_up_button::SCENES)
            .chain(super::gpui_save_panel_format::SCENES)
            .chain(super::gpui_sheet::SCENES)
            .chain(super::gpui_sheet_footer::SCENES)
            .chain(super::gpui_error_details::SCENES)
            .chain(super::gpui_eyebrow::SCENES)
            .chain(super::gpui_facts_grid::SCENES)
            .chain(super::gpui_placeholder_line::SCENES)
            .chain(super::gpui_progress::SCENES)
            .chain(super::gpui_spinner::SCENES)
            .chain(super::gpui_step::SCENES)
            .chain(super::gpui_step_actions::SCENES)
            .chain(super::gpui_artwork::SCENES)
            .chain(super::gpui_avatar::SCENES)
            .chain(super::gpui_heart::SCENES)
            .chain(super::gpui_logo::SCENES)
            .chain(super::gpui_picture_tile::SCENES)
            .chain(super::gpui_playlist_picture::SCENES)
            .chain(super::gpui_site_mark::SCENES)
            .chain(super::gpui_stars::SCENES)
            .chain(super::gpui_status_chip::SCENES)
            .chain(super::gpui_status_glyph::SCENES)
            .chain(super::gpui_error_line::SCENES)
            .chain(super::gpui_form_field::SCENES)
            .chain(super::gpui_pin_field::SCENES)
            .chain(super::gpui_port_field::SCENES)
            .chain(super::gpui_search_field::SCENES)
            .chain(super::gpui_text_field::SCENES)
            .chain(super::gpui_token::SCENES)
    }

    pub(super) fn preview(element: impl IntoElement) -> AnyElement {
        div()
            .size_full()
            .bg(BaeShotLook::COMPONENT.theme().surfaces().elevated)
            .flex()
            .items_center()
            .child(element)
            .into_any_element()
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "The shot reads a Bazel fixture outside the library"
    )]
    pub(super) fn board_picture(
        name: &'static str,
        side: gpui::Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> std::sync::Arc<gpui::RenderImage> {
        use bae_gpui_bae_kit::ImageLoader;
        use bae_gpui_bae_kit_services::ImageStore;
        use std::path::Path;

        let pixels = ImageStore::<()>::pixel_width(side.into(), window.scale_factor());
        let picture = window.use_keyed_state(name, cx, |_, _| {
            let path = Path::new("design/system/assets/Artwork").join(format!("{name}.jpg"));
            let bytes = std::fs::read(path).expect("Bazel stages the board pictures");
            ImageLoader::decode(&bytes, pixels).expect("the board picture decodes")
        });
        picture.read(cx).clone()
    }

    pub(super) fn preview_slot(label: &'static str, cx: &App) -> AnyElement {
        let theme = BaeShotLook::COMPONENT.theme();
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .p(ThemeSpace::GROUP)
            .border_1()
            .border_dashed()
            .rounded(ThemeRadius::CARD)
            .border_color(theme.color(GpuiThemeColor::HAIRLINE_STRONG))
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .children((!label.is_empty()).then(|| shot_text(label, cx)))
            .into_any_element()
    }

    pub fn capture_component(
        renderer: &ShotRenderer,
        scene: Scene<ComponentDraw>,
        board: BoardSize,
    ) -> gpui::Result<CapturedShot> {
        let settle = if scene.name == super::gpui_icon_button::BOXED_HOVER.name {
            super::gpui_icon_button::settle_boxed_hover
        } else if scene.name == super::gpui_copy_text::HOVERED.name {
            super::gpui_copy_text::settle_hovered
        } else {
            component_settle
        };
        renderer.capture(
            scene.name,
            board,
            BaeShotLook::COMPONENT,
            |_, cx| ShotStaging::open_component(cx, scene.draw),
            settle,
        )
    }
}
