//! The release an arrow key picks among the releases a fake's list shows.

/// The release an arrow key picks among `releases`, which are in the list's order, moving down
/// it, or up it when `upward`: the next one past the last of those `asked` for going down, or
/// past the first of them going up, and that one itself when none is past it. With none of them
/// shown, the first release at or past the position `top`.
pub(crate) fn release_beside<R: Clone>(
    releases: &[R],
    asked: impl Fn(&R) -> bool,
    position: impl Fn(&R) -> u64,
    top: u64,
    upward: bool,
) -> Option<R> {
    let mut among = releases.iter().enumerate().filter(|(_, release)| asked(release));
    let start = if upward { among.next() } else { among.next_back() };
    let found = match start {
        Some((start, _)) => {
            let next = if upward { start.checked_sub(1) } else { Some(start + 1) };
            next.and_then(|next| releases.get(next)).or_else(|| releases.get(start))
        }
        None => releases.iter().find(|release| position(release) >= top),
    };
    found.cloned()
}
