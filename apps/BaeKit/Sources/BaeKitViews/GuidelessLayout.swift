import SwiftUI

/// A layout that gives no alignment guide of its own. SwiftUI's default asks
/// every view in a layout for its explicit guides each time something above
/// asks the layout; this one answers none without asking, so it is aligned by
/// its frame alone.
public protocol GuidelessLayout: Layout {}

extension GuidelessLayout {
    public func explicitAlignment(
        of guide: HorizontalAlignment,
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout Cache
    ) -> CGFloat? {
        nil
    }

    public func explicitAlignment(
        of guide: VerticalAlignment,
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout Cache
    ) -> CGFloat? {
        nil
    }
}
