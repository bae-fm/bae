//! What an arrow key picks among the releases a fake's list shows.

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

/// The release [`release_beside`] picks, with the releases from the one `anchor` names to it, in
/// the list's order, or it alone when the list shows no anchor.
pub(crate) fn extend_beside<R: Clone>(
    releases: &[R],
    asked: impl Fn(&R) -> bool,
    anchor: impl Fn(&R) -> bool,
    position: impl Fn(&R) -> u64,
    top: u64,
    upward: bool,
) -> Option<(R, Vec<R>)> {
    let picked = release_beside(releases, asked, &position, top, upward)?;
    let to = releases
        .iter()
        .position(|release| position(release) == position(&picked))
        .expect("the release picked is one of the releases");
    let from = releases.iter().position(anchor).unwrap_or(to);
    Some((picked, releases[from.min(to)..=from.max(to)].to_vec()))
}
