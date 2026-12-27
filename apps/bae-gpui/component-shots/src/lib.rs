//! The design system component screenshot scenes.

#[cfg(target_os = "linux")]
mod app_icon;
#[cfg(target_os = "linux")]
mod artwork;
#[cfg(target_os = "linux")]
mod avatar;
#[cfg(target_os = "linux")]
mod gallery_pictures;
#[cfg(target_os = "linux")]
mod gpui_accent_picker;
#[cfg(target_os = "linux")]
mod gpui_activity;
#[cfg(target_os = "linux")]
mod gpui_activity_button;
#[cfg(target_os = "linux")]
mod gpui_album_artist_field;
#[cfg(target_os = "linux")]
mod gpui_album_grid;
#[cfg(target_os = "linux")]
mod gpui_album_header;
mod gpui_album_panel;
#[cfg(target_os = "linux")]
mod gpui_album_picker;
#[cfg(target_os = "linux")]
mod gpui_album_sketch;
#[cfg(target_os = "linux")]
mod gpui_album_tile;
#[cfg(target_os = "linux")]
mod gpui_alert;
#[cfg(target_os = "linux")]
mod gpui_answer_action;
#[cfg(target_os = "linux")]
mod gpui_artist_album_grid;
#[cfg(target_os = "linux")]
mod gpui_artist_album_tile;
#[cfg(target_os = "linux")]
mod gpui_artist_group_heading;
#[cfg(target_os = "linux")]
mod gpui_avatar_button;
#[cfg(target_os = "linux")]
mod gpui_back_button;
#[cfg(target_os = "linux")]
mod gpui_box;
#[cfg(target_os = "linux")]
mod gpui_browse_split;
#[cfg(target_os = "linux")]
mod gpui_bulk_action_row;
#[cfg(target_os = "linux")]
mod gpui_button;
#[cfg(target_os = "linux")]
mod gpui_cast_popover;
#[cfg(target_os = "linux")]
mod gpui_cast_row;
#[cfg(target_os = "linux")]
mod gpui_catalog_matches;
#[cfg(target_os = "linux")]
mod gpui_checkbox;
#[cfg(target_os = "linux")]
mod gpui_close_button;
#[cfg(target_os = "linux")]
mod gpui_cloud_home;
#[cfg(target_os = "linux")]
mod gpui_content_unavailable;
#[cfg(target_os = "linux")]
mod gpui_copy_text;
#[cfg(target_os = "linux")]
mod gpui_cover_gallery;
#[cfg(target_os = "linux")]
mod gpui_cover_preview;
#[cfg(target_os = "linux")]
mod gpui_cover_tile;
#[cfg(target_os = "linux")]
mod gpui_disclosure;
#[cfg(target_os = "linux")]
mod gpui_discogs_data_notice;
#[cfg(target_os = "linux")]
mod gpui_divider;
#[cfg(target_os = "linux")]
mod gpui_edit_form;
#[cfg(target_os = "linux")]
mod gpui_edit_section;
#[cfg(target_os = "linux")]
mod gpui_error_details;
#[cfg(target_os = "linux")]
mod gpui_eyebrow;
#[cfg(target_os = "linux")]
mod gpui_facts_grid;
#[cfg(target_os = "linux")]
mod gpui_failed_transfer_row;
#[cfg(target_os = "linux")]
mod gpui_field_row;
#[cfg(target_os = "linux")]
mod gpui_file_details;
mod gpui_file_name_field;
#[cfg(target_os = "linux")]
mod gpui_file_row;
#[cfg(target_os = "linux")]
mod gpui_find_online;
mod gpui_folder_picker;
#[cfg(target_os = "linux")]
mod gpui_help_tag;
#[cfg(target_os = "linux")]
mod gpui_icon_button;
#[cfg(target_os = "linux")]
mod gpui_identifier_band;
#[cfg(target_os = "linux")]
mod gpui_identifier_chip;
#[cfg(target_os = "linux")]
mod gpui_identify_bar;
#[cfg(target_os = "linux")]
mod gpui_import_bulk;
#[cfg(target_os = "linux")]
mod gpui_import_destination;
#[cfg(target_os = "linux")]
mod gpui_import_empty_state;
#[cfg(target_os = "linux")]
mod gpui_import_filter_row;
#[cfg(target_os = "linux")]
mod gpui_import_folder_line;
mod gpui_import_group_header;
#[cfg(target_os = "linux")]
mod gpui_import_images;
#[cfg(target_os = "linux")]
mod gpui_import_queued_line;
#[cfg(target_os = "linux")]
mod gpui_import_release_summary;
mod gpui_import_row;
#[cfg(target_os = "linux")]
mod gpui_import_sheet_caption;
mod gpui_import_sidebar;
#[cfg(target_os = "linux")]
mod gpui_import_table;
#[cfg(target_os = "linux")]
mod gpui_import_tabs;
mod gpui_import_track_row;
mod gpui_import_window;
#[cfg(target_os = "linux")]
#[cfg(target_os = "linux")]
mod gpui_info_tip;
#[cfg(target_os = "linux")]
mod gpui_inline_field;
#[cfg(target_os = "linux")]
mod gpui_invalid_candidate_card;
#[cfg(target_os = "linux")]
mod gpui_invite_fields;
#[cfg(target_os = "linux")]
mod gpui_item;
#[cfg(target_os = "linux")]
mod gpui_kept_pictures;
#[cfg(target_os = "linux")]
mod gpui_library_heading;
#[cfg(target_os = "linux")]
mod gpui_library_page;
#[cfg(target_os = "linux")]
mod gpui_library_row;
#[cfg(target_os = "linux")]
mod gpui_lightbox;
#[cfg(target_os = "linux")]
mod gpui_lightbox_caption;
#[cfg(target_os = "linux")]
mod gpui_linked_records;
#[cfg(target_os = "linux")]
mod gpui_list_heading;
#[cfg(target_os = "linux")]
mod gpui_main_window;
#[cfg(target_os = "linux")]
mod gpui_match_code;
#[cfg(target_os = "linux")]
mod gpui_menu;
#[cfg(target_os = "linux")]
mod gpui_menu_bar;
#[cfg(target_os = "linux")]
mod gpui_menu_item;
#[cfg(target_os = "linux")]
mod gpui_modal_header;
#[cfg(target_os = "linux")]
mod gpui_more_menu;
mod gpui_narrowed_out;
#[cfg(target_os = "linux")]
mod gpui_nested;
mod gpui_note;
#[cfg(target_os = "linux")]
mod gpui_notice;
#[cfg(target_os = "linux")]
mod gpui_now_playing_bar;
#[cfg(target_os = "linux")]
mod gpui_other_names;
#[cfg(target_os = "linux")]
mod gpui_output_row;
#[cfg(target_os = "linux")]
mod gpui_page_heading;
#[cfg(target_os = "linux")]
mod gpui_people_picker;
#[cfg(target_os = "linux")]
mod gpui_person_page;
#[cfg(target_os = "linux")]
mod gpui_person_tag;
mod gpui_pick_list;
#[cfg(target_os = "linux")]
mod gpui_picture_choice;
#[cfg(target_os = "linux")]
mod gpui_picture_sections;
#[cfg(target_os = "linux")]
mod gpui_picture_viewer;
#[cfg(target_os = "linux")]
mod gpui_placeholder_line;
#[cfg(target_os = "linux")]
mod gpui_play_pause;
#[cfg(target_os = "linux")]
mod gpui_playlist_header;
#[cfg(target_os = "linux")]
mod gpui_playlist_page;
#[cfg(target_os = "linux")]
mod gpui_pressing_note;
#[cfg(target_os = "linux")]
mod gpui_pressing_row;
#[cfg(target_os = "linux")]
mod gpui_pressing_table;
#[cfg(target_os = "linux")]
mod gpui_progress;
#[cfg(target_os = "linux")]
mod gpui_progress_line;
#[cfg(target_os = "linux")]
mod gpui_progress_ring;
#[cfg(target_os = "linux")]
mod gpui_qr_scanner;
#[cfg(target_os = "linux")]
mod gpui_queue_insert_line;
#[cfg(target_os = "linux")]
mod gpui_queue_placeholder_row;
#[cfg(target_os = "linux")]
mod gpui_queue_section;
#[cfg(target_os = "linux")]
mod gpui_radio;
#[cfg(target_os = "linux")]
mod gpui_record_links;
#[cfg(target_os = "linux")]
mod gpui_release_card;
#[cfg(target_os = "linux")]
mod gpui_release_cell;
#[cfg(target_os = "linux")]
mod gpui_release_details;
#[cfg(target_os = "linux")]
mod gpui_release_file_row;
#[cfg(target_os = "linux")]
mod gpui_release_file_table;
#[cfg(target_os = "linux")]
mod gpui_release_files;
#[cfg(target_os = "linux")]
mod gpui_release_group;
#[cfg(target_os = "linux")]
mod gpui_release_picker;
#[cfg(target_os = "linux")]
mod gpui_restore_code;
#[cfg(target_os = "linux")]
mod gpui_row;
#[cfg(target_os = "linux")]
mod gpui_s3_form;
mod gpui_s3_key_fields;
#[cfg(target_os = "linux")]
mod gpui_save_panel_format;
#[cfg(target_os = "linux")]
mod gpui_scan_code;
#[cfg(target_os = "linux")]
mod gpui_search_card;
mod gpui_search_section;
#[cfg(target_os = "linux")]
mod gpui_search_source_line;
#[cfg(target_os = "linux")]
mod gpui_section;
#[cfg(target_os = "linux")]
mod gpui_section_tabs;
#[cfg(target_os = "linux")]
mod gpui_seek_bar;
#[cfg(target_os = "linux")]
mod gpui_segmented_control;
#[cfg(target_os = "linux")]
mod gpui_settings_sidebar;
#[cfg(target_os = "linux")]
mod gpui_settings_window;
#[cfg(target_os = "linux")]
mod gpui_sheet;
#[cfg(target_os = "linux")]
mod gpui_sheet_footer;
#[cfg(target_os = "linux")]
mod gpui_side_pane;
#[cfg(target_os = "linux")]
mod gpui_side_pane_header;
#[cfg(target_os = "linux")]
mod gpui_side_pause;
#[cfg(target_os = "linux")]
mod gpui_site_links;
#[cfg(target_os = "linux")]
mod gpui_sort_criteria;
#[cfg(target_os = "linux")]
mod gpui_sort_pill;
#[cfg(target_os = "linux")]
mod gpui_source_field;
#[cfg(target_os = "linux")]
mod gpui_sourced_value;
#[cfg(target_os = "linux")]
mod gpui_spinner;
#[cfg(target_os = "linux")]
mod gpui_step;
#[cfg(target_os = "linux")]
mod gpui_step_actions;
#[cfg(target_os = "linux")]
mod gpui_stepper;
#[cfg(target_os = "linux")]
mod gpui_storage_band;
#[cfg(target_os = "linux")]
mod gpui_storage_cell;
#[cfg(target_os = "linux")]
mod gpui_storage_chip;
#[cfg(target_os = "linux")]
mod gpui_storage_footer;
#[cfg(target_os = "linux")]
mod gpui_storage_state;
#[cfg(target_os = "linux")]
mod gpui_storage_toolbar;
#[cfg(target_os = "linux")]
mod gpui_storage_usage;
#[cfg(target_os = "linux")]
mod gpui_storage_window;
#[cfg(target_os = "linux")]
mod gpui_switch;
#[cfg(target_os = "linux")]
mod gpui_sync_status;
#[cfg(target_os = "linux")]
mod gpui_thumbnail_strip;
#[cfg(target_os = "linux")]
mod gpui_title_bar;
#[cfg(target_os = "linux")]
mod gpui_track_columns;
#[cfg(target_os = "linux")]
mod gpui_track_lead;
#[cfg(target_os = "linux")]
mod gpui_track_row;
#[cfg(target_os = "linux")]
mod gpui_transfer_line;
#[cfg(target_os = "linux")]
mod gpui_transfer_queue_rate;
#[cfg(target_os = "linux")]
mod gpui_transfer_readout;
#[cfg(target_os = "linux")]
mod gpui_transfer_summary;
#[cfg(target_os = "linux")]
mod gpui_transport;
#[cfg(target_os = "linux")]
mod gpui_usage_key;
#[cfg(target_os = "linux")]
mod gpui_volume_slider;
#[cfg(target_os = "linux")]
mod gpui_welcome_actions;
#[cfg(target_os = "linux")]
mod gpui_welcome_home;
#[cfg(target_os = "linux")]
mod gpui_welcome_library_list;
#[cfg(target_os = "linux")]
mod gpui_welcome_window;
#[cfg(target_os = "linux")]
mod gpui_window;
#[cfg(target_os = "linux")]
mod gpui_work_detail;
#[cfg(target_os = "linux")]
mod heart;
#[cfg(target_os = "linux")]
mod logo;
#[cfg(target_os = "linux")]
mod merge_preview;
#[cfg(target_os = "linux")]
mod picture_tile;
#[cfg(target_os = "linux")]
mod playlist_picture;
#[cfg(target_os = "linux")]
mod site_mark;
#[cfg(target_os = "linux")]
mod stars;
#[cfg(target_os = "linux")]
mod status_chip;
#[cfg(target_os = "linux")]
mod status_glyph;
#[cfg(target_os = "linux")]
mod welcome_stage;

#[cfg(target_os = "linux")]
mod gpui_error_line;
#[cfg(target_os = "linux")]
mod gpui_form_field;
#[cfg(target_os = "linux")]
mod gpui_form_heading;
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
mod gpui_release_editor;
mod gpui_release_fields;
mod gpui_release_identity;
#[cfg(target_os = "linux")]
mod gpui_search_field;
#[cfg(target_os = "linux")]
mod gpui_table;
#[cfg(target_os = "linux")]
mod gpui_text_field;
#[cfg(target_os = "linux")]
mod gpui_token;
#[cfg(target_os = "linux")]
mod gpui_track_credits;

#[cfg(target_os = "linux")]
pub use scenes::{capture_component, registry, ComponentDraw};

#[cfg(all(test, target_os = "linux"))]
mod element_list_tests;

#[cfg(target_os = "linux")]
mod storage_preview;
#[cfg(target_os = "linux")]
mod scenes {
    use bae_gpui_bae_kit::theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace};
    use bae_gpui_bae_kit_views::shot_elements::{shot_slot, shown_text};
    use bae_gpui_shot_staging::ShotStaging;
    use bae_gpui_shots_harness::{BaeShotLook, BoardSize, CapturedShot, Scene, ShotRenderer};
    use gpui::{
        div, AnyElement, App, AppContext, Div, FocusHandle, IntoElement, Keystroke, ParentElement,
        Styled, Window,
    };

    pub type ComponentDraw = fn(&mut Window, &mut App) -> AnyElement;

    pub(super) const fn component(name: &'static str, draw: ComponentDraw) -> Scene<ComponentDraw> {
        Scene { name, draw }
    }

    /// One list for each component: a list of slices keeps the registry's type
    /// flat however many components there are.
    pub fn registry() -> impl Iterator<Item = Scene<ComponentDraw>> {
        const COMPONENTS: &[&[Scene<ComponentDraw>]] = &[
            &super::gpui_storage_footer::SCENES,
            &super::gpui_storage_toolbar::SCENES,
            &super::gpui_storage_window::SCENES,
            &super::gpui_table::SCENES,
            &super::gpui_transfer_queue_rate::SCENES,
            &super::gpui_activity::SCENES,
            &super::gpui_activity_button::SCENES,
            &super::gpui_section_tabs::SCENES,
            &super::gpui_title_bar::SCENES,
            &super::gpui_avatar_button::SCENES,
            &super::gpui_transfer_line::SCENES,
            &super::gpui_window::SCENES,
            &super::gpui_welcome_actions::SCENES,
            &super::gpui_welcome_home::SCENES,
            &super::gpui_welcome_library_list::SCENES,
            &super::gpui_welcome_window::SCENES,
            &super::gpui_find_online::SCENES,
            &super::gpui_album_tile::SCENES,
            &super::gpui_artist_group_heading::SCENES,
            &super::gpui_library_heading::SCENES,
            &super::gpui_library_page::SCENES,
            &super::gpui_library_row::SCENES,
            &super::gpui_list_heading::SCENES,
            &super::gpui_person_page::SCENES,
            &super::merge_preview::SCENES,
            &super::gpui_catalog_matches::SCENES,
            &super::gpui_edit_form::SCENES,
            &super::gpui_edit_section::SCENES,
            &super::gpui_kept_pictures::SCENES,
            &super::gpui_linked_records::SCENES,
            &super::gpui_other_names::SCENES,
            &super::gpui_source_field::SCENES,
            &super::gpui_artist_album_grid::SCENES,
            &super::gpui_artist_album_tile::SCENES,
            &super::gpui_button::SCENES,
            &super::gpui_checkbox::SCENES,
            &super::gpui_cast_row::SCENES,
            &super::gpui_cast_popover::SCENES,
            &super::gpui_play_pause::SCENES,
            &super::gpui_transport::SCENES,
            &super::gpui_switch::SCENES,
            &super::gpui_stepper::SCENES,
            &super::gpui_accent_picker::SCENES,
            &super::gpui_back_button::SCENES,
            &super::gpui_sort_pill::SCENES,
            &super::gpui_sort_criteria::SCENES,
            &super::gpui_box::SCENES,
            &super::gpui_page_heading::SCENES,
            &super::gpui_settings_sidebar::SCENES,
            &super::gpui_settings_window::SCENES,
            &super::gpui_field_row::SCENES,
            &super::gpui_file_name_field::SCENES,
            &super::gpui_nested::SCENES,
            &super::gpui_close_button::SCENES,
            &super::gpui_copy_text::SCENES,
            &super::gpui_cover_gallery::SCENES,
            &super::gpui_cover_preview::SCENES,
            &super::gpui_cover_tile::SCENES,
            &super::gpui_disclosure::SCENES,
            &super::gpui_icon_button::SCENES,
            &super::gpui_item::SCENES,
            &super::gpui_identify_bar::SCENES,
            &super::gpui_import_destination::SCENES,
            &super::gpui_bulk_action_row::SCENES,
            &super::gpui_import_bulk::SCENES,
            &super::gpui_import_window::SCENES,
            &super::gpui_import_sheet_caption::SCENES,
            &super::gpui_release_file_row::SCENES,
            &super::gpui_release_files::SCENES,
            &super::gpui_inline_field::SCENES,
            &super::gpui_form_heading::SCENES,
            &super::gpui_identifier_band::SCENES,
            &super::gpui_identifier_chip::SCENES,
            &super::gpui_release_editor::SCENES,
            &super::gpui_release_fields::SCENES,
            &super::gpui_release_identity::SCENES,
            &super::gpui_import_track_row::SCENES,
            &super::gpui_import_queued_line::SCENES,
            &super::gpui_import_images::SCENES,
            &super::gpui_import_release_summary::SCENES,
            &super::gpui_import_row::SCENES,
            &super::gpui_import_group_header::SCENES,
            &super::gpui_invalid_candidate_card::SCENES,
            &super::gpui_import_tabs::SCENES,
            &super::gpui_import_filter_row::SCENES,
            &super::gpui_import_sidebar::SCENES,
            &super::gpui_import_empty_state::SCENES,
            &super::gpui_info_tip::SCENES,
            &super::gpui_note::SCENES,
            &super::gpui_picture_choice::SCENES,
            &super::gpui_progress_line::SCENES,
            &super::gpui_radio::SCENES,
            &super::gpui_qr_scanner::SCENES,
            &super::gpui_section::SCENES,
            &super::gpui_segmented_control::SCENES,
            &super::gpui_content_unavailable::SCENES,
            &super::gpui_divider::SCENES,
            &super::gpui_alert::SCENES,
            &super::gpui_modal_header::SCENES,
            &super::gpui_menu::SCENES,
            &super::gpui_menu_item::SCENES,
            &super::gpui_menu_bar::SCENES,
            &super::gpui_main_window::SCENES,
            &super::gpui_popover::SCENES,
            &super::gpui_help_tag::SCENES,
            &super::gpui_more_menu::SCENES,
            &super::gpui_pop_up_button::SCENES,
            &super::gpui_save_panel_format::SCENES,
            &super::gpui_sheet::SCENES,
            &super::gpui_sheet_footer::SCENES,
            &super::gpui_error_details::SCENES,
            &super::gpui_eyebrow::SCENES,
            &super::gpui_facts_grid::SCENES,
            &super::gpui_placeholder_line::SCENES,
            &super::gpui_progress::SCENES,
            &super::gpui_spinner::SCENES,
            &super::gpui_step::SCENES,
            &super::gpui_step_actions::SCENES,
            &super::artwork::SCENES,
            &super::avatar::SCENES,
            &super::heart::SCENES,
            &super::logo::SCENES,
            &super::picture_tile::SCENES,
            &super::gpui_picture_sections::SCENES,
            &super::gpui_picture_viewer::SCENES,
            &super::gpui_playlist_header::SCENES,
            &super::gpui_playlist_page::SCENES,
            &super::playlist_picture::SCENES,
            &super::site_mark::SCENES,
            &super::stars::SCENES,
            &super::status_chip::SCENES,
            &super::gpui_storage_cell::SCENES,
            &super::gpui_storage_chip::SCENES,
            &super::gpui_storage_band::SCENES,
            &super::gpui_storage_state::SCENES,
            &super::gpui_storage_usage::SCENES,
            &super::gpui_usage_key::SCENES,
            &super::gpui_release_file_table::SCENES,
            &super::status_glyph::SCENES,
            &super::gpui_error_line::SCENES,
            &super::gpui_form_field::SCENES,
            &super::gpui_pin_field::SCENES,
            &super::gpui_port_field::SCENES,
            &super::gpui_search_field::SCENES,
            &super::gpui_text_field::SCENES,
            &super::gpui_token::SCENES,
            &super::gpui_album_sketch::SCENES,
            &super::gpui_match_code::SCENES,
            &super::gpui_notice::SCENES,
            &super::app_icon::SCENES,
            &super::gpui_album_grid::SCENES,
            &super::gpui_browse_split::SCENES,
            &super::gpui_import_folder_line::SCENES,
            &super::gpui_import_table::SCENES,
            &super::gpui_release_cell::SCENES,
            &super::gpui_work_detail::SCENES,
            &super::gpui_person_tag::SCENES,
            &super::gpui_pick_list::SCENES,
            &super::gpui_album_artist_field::SCENES,
            &super::gpui_album_picker::SCENES,
            &super::gpui_people_picker::SCENES,
            &super::gpui_queue_insert_line::SCENES,
            &super::gpui_queue_placeholder_row::SCENES,
            &super::gpui_queue_section::SCENES,
            &super::gpui_side_pane::SCENES,
            &super::gpui_side_pane_header::SCENES,
            &super::gpui_record_links::SCENES,
            &super::gpui_restore_code::SCENES,
            &super::gpui_row::SCENES,
            &super::gpui_s3_key_fields::SCENES,
            &super::gpui_invite_fields::SCENES,
            &super::gpui_scan_code::SCENES,
            &super::gpui_search_card::SCENES,
            &super::gpui_search_section::SCENES,
            &super::gpui_side_pause::SCENES,
            &super::gpui_site_links::SCENES,
            &super::gpui_discogs_data_notice::SCENES,
            &super::gpui_cloud_home::SCENES,
            &super::gpui_sync_status::SCENES,
            &super::gpui_folder_picker::SCENES,
            &super::gpui_s3_form::SCENES,
            &super::gpui_thumbnail_strip::SCENES,
            &super::gpui_track_credits::SCENES,
            &super::gpui_track_columns::SCENES,
            &super::gpui_track_lead::SCENES,
            &super::gpui_track_row::SCENES,
            &super::gpui_lightbox::SCENES,
            &super::gpui_lightbox_caption::SCENES,
            &super::gpui_narrowed_out::SCENES,
            &super::gpui_pressing_note::SCENES,
            &super::gpui_pressing_row::SCENES,
            &super::gpui_pressing_table::SCENES,
            &super::gpui_release_card::SCENES,
            &super::gpui_release_group::SCENES,
            &super::gpui_sourced_value::SCENES,
            &super::gpui_answer_action::SCENES,
            &super::gpui_search_source_line::SCENES,
            &super::gpui_file_row::SCENES,
            &super::gpui_file_details::SCENES,
            &super::gpui_failed_transfer_row::SCENES,
            &super::gpui_output_row::SCENES,
            &super::gpui_progress_ring::SCENES,
            &super::gpui_transfer_readout::SCENES,
            &super::gpui_transfer_summary::SCENES,
            &super::gpui_seek_bar::SCENES,
            &super::gpui_volume_slider::SCENES,
            &super::gpui_now_playing_bar::SCENES,
            &super::gpui_album_header::SCENES,
            &super::gpui_album_panel::SCENES,
            &super::gpui_release_picker::SCENES,
            &super::gpui_release_details::SCENES,
        ];
        COMPONENTS.iter().copied().flatten().copied()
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

    pub(super) use bae_gpui_fixtures::{board_picture_bytes, stand_in_picture_bytes};

    pub(super) fn board_picture(
        name: &'static str,
        side: gpui::Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> std::sync::Arc<gpui::RenderImage> {
        use bae_gpui_bae_kit::{BridgePictureFit, ImageLoader};
        use bae_gpui_bae_kit_services::ImageStore;

        let pixels = ImageStore::<()>::pixel_width(side.into(), window.scale_factor());
        let picture = window.use_keyed_state(name, cx, |_, _| {
            ImageLoader::decode(&board_picture_bytes(name), pixels, BridgePictureFit::Cover)
                .expect("the board picture decodes")
        });
        picture.read(cx).clone()
    }

    /// A focus handle the keyboard has moved to, so that the control it
    /// belongs to draws its focus ring. A capture moves the pointer off the
    /// window before it takes the picture, which ends the ring, so each draw
    /// that finds no key pressed last presses one again.
    pub(super) fn keyboard_focus(window: &mut Window, cx: &mut App) -> FocusHandle {
        let focus = bae_gpui_bae_kit_views::focus::kept_focus("keyboard-focus", window, cx);
        if !window.last_input_was_keyboard() {
            let focus = focus.clone();
            window.defer(cx, move |window, cx| {
                focus.focus(window, cx);
                let key = Keystroke::parse("f19").expect("a key the keymap leaves alone");
                window.dispatch_keystroke(key, cx);
            });
        }
        focus
    }

    /// A board's stand-in in the text of a board's page.
    pub(super) fn preview_slot(label: &'static str, cx: &App) -> AnyElement {
        stand_in(GpuiThemeTextStyle::BODY.styled_div(true).py(ThemeSpace::GROUP), label, cx)
    }

    /// A board's stand-in on `base`, which sets what differs between boards:
    /// its height, and its text where it does not take the text around it.
    pub(super) fn stand_in(base: Div, label: &'static str, cx: &App) -> AnyElement {
        let theme = BaeShotLook::COMPONENT.theme();
        let slot = base
            .px(ThemeSpace::GROUP)
            .border_1()
            .border_dashed()
            .rounded(ThemeRadius::CARD)
            .border_color(theme.color(GpuiThemeColor::HAIRLINE_STRONG))
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .children((!label.is_empty()).then(|| shown_text(label, cx)));
        shot_slot(slot, cx)
    }

    pub fn capture_component(
        renderer: &ShotRenderer,
        scene: Scene<ComponentDraw>,
        board: BoardSize,
    ) -> gpui::Result<CapturedShot> {
        if scene.name.starts_with("gpui.component.folder-picker.") {
            return renderer.capture(
                scene.name,
                board,
                BaeShotLook::COMPONENT,
                |_, cx| ShotStaging::open_component(cx, scene.draw),
                |cx, window| super::gpui_folder_picker::settle(scene.name, cx, window),
            );
        }
        if scene.name.starts_with("gpui.component.storage-window.") {
            return renderer.capture(
                scene.name,
                board,
                BaeShotLook::COMPONENT,
                |_, cx| cx.new(|_| super::gpui_storage_window::OwnFrame(scene.draw)),
                |cx, window| super::gpui_storage_window::settle(scene.name, cx, window),
            );
        }
        if scene.name.starts_with("gpui.component.table.") {
            return renderer.capture(
                scene.name,
                board,
                BaeShotLook::COMPONENT,
                |_, cx| ShotStaging::open_component(cx, scene.draw),
                |cx, window| super::gpui_table::settle(scene.name, cx, window),
            );
        }
        let settle = if scene.name == super::gpui_icon_button::BOXED_HOVER.name {
            super::gpui_icon_button::settle_boxed_hover
        } else if scene.name == super::gpui_album_header::UNPLAYABLE_HOVERED.name {
            super::gpui_album_header::settle_hovered
        } else if scene.name == super::gpui_album_panel::UNPLAYABLE_HOVERED.name {
            super::gpui_album_panel::settle_hovered
        } else if scene.name == super::gpui_release_details::LINK_HOVERED.name {
            super::gpui_release_details::settle_hovered
        } else if scene.name == super::gpui_copy_text::HOVERED.name {
            super::gpui_copy_text::settle_hovered
        } else if scene.name.starts_with("gpui.component.lightbox.") {
            super::gpui_lightbox::settle
        } else if scene.name.starts_with("gpui.component.library-row.")
            && scene.name.ends_with("hover")
        {
            super::gpui_library_row::settle_hovered
        } else if scene.name.starts_with("gpui.component.import-bulk.") {
            super::gpui_import_bulk::settle
        } else if scene.name.starts_with("gpui.component.seek-bar.") {
            super::gpui_seek_bar::settle
        } else if scene.name.starts_with("gpui.component.cover-gallery.") {
            super::gpui_cover_gallery::settle
        } else if scene.name == "gpui.component.title-bar.searching" {
            super::gpui_title_bar::settle_searching
        } else if scene.name == "gpui.component.title-bar.picture"
            || scene.name == "gpui.component.avatar-button.picture"
            || scene.name.starts_with("gpui.component.cover-tile.")
            || (scene.name.starts_with("gpui.component.cover-preview.")
                && !scene.name.ends_with(".no-picture"))
            || scene.name.starts_with("gpui.component.find-online.")
        {
            super::gpui_cover_tile::settle
        } else if scene.name.starts_with("gpui.component.now-playing-bar.") {
            super::gpui_now_playing_bar::settle
        } else if scene.name.starts_with("gpui.component.main-window.") {
            super::gpui_main_window::settle
        } else if scene.name.starts_with("gpui.component.thumbnail-strip.") {
            super::gpui_thumbnail_strip::settle
        } else if scene.name.starts_with("gpui.component.picture-sections.")
            || scene.name.starts_with("gpui.component.picture-viewer.")
            || (scene.name.starts_with("gpui.component.side-pane.")
                && !scene.name.contains(".history")
                && !scene.name.contains(".playlist"))
            || scene.name.starts_with("gpui.component.kept-pictures.")
        {
            super::gpui_picture_sections::settle
        } else if scene.name.starts_with("gpui.component.invalid-candidate-card.") {
            super::gpui_invalid_candidate_card::settle
        } else if scene.name.starts_with("gpui.component.people-picker.") {
            super::gpui_people_picker::settle
        } else if scene.name == "gpui.component.release-editor.save-album-picker-open" {
            super::gpui_release_editor::settle_album_picker
        } else if scene.name.starts_with("gpui.component.release-editor.") {
            super::gpui_release_editor::settle
        } else if scene.name.starts_with("gpui.component.album-picker.open-") {
            super::gpui_album_picker::settle_open
        } else if scene.name == "gpui.component.album-grid.default"
            || scene.name.starts_with("gpui.component.release-cell.")
            || scene.name.starts_with("gpui.component.work-detail.")
        {
            super::gpui_picture_sections::settle
        } else if scene.name == "gpui.component.album-grid.pointer-over" {
            super::gpui_album_grid::settle_pointer_over
        } else if scene.name.starts_with("gpui.component.person-page.") {
            super::gpui_person_page::settle
        } else if scene.name.starts_with("gpui.component.merge-preview.") {
            super::gpui_picture_sections::settle
        } else if scene.name.starts_with("gpui.component.import-images.") {
            super::gpui_import_images::settle
        } else if scene.name.starts_with("gpui.component.import-row.") {
            super::gpui_import_row::settle
        } else if scene.name.starts_with("gpui.component.sheet.")
            || scene.name.starts_with("gpui.component.alert.")
        {
            super::gpui_sheet::settle
        } else {
            super::storage_preview::settle_with_transfers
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
