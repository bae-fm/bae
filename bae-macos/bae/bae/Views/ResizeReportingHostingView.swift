import AppKit
import SwiftUI

/// A hosting view that sizes itself to its content, draws under no safe
/// area, and runs `onResize` each time its content's size changes, so that
/// its parent measures it again only then.
final class ResizeReportingHostingView: NSHostingView<AnyView> {
    var onResize: () -> Void = {}

    convenience init() {
        self.init(rootView: AnyView(EmptyView()))
    }

    required init(rootView: AnyView) {
        super.init(rootView: rootView)
        sizingOptions = [.intrinsicContentSize]
        safeAreaRegions = []
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func invalidateIntrinsicContentSize() {
        super.invalidateIntrinsicContentSize()
        onResize()
    }
}
