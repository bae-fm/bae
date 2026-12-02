import AppKit
import SwiftUI

/// One slot of the grid: the SwiftUI view of a card, a heading or the detail,
/// which the grid's document places by its frame.
final class AlbumGridSlotView: NSHostingView<AnyView> {
    init(root: AnyView) {
        super.init(rootView: root)
        sizingOptions = []
        safeAreaRegions = []
        wantsLayer = true
    }

    /// A slot draws outside its frame: the detail's shadow falls on the rows
    /// around it. The slot's own SwiftUI clip bounds what it shows.
    override var clipsToBounds: Bool {
        get { false }
        set {}
    }

    @available(*, unavailable)
    required init(rootView: AnyView) {
        fatalError("init(rootView:) is not used")
    }

    @available(*, unavailable)
    @MainActor
    @objc
    required dynamic init?(coder: NSCoder) { nil }
}
