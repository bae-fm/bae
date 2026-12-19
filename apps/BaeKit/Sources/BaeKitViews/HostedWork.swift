import SwiftUI

/// The work counter of a view's window (`viewWorkCounter`), with which
/// content that the view hosts in a window of its own, such as a menu, a
/// popover or an alert's accessory, counts its work. An optimized build
/// counts nothing.
public struct HostedWork: DynamicProperty {
    #if DEBUG
        @Environment(\.viewWorkCounter)
        private var counter
    #endif

    public init() {}

    /// `content`, counting its work with the window's views.
    @MainActor
    public func install(on content: AnyView) -> AnyView {
        #if DEBUG
            AnyView(content.environment(\.viewWorkCounter, counter))
        #else
            content
        #endif
    }
}
