import BaeKitViews
import SwiftUI

/// The sizes a layout's views answered in this layout, by the width proposed
/// to them, so that each view is asked once for each width.
struct MeasuredSizes {
    private var sizes: [[(width: CGFloat?, size: CGSize)]]

    init(views: Int) {
        sizes = Array(repeating: [], count: views)
    }

    mutating func size(
        of view: LayoutSubview,
        at index: Int,
        width: CGFloat?
    ) -> CGSize {
        if let known = sizes[index].first(where: { $0.width == width }) {
            return known.size
        }
        let size = view.sizeThatFits(
            ProposedViewSize(width: width, height: nil)
        )
        sizes[index].append((width, size))
        return size
    }
}

/// A layout that asks each view its size once for each width, and gives no
/// guide.
protocol MeasuringLayout: GuidelessLayout where Cache == MeasuredSizes {}

extension MeasuringLayout {
    func makeCache(subviews: Subviews) -> MeasuredSizes {
        MeasuredSizes(views: subviews.count)
    }
}
