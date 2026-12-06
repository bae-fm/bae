import Foundation

/// The scroll offset a list keeps while it is out of view, from the top of
/// its content: the browse session owns one for each list, so that a list
/// built again when the person comes back starts where it was left, and the
/// first list built starts at its top.
@MainActor
final class KeptScroll {
    private(set) var offset: Double = 0

    /// The list scrolled to `offset`: it keeps the offset, and the heading
    /// follows it.
    func scrolled(to offset: Double, heading: HeaderCollapse?) {
        self.offset = offset
        heading?.reportScroll(offset: offset)
    }

    /// The list appeared at its kept offset: the heading matches it at once.
    func appeared(heading: HeaderCollapse?) {
        heading?.reportScroll(offset: offset)
    }
}
