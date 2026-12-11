import BaeKit
import BaeKitViews
import SwiftUI

/// A disclosure chevron that points toward the reading direction when closed
/// and turns a quarter to point down when open, in either layout direction.
public struct DisclosureChevron: View {
    @CountsBody(DisclosureChevron.self)
    private var countsBody

    let isExpanded: Bool

    public init(
        isExpanded: Bool
    ) {
        self.isExpanded = isExpanded
    }

    @Environment(\.layoutDirection)
    private var layoutDirection

    public var body: some View {
        Image(systemName: "chevron.forward")
            .rotationEffect(.degrees(angle))
            .countsLayout(countsBody)
    }

    /// `chevron.forward` points left in a right-to-left layout, so its
    /// quarter turn to the bottom runs the other way.
    private var angle: Double {
        guard isExpanded else { return 0 }
        return layoutDirection == .rightToLeft ? -90 : 90
    }
}
