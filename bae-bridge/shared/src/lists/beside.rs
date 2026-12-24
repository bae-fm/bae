//! The rows a list's read returns for an arrow key, sorted into what the key
//! does.

/// A row of a list's read for an arrow key: a release of the range, or the one
/// the key leaves behind.
pub struct BesideRow<Id, Position> {
    /// The release the row names.
    pub id: Id,
    /// Where the list shows the release.
    pub position: Position,
    /// Whether the key picks the release.
    pub is_picked: bool,
    /// Whether the key leaves the release behind, outside the range.
    pub left_behind: bool,
}

/// What an arrow key does in a list.
pub struct Beside<Id, Position> {
    /// The release the key picks.
    pub picked: Id,
    /// Where the list shows the picked release.
    pub position: Position,
    /// The range's releases, in the list's order.
    pub range: Vec<Id>,
    /// The release the key leaves behind.
    pub left: Option<Id>,
}

/// Sorts a read's `rows`, which come in the list's order, into what the key
/// does; `None` when no row is picked.
pub fn sort_beside<Id: Clone, Position>(
    rows: impl IntoIterator<Item = BesideRow<Id, Position>>,
) -> Option<Beside<Id, Position>> {
    let mut picked = None;
    let mut range = Vec::new();
    let mut left = None;
    for row in rows {
        if row.left_behind {
            left = Some(row.id);
            continue;
        }
        if row.is_picked {
            picked = Some((row.id.clone(), row.position));
        }
        range.push(row.id);
    }
    picked.map(|(picked, position)| Beside { picked, position, range, left })
}
