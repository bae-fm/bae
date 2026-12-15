import AppKit
import SwiftUI

/// A hosting view that sizes itself to its content, draws under no safe
/// area, and runs `onResize` each time its content's size changes, so that
/// its parent measures it again only then.
public final class ResizeReportingHostingView: NSHostingView<AnyView> {
    public var onResize: () -> Void = {}

    public convenience init() {
        self.init(rootView: AnyView(EmptyView()))
    }

    public required init(rootView: AnyView) {
        super.init(rootView: rootView)
        sizingOptions = [.intrinsicContentSize]
        safeAreaRegions = []
    }

    @available(*, unavailable)
    public required init?(coder: NSCoder) { nil }

    public override func invalidateIntrinsicContentSize() {
        super.invalidateIntrinsicContentSize()
        onResize()
    }
}
