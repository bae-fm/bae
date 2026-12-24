//! Work limits for pictures and covers.

use crate::WorkBudget;

/// A press on a tile of the pictures sheet: the viewer's picture and flag arrive in one answer,
/// and a source's picture in one more.
pub fn picture_pick(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the flag and the picture")
}

/// A press on Use as main, whose write changes the kept pictures and the picked picture.
pub fn picture_main(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the pictures and the picked picture")
}

/// A press on a button of the pictures sheet, whose write or dialog answers once.
pub fn picture_action(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the answer")
}

/// An arrow in the cover sheet: the gallery's answer and the preview's picture each arrive.
pub fn cover_browse(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the key, its release, the gallery and the picture")
}

/// An arrow that scrolls the cover sheet's list, after which `pictures` pictures arrive, each
/// on its own.
pub fn cover_step(interaction: &'static str, pictures: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(pictures + 3, "GPUI draws the key, its release, the gallery and each picture")
}

/// A press on Retry after the sheet's first read failed, which shows `pictures` pictures: each
/// one's tile and the preview's arrive.
pub fn cover_retry(interaction: &'static str, pictures: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        pictures + 4,
        "GPUI draws the press, the release, the gallery and each picture",
    )
}

/// A press that saves the picture in view, whose answer closes the sheet.
pub fn cover_save(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the key, its release and the save's answer")
}

/// A press that opens the cover sheet's lightbox, for which `images` pictures and thumbnails
/// arrive, each on its own.
pub fn cover_lightbox_open(interaction: &'static str, images: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        images + 4,
        "GPUI draws the press, the release, the lightbox, each image and the picture's text",
    )
}

/// Two presses in a row on a tile, which open the lightbox, for which `images` pictures and
/// thumbnails arrive.
pub fn cover_lightbox_double_press(interaction: &'static str, images: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        images + 5,
        "GPUI draws the two presses and releases, the lightbox and each image",
    )
}

/// Two presses in a row on a tile that is off, which change nothing.
pub fn cover_off_double_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(4, "GPUI draws the two presses and releases")
}

/// A press that closes the cover sheet's lightbox.
pub fn cover_lightbox_close(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the sheet again")
}

/// A new version of the picture in the cover sheet's lightbox, which reaches the lightbox, the
/// preview and the tile.
pub fn cover_lightbox_update(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(5, "GPUI draws the gallery, then each new image as it arrives")
}

/// A drag that selects text in the cover sheet's lightbox.
pub fn cover_lightbox_select(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the drag and the release")
}

/// A press on a button of the cover sheet that writes nothing to wait for.
pub fn cover_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the answer")
}

/// A scroll of the cover sheet's list that brings `pictures` tiles into view, each of whose
/// pictures arrives on its own.
pub fn cover_scroll(interaction: &'static str, pictures: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(pictures + 2, "GPUI draws the wheel, then each picture as it arrives")
}
