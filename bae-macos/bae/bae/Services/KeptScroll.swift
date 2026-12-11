import Foundation

/// The scroll offset a list keeps while it is out of view, from the top of
/// its content: the browse session owns one for each list, so that a list
/// built again when the person comes back starts where it was left, and the
/// first list built starts at its top.
@MainActor
public final class KeptScroll {
    public init() {}

    public private(set) var offset: Double = 0

    /// The list scrolled to `offset`, which it keeps.
    public func scrolled(to offset: Double) {
        self.offset = offset
    }
}
