import BaeKit
import BaeKitServices
import Foundation

/// The grid's height, its row height and its columns, which size the list's
/// window.
struct AlbumGridScreen: Equatable {
    let height: CGFloat
    let rowHeight: CGFloat
    let columns: Int

    @MainActor
    func fit(_ list: AlbumList) {
        list.fit(height: height, rowHeight: rowHeight, columns: columns)
    }
}
