//! The embedded drawing assets for GPUI views.

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

macro_rules! symbols {
    ($($file:literal),+ $(,)?) => {
        &[$(($file, include_bytes!(concat!(
            "../../../../generated/gpui/assets/Symbols/", $file
        )))),+]
    };
}

static SYMBOLS: &[(&str, &[u8])] = symbols!(
    "add.svg",
    "check.svg",
    "chevron_left.svg",
    "chevron_right.svg",
    "close.svg",
    "content_copy.svg",
    "crop_square.svg",
    "error.svg",
    "expand_less.svg",
    "expand_more.svg",
    "info.svg",
    "keyboard_arrow_down.svg",
    "list.svg",
    "more_horiz.svg",
    "remove.svg",
    "search.svg",
    "shuffle.svg",
    "check_circle.svg",
    "favorite.svg",
    "favorite_border.svg",
    "language.svg",
    "refresh.svg",
    "lan.svg",
    "unfold_more.svg",
    "group_fill.svg",
    "lock_fill.svg",
    "north_east.svg",
    "speaker.svg",
    "tv.svg",
    "airplay.svg",
    "pause.svg",
    "play_arrow.svg",
    "schedule.svg",
    "stop.svg",
    "volume_up.svg",
    "volume_mute.svg",
    "arrow_downward.svg",
    "arrow_upward.svg",
    "cancel.svg",
    "download.svg",
    "folder.svg",
    "ios_share.svg",
    "right_panel_open.svg",
    "skip_previous.svg",
    "skip_next.svg",
    "repeat.svg",
    "repeat_one.svg",
    "speaker_fill.svg",
    "keep.svg",
    "volume_down.svg",
    "volume_off.svg"
);

pub fn symbol_bytes(path: &str) -> Option<&'static [u8]> {
    SYMBOLS.iter().find(|(name, _)| *name == path).map(|(_, bytes)| *bytes)
}

pub struct GpuiAssets;

impl AssetSource for GpuiAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(symbol_bytes(path).map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(SYMBOLS
            .iter()
            .map(|(name, _)| *name)
            .filter(|name| name.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

pub fn site_mark_bytes(kind: crate::SiteMarkKind) -> Option<&'static [u8]> {
    use crate::SiteMarkKind::*;

    macro_rules! site_mark {
        ($name:literal) => {
            Some(include_bytes!(concat!(
                "../../../../generated/gpui/assets/",
                $name,
                ".imageset/",
                $name,
                ".svg"
            )))
        };
    }

    match kind {
        Wikipedia => site_mark!("wikipedia"),
        Wikidata => site_mark!("wikidata"),
        Discogs => site_mark!("discogs"),
        AllMusic => site_mark!("allmusic"),
        AppleMusic => site_mark!("applemusic"),
        Bandcamp => site_mark!("bandcamp"),
        Deezer => site_mark!("deezer"),
        Facebook => site_mark!("facebook"),
        Genius => site_mark!("genius"),
        Instagram => site_mark!("instagram"),
        MusikSammler => site_mark!("musiksammler"),
        SoundCloud => site_mark!("soundcloud"),
        Spotify => site_mark!("spotify"),
        YouTube => site_mark!("youtube"),
        RateYourMusic => Some(RATE_YOUR_MUSIC),
        Website => None,
    }
}

const RATE_YOUR_MUSIC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <defs>
    <mask id="marks" maskUnits="userSpaceOnUse" x="0" y="0" width="24" height="24">
      <circle cx="12" cy="12" r="11" fill="white"/>
      <path d="M.5 10C5 6.5 9 9.5 12 8.5S18 4.5 23.5 6.5M.5 15.5C6 11.5 10 14.5 14 13S19.5 10 23.5 12"
        fill="none" stroke="black" stroke-width="1.6"/>
      <circle cx="16.5" cy="16" r="2" fill="black"/>
    </mask>
  </defs>
  <rect transform="translate(.364 .364) scale(.6364)" width="24" height="24" mask="url(#marks)"/>
</svg>"#;

pub const LOGO_WORD: &[u8] =
    include_bytes!(concat!("../../../../generated/gpui/assets/Logos/", "bae-word.svg"));
