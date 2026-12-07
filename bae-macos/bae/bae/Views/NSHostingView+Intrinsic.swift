import AppKit
import SwiftUI

extension NSHostingView where Content == AnyView {
    /// A hosting view that sizes itself to its content and draws under no
    /// safe area.
    @MainActor
    static func intrinsic() -> NSHostingView<AnyView> {
        let view = NSHostingView(rootView: AnyView(EmptyView()))
        view.sizingOptions = [.intrinsicContentSize]
        view.safeAreaRegions = []
        return view
    }

    /// A hosting view that takes the frame its parent gives and draws under
    /// no safe area.
    @MainActor
    static func fixed() -> NSHostingView<AnyView> {
        let view = NSHostingView(rootView: AnyView(EmptyView()))
        view.sizingOptions = []
        view.safeAreaRegions = []
        return view
    }
}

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
