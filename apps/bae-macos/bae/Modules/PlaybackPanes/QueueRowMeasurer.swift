import AppKit
import SwiftUI

/// Measures the height of the rows that the table asks their content for, and
/// keeps each answer for what the row shows and the column's width.
@MainActor
final class QueueRowMeasurer {
    private struct Key: Hashable {
        // periphery:ignore - the synthesized Hashable keys the cache on both
        // fields, which nothing reads.
        let shown: QueueRowShown
        // periphery:ignore - see `shown`.
        let width: Int
    }

    private var heights: [Key: CGFloat] = [:]
    private let hosting = NSHostingController(rootView: AnyView(EmptyView()))

    /// The height of `view`, which draws `shown`, at `width`.
    func height(
        of shown: QueueRowShown,
        width: CGFloat,
        view: () -> AnyView
    ) -> CGFloat {
        let key = Key(shown: shown, width: Int(width))
        if let height = heights[key] { return height }
        hosting.rootView = view()
        let height =
            hosting.sizeThatFits(
                in: CGSize(
                    width: max(width, 1),
                    height: .greatestFiniteMagnitude
                )
            )
            .height
        heights[key] = height
        return height
    }
}
