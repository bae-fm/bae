import AppKit
import SwiftUI

extension NSHostingView where Content == AnyView {
    /// A hosting view that sizes itself to its content and draws under no
    /// safe area.
    @MainActor
    public static func intrinsic() -> NSHostingView<AnyView> {
        let view = NSHostingView(rootView: AnyView(EmptyView()))
        view.sizingOptions = [.intrinsicContentSize]
        view.safeAreaRegions = []
        return view
    }

    /// A hosting view that takes the frame its parent gives and draws under
    /// no safe area.
    @MainActor
    public static func fixed() -> NSHostingView<AnyView> {
        let view = NSHostingView(rootView: AnyView(EmptyView()))
        view.sizingOptions = []
        view.safeAreaRegions = []
        return view
    }
}
