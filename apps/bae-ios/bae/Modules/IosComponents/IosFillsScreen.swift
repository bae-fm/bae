import SwiftUI

extension EnvironmentValues {
    /// The height a screen's scrolling content has under its bar and header,
    /// which content that fills the screen takes.
    @Entry
    public var iosScreenRemainingHeight: CGFloat = 0

    /// Whether content that fills the screen takes its scroll view's height
    /// from SwiftUI's layout, as under a bar with no header.
    @Entry
    public var iosFillsScrollView = false
}

extension View {
    /// Take at least the height left of the screen under its bar and header,
    /// centring the content in it, as a notice that fills an empty or failed
    /// screen.
    public func iosFillsScreen() -> some View {
        modifier(IosFillsScreen())
    }
}

private struct IosFillsScreen: ViewModifier {
    @Environment(\.iosScreenRemainingHeight)
    private var height
    @Environment(\.iosFillsScrollView)
    private var fillsScrollView

    func body(content: Content) -> some View {
        if fillsScrollView {
            // The clear view takes the scroll view's height, so the stack
            // is at least that tall and no view reads the height.
            ZStack {
                Color.clear.containerRelativeFrame(.vertical)
                content
            }
            .frame(maxWidth: .infinity)
        }
        else {
            content.frame(maxWidth: .infinity, minHeight: height)
        }
    }
}
