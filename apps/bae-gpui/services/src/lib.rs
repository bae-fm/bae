//! Navigation, screen stores, actions and values for the lightbox and sort pills, and the desktop
//! services of an open library.

pub mod album_grid_selection;
pub mod app_error_alert;
pub mod artwork;
pub mod automation;
pub mod browse_list_slot;
pub mod candidate_action_label;
pub mod candidate_pane_state;
pub mod candidate_picks;
pub mod cloud_sync_setup;
pub mod commit_fields;
pub mod cover_gallery_state;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub mod desktop_motion;
pub mod desktop_services;
pub mod desktop_subscriptions;
pub mod drag_payload;
pub mod file_manager;
pub mod file_panels;
pub mod folder_images_lightbox;
pub mod gallery_content;
pub mod header_collapse;
pub mod held_requests;
pub mod identify_state;
pub mod import_candidate_action_offer;
pub mod import_candidate_combine_action;
pub mod import_folder_entry;
pub mod import_list_slot;
pub mod import_selection;
pub mod import_store;
pub mod importer;
pub mod kept_library_store;
pub mod kept_scroll;
pub mod library_keeping;
pub mod library_name_store;
pub mod library_removal_confirmation;
pub mod lightbox_place;
pub mod load_error;
pub mod network_names;
pub mod now_playing_navigation_action;
pub mod oauth_linking;
pub mod output_store;
pub mod outputs;
pub mod person_lightbox;
pub mod picked_tracks;
#[cfg(target_os = "linux")]
mod portal_owner;
#[cfg(all(test, target_os = "linux"))]
mod private_bus;
pub mod qr_code_decoder;
pub mod rating_systems_store;
pub mod restore_code_printing;
pub mod scanner_camera;
pub mod serial_commands;
pub mod settings_navigation;
#[cfg(target_os = "windows")]
pub mod share;
pub mod signals;
pub mod sort_criterion_choices;
pub mod sort_criterion_representable;
pub mod sort_language;
pub mod subsonic_server;
pub mod subsonic_store;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod system_open;
pub mod this_computer;
pub mod track_save;
pub mod ui_store;
pub mod user_defaults_codable;
pub mod web_links;
#[cfg(target_os = "windows")]
pub mod window_owner;
pub mod windows_security;
