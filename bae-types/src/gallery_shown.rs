//! Which picture of a gallery a screen shows, and where it stands among them.

/// The pictures before and after the shown one, wrapping around the ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryNeighbours<Key> {
    pub previous: Key,
    pub next: Key,
}

/// The picture a gallery shows: its key, its place among all the gallery's
/// pictures counted from zero, how many pictures there are, and the pictures
/// before and after it. A lone picture has no neighbours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryShown<Key> {
    pub key: Key,
    pub position: u32,
    pub total: u32,
    pub neighbours: Option<GalleryNeighbours<Key>>,
}

impl<Key: Clone + PartialEq> GalleryShown<Key> {
    /// The picture shown among `keys`, which list every picture in the order
    /// the screen walks them: the one `focus` names while the gallery has it,
    /// otherwise `initial`, otherwise the first. A gallery with no pictures
    /// shows none.
    pub fn of(keys: &[Key], focus: Option<&Key>, initial: Option<&Key>) -> Option<Self> {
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
        Some(Self {
            key: keys[position].clone(),
            position: position as u32,
            total: keys.len() as u32,
            neighbours,
        })
    }
}

#[cfg(test)]
#[path = "gallery_shown_tests.rs"]
mod tests;
