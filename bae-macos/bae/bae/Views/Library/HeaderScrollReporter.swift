import SwiftUI

extension View {
    /// Feeds this scrollable view's offset into the environment
    /// `HeaderCollapse`. Apply directly to the `ScrollView` or `List` being
    /// observed. No-op when no `HeaderCollapse` is in the environment (shots,
    /// contexts without a collapsing header).
    func reportsHeaderScroll() -> some View {
        modifier(HeaderScrollReporter())
    }
}

private struct HeaderScrollReporter: ViewModifier {
    @Environment(HeaderCollapse.self)
    private var headerCollapse: HeaderCollapse?

    func body(content: Content) -> some View {
        content
            .onScrollGeometryChange(for: Double.self) { geometry in
                // Clamp to the scrollable span: rubber-band overscroll is not
                // scrolling, and the elastic snap-back at the bottom edge must
                // not register as upward travel (it would trip the model's
                // expand hysteresis on every bounce).
                let offset =
                    geometry.contentOffset.y + geometry.contentInsets.top
                let span =
                    geometry.contentSize.height + geometry.contentInsets.top
                    + geometry.contentInsets.bottom
                    - geometry.containerSize.height
                return min(max(offset, 0), max(span, 0))
            } action: { _, offset in
                headerCollapse?.reportScroll(offset: offset)
            }
    }
}
