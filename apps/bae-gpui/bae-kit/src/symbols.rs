//! The Material Symbols the Windows and Linux boards use.

use gpui::{svg, Rgba, Styled, Svg};

use crate::theme::GpuiThemeIcon;

#[derive(Clone, Copy)]
pub struct GpuiSymbol {
    svg: &'static [u8],
    circled: bool,
}

macro_rules! drawing {
    ($name:literal) => {
        include_bytes!(concat!("../../../../generated/gpui/assets/Symbols/", $name, ".svg"))
    };
}

impl GpuiSymbol {
    pub const ADD: Self = Self::standard(drawing!("add"));
    pub const AIRPLAY: Self = Self::standard(drawing!("airplay"));
    pub const ARROW_DOWNWARD: Self = Self::standard(drawing!("arrow_downward"));
    pub const ARROW_UPWARD: Self = Self::standard(drawing!("arrow_upward"));
    pub const CANCEL: Self = Self::circled(drawing!("cancel"));
    pub const CHECK: Self = Self::standard(drawing!("check"));
    pub const CHECK_CIRCLE: Self = Self::circled(drawing!("check_circle"));
    pub const CHEVRON_LEFT: Self = Self::standard(drawing!("chevron_left"));
    pub const CHEVRON_RIGHT: Self = Self::standard(drawing!("chevron_right"));
    pub const CLOSE: Self = Self::standard(drawing!("close"));
    pub const CONTENT_COPY: Self = Self::standard(drawing!("content_copy"));
    pub const CROP_SQUARE: Self = Self::standard(drawing!("crop_square"));
    pub const ERROR: Self = Self::circled(drawing!("error"));
    pub const FAVORITE: Self = Self::standard(drawing!("favorite"));
    pub const FAVORITE_BORDER: Self = Self::standard(drawing!("favorite_border"));
    pub const FOLDER: Self = Self::standard(drawing!("folder"));
    pub const GROUP_FILL: Self = Self::standard(drawing!("group_fill"));
    pub const INFO: Self = Self::circled(drawing!("info"));
    pub const IOS_SHARE: Self = Self::standard(drawing!("ios_share"));
    pub const KEEP: Self = Self::standard(drawing!("keep"));
    pub const KEYBOARD_ARROW_DOWN: Self = Self::standard(drawing!("keyboard_arrow_down"));
    pub const LAN: Self = Self::standard(drawing!("lan"));
    pub const LANGUAGE: Self = Self::circled(drawing!("language"));
    pub const LIST: Self = Self::standard(drawing!("list"));
    pub const LOCK_FILL: Self = Self::standard(drawing!("lock_fill"));
    pub const MORE_HORIZ: Self = Self::standard(drawing!("more_horiz"));
    pub const NORTH_EAST: Self = Self::standard(drawing!("north_east"));
    pub const PAUSE: Self = Self::standard(drawing!("pause"));
    pub const PLAY_ARROW: Self = Self::standard(drawing!("play_arrow"));
    pub const REFRESH: Self = Self::standard(drawing!("refresh"));
    pub const REMOVE: Self = Self::standard(drawing!("remove"));
    pub const REPEAT: Self = Self::standard(drawing!("repeat"));
    pub const RIGHT_PANEL_OPEN: Self = Self::standard(drawing!("right_panel_open"));
    pub const SCHEDULE: Self = Self::circled(drawing!("schedule"));
    pub const SEARCH: Self = Self::standard(drawing!("search"));
    pub const SHUFFLE: Self = Self::standard(drawing!("shuffle"));
    pub const SKIP_NEXT: Self = Self::standard(drawing!("skip_next"));
    pub const SKIP_PREVIOUS: Self = Self::standard(drawing!("skip_previous"));
    pub const SPEAKER: Self = Self::standard(drawing!("speaker"));
    pub const SPEAKER_FILL: Self = Self::standard(drawing!("speaker_fill"));
    pub const STOP: Self = Self::standard(drawing!("stop"));
    pub const TV: Self = Self::standard(drawing!("tv"));
    pub const UNFOLD_MORE: Self = Self::standard(drawing!("unfold_more"));
    pub const VOLUME_DOWN: Self = Self::standard(drawing!("volume_down"));
    pub const VOLUME_MUTE: Self = Self::standard(drawing!("volume_mute"));
    pub const VOLUME_OFF: Self = Self::standard(drawing!("volume_off"));
    pub const VOLUME_UP: Self = Self::standard(drawing!("volume_up"));

    const fn standard(svg: &'static [u8]) -> Self {
        Self { svg, circled: false }
    }

    const fn circled(svg: &'static [u8]) -> Self {
        Self { svg, circled: true }
    }

    pub fn draw(self, role: GpuiThemeIcon, color: Rgba) -> Svg {
        let side = if self.circled { role.circle_symbol_size() } else { role.symbol_size() };
        svg().data(self.svg).size(side).flex_none().text_color(color)
    }
}
