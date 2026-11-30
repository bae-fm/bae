import BaeKit
import SwiftUI

/// The grid's height, its row height and its columns, which size the list's
/// window.
struct AlbumGridScreen: Equatable {
    let height: CGFloat
    let rowHeight: CGFloat
    let columns: Int

    init(height: CGFloat, rowHeight: CGFloat, columns: Int) {
        self.height = height
        self.rowHeight = rowHeight
        self.columns = columns
    }

    init(_ geometry: GeometryProxy, _ metrics: AlbumGridMetrics) {
        self.init(
            height: geometry.size.height,
            rowHeight: metrics.rowHeight,
            columns: metrics.columnCount
        )
    }

    @MainActor
    func fit(_ list: AlbumList) {
        list.fit(height: height, rowHeight: rowHeight, columns: columns)
    }
}
