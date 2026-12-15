//! Which picture of a gallery a screen shows, where it stands among them, and
//! how the pictures are grouped by source.

/// The source a group of a gallery's pictures comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GalleryGroupKind {
    /// The release's saved cover, when no listed picture is it.
    Cover,
    /// The release's image files, or the folder's.
    ReleaseFiles,
    /// The pictures embedded in the audio's tags.
    Embedded,
    /// A catalog's pictures, under the service's proper name (*Discogs*,
    /// *Cover Art Archive*).
    Catalog { source_name: String },
}

/// The pictures of one source, which a screen draws under the source's name:
/// how many there are, as the read's statement counted them, and whether this
/// device still waits for the source's list, which a group that holds at most
/// the saved cover shows with a spinner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryGroup<Picture> {
    pub kind: GalleryGroupKind,
    pub count: u32,
    pub waiting: bool,
    pub pictures: Vec<Picture>,
}

/// The pictures before and after the shown one, wrapping around the ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryNeighbours<Key> {
    pub previous: Key,
    pub next: Key,
}

/// The picture a gallery shows, the source it is in, its place among all the
/// gallery's pictures counted from zero, how many pictures there are, as the
/// read's statement counted them, and the keys of the pictures before and
/// after it. A lone picture has no neighbours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryShown<Picture, Key> {
    pub picture: Picture,
    pub group: GalleryGroupKind,
    pub position: u32,
    pub total: u32,
    pub neighbours: Option<GalleryNeighbours<Key>>,
}

impl<Picture: Clone, Key: PartialEq> GalleryShown<Picture, Key> {
    /// The picture shown among `pictures`, which list every picture with the
    /// kind of its group in the order the screen walks them, each named by
    /// `key`: the one `focus` names while the gallery has it, otherwise
    /// `initial`, otherwise the first. `total` is the statement's count of
    /// the pictures. A gallery with no pictures shows none.
    pub fn of(
        pictures: &[(&GalleryGroupKind, &Picture)],
        total: u32,
        key: impl Fn(&Picture) -> Key,
        focus: Option<&Key>,
        initial: Option<&Key>,
    ) -> Option<Self>
    where
        Key: Clone,
    {
        let keys: Vec<Key> = pictures.iter().map(|(_, picture)| key(picture)).collect();
        let place = |wanted: Option<&Key>| keys.iter().position(|key| Some(key) == wanted);
        let position = place(focus).or_else(|| place(initial)).or(if keys.is_empty() {
            None
        } else {
            Some(0)
        })?;
        let neighbours = (keys.len() > 1).then(|| GalleryNeighbours {
            previous: keys[(position + keys.len() - 1) % keys.len()].clone(),
            next: keys[(position + 1) % keys.len()].clone(),
        });
        let (group, picture) = pictures[position];
        Some(Self {
            picture: picture.clone(),
            group: group.clone(),
            position: position as u32,
            total,
            neighbours,
        })
    }
}

#[cfg(test)]
#[path = "gallery_shown_tests.rs"]
mod tests;
