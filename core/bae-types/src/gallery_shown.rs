//! Which picture of a gallery a screen shows, and where it stands among them.

/// The pictures before and after the shown one, wrapping around the ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryNeighbours<Key> {
    pub previous: Key,
    pub next: Key,
}

/// The picture a gallery shows, the group it is in, its place among all the
/// gallery's pictures counted from zero, how many pictures there are, as the
/// caller counted them, and the keys of the pictures before and after it. A
/// lone picture has no neighbours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryShown<Picture, Key, Group> {
    pub picture: Picture,
    pub group: Group,
    pub position: u32,
    pub total: u32,
    pub neighbours: Option<GalleryNeighbours<Key>>,
}

impl<Picture: Clone, Key: PartialEq + Clone, Group: Clone> GalleryShown<Picture, Key, Group> {
    /// The picture shown among `pictures`, which list every picture with its
    /// group in the order the screen walks them, each named by `key`: the one
    /// `focus` names while the gallery has it, otherwise `initial`, otherwise
    /// the first. `total` is the count of the pictures. A gallery with no
    /// pictures shows none.
    pub fn of(
        pictures: &[(&Group, &Picture)],
        total: u32,
        key: impl Fn(&Picture) -> Key,
        focus: Option<&Key>,
        initial: Option<&Key>,
    ) -> Option<Self> {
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
