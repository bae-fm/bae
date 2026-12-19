import SwiftUI

/// Where content that fills a screen takes its height from.
public enum IosScreenFill: Equatable, Sendable {
    /// The height a screen's scrolling content has under its bar and header.
    case height(CGFloat)
    /// The scroll view's height, which SwiftUI's layout gives, as under a bar
    /// with no header.
    case scrollView
}

extension EnvironmentValues {
    @Entry
    public var iosScreenFill = IosScreenFill.height(0)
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
    @Environment(\.iosScreenFill)
    private var fill

    func body(content: Content) -> some View {
        switch fill {
        case .scrollView:
            // The clear view takes the scroll view's height, so the stack
            // is at least that tall and no view reads the height.
            ZStack {
                Color.clear.containerRelativeFrame(.vertical)
                content
            }
            .frame(maxWidth: .infinity)
        case .height(let height):
            content.frame(maxWidth: .infinity, minHeight: height)
        }
    }
}
