import SwiftUI

extension EnvironmentValues {
    /// The height a screen's scrolling content has under its bar and header,
    /// which content that fills the screen takes.
    @Entry
    public var iosScreenRemainingHeight: CGFloat = 0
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

    func body(content: Content) -> some View {
        content.frame(maxWidth: .infinity, minHeight: height)
    }
}
