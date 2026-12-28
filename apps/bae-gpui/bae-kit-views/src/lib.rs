//! Shared components and views.

mod accent_picker;
mod alert;
mod anchor;
mod beside_line;
mod button;
mod checkbox;
pub mod choice_group;
mod context_menu;
pub mod control;
mod corners;
mod countdown_line;
mod countdown_timeline;
mod css_shadow;
mod divider;
mod error_details;
mod error_line;
mod eyebrow;
mod faded;
mod failure_notice;
mod fast_value_glide;
mod floating_logo;
pub mod focus;
mod heart;
mod help_tag;
mod inks;
mod item;
mod kept_measure;
mod key_step;
mod line_endings;
mod list_anchor;
mod list_splice;
mod logo;
mod logo_motion;
mod measured_height;
mod measured_leaf;
mod measured_text;
mod menu;
mod menu_line;
mod menu_opener;
mod menu_view;
mod modal_overlay;
mod motion_settings;
mod moved_down;
pub mod next_frame;
mod notice;
mod pasteboard;
mod play_pause_control;
mod playback_wake;
mod pop_up_button;
mod popover;
mod presentations;
mod progress_indicator;
mod qr_code;
mod restore_code_page;
pub mod ring;
mod row;
mod search_failure;
mod section;
pub mod shot_elements;
mod side_pause;
mod spinner;
mod stars;
mod status_chip;
mod status_glyph;
mod switch;
mod tab_row;
mod text_width;
mod ticking_label;
pub mod track_row_bounds;
mod virtual_rows;
mod visible_positions;
mod window_frame;

pub use accent_picker::GpuiAccentPicker;
pub use alert::{AlertButtonRole, GpuiAlert, GpuiAlertButton};
pub use anchor::AnchorBounds;
pub use button::{ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton};
pub use checkbox::GpuiCheckbox;
pub use context_menu::ContextMenu;
pub use corners::rounded;
pub use countdown_line::CountdownLine;
pub use countdown_timeline::CountdownTimeline;
pub use css_shadow::css_shadow;
pub use divider::GpuiDivider;
pub use error_details::{
    error_details_alert, error_details_opener, GpuiErrorDetails, GpuiErrorDetailsText,
};
pub use error_line::GpuiErrorLine;
pub use eyebrow::GpuiEyebrow;
pub use faded::Faded;
pub use failure_notice::{FailedReadNotice, FailureNotice, LibraryReadFailure};
pub use fast_value_glide::GlideFrames;
pub use floating_logo::{FloatingLogo, LogoSlot};
pub use heart::Heart;
pub use help_tag::GpuiHelpTag;
pub use item::GpuiItem;
pub use kept_measure::KeptMeasure;
pub use key_step::{key_read, ArrowPress, KeyStep};
pub use line_endings::GpuiKeptLineEndings;
pub use list_anchor::{keep_anchor, top_anchor};
pub use list_splice::{resize_run, splice_changed};
pub use logo::{Logo, LogoPieces};
pub use logo_motion::LogoPose;
pub use measured_height::MeasuredHeight;
pub use measured_leaf::leaf;
pub use measured_text::{GpuiMeasuredText, TextFit};
pub use menu::{
    pop_up_entries, GpuiMenuItem, MenuAccessory, MenuDetail, MenuEntry, MenuLines,
    MenuProgressMark, MenuSubmenu, PopUpChoose, PopUpEntry, PopUpOption, SubmenuOpened,
};
pub use menu_opener::MenuOpener;
pub use menu_view::{GpuiMenu, GpuiMenuInPlace, MenuEvent, MenuKind, MenuPlacement, MenuRequest};
pub use modal_overlay::{face_shadow, modal_overlay, raised_shadow};
pub use motion_settings::MotionSettings;
pub use moved_down::MovedDown;
pub use notice::{
    notice_glyph_icon, GpuiNotice, NoticeAction, NoticeButtons, NoticeCentered, NoticeDetails,
    NoticeDismiss, NoticeHeading, NoticeLook, NoticeOpening, NoticeRow,
};
pub use pasteboard::Pasteboard;
pub use play_pause_control::{PlayPauseControl, PlayPauseLook};
pub use playback_wake::{playback_fill, PixelWake};
pub use pop_up_button::{GpuiPopUpButton, PopUpButtonFace, PopUpFace, POP_UP_HEIGHT};
pub use popover::{GpuiPopover, PopoverArrow, PopoverPlacement};
pub use presentations::{
    AlertAnswer, AlertRequest, AlertSuppression, EntitySheet, PopoverRequest, PresentationId,
    Presentations, SheetFace, SheetRequest, WindowAction, PRESENTED_CONTEXT,
};
pub use progress_indicator::progress_indicator;
pub use qr_code::GpuiQrCode;
pub use restore_code_page::{PagePoint, PageSegment, PageShape, PageWords, RestoreCodePage};
pub use row::{spoken_row_name, GpuiRow, RowPress, RowPressKind, RowText, RowValue, ROW_HEIGHT};
pub use search_failure::search_failure;
pub use section::GpuiSection;
pub use side_pause::{GpuiSidePause, SidePauseAnswer};
pub use spinner::{named_wait, turning, GpuiSpinner};
pub use stars::Stars;
pub use status_chip::StatusChip;
pub use status_glyph::StatusGlyph;
pub use switch::GpuiSwitch;
pub use tab_row::tab_row_keys;
pub use text_width::{line_width, shaped_line, shaped_width, wrapped_text, WrappedText};
pub use ticking_label::TickingLabel;
pub use virtual_rows::VirtualRows;
pub use visible_positions::{VisibleData, VisiblePositions};
pub use window_frame::WindowFrame;

#[cfg(debug_assertions)]
pub mod test_work;
pub mod view_work_counter;
