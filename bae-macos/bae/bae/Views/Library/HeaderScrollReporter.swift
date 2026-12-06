import SwiftUI

extension View {
    /// Feeds this scrollable view's offset into the environment
    /// `HeaderCollapse`. Apply directly to the `ScrollView` or `List` being
    /// observed. No-op when no `HeaderCollapse` is in the environment (shots,
    /// contexts without a collapsing header).
    ///
    /// With `keeping`, the view also stores each offset it reports there, and
    /// reports the offset already stored as it appears, so that the header
    /// matches a view that returns to its kept scroll from its first frame.
    func reportsHeaderScroll(keeping kept: KeptScroll? = nil) -> some View {
        modifier(HeaderScrollReporter(kept: kept))
    }
}

extension View {
    /// Marks this view as one that does not scroll, such as an empty state, an
    /// error or a list still reading: it is at its top, so the environment
    /// `HeaderCollapse` expands as it appears. No-op when no `HeaderCollapse`
    /// is in the environment.
    func restsAtHeaderTop() -> some View {
        modifier(HeaderRestsAtTop())
    }
}

private struct HeaderRestsAtTop: ViewModifier {
    @Environment(HeaderCollapse.self)
    private var headerCollapse: HeaderCollapse?

    func body(content: Content) -> some View {
        content.onAppear { headerCollapse?.reportScroll(offset: 0) }
    }
}

private struct HeaderScrollReporter: ViewModifier {
    let kept: KeptScroll?
    @Environment(HeaderCollapse.self)
    private var headerCollapse: HeaderCollapse?

    func body(content: Content) -> some View {
        content
            .onAppear {
                kept?.appeared(heading: headerCollapse)
            }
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
                if let kept {
                    kept.scrolled(to: offset, heading: headerCollapse)
                }
                else {
                    headerCollapse?.reportScroll(offset: offset)
                }
            }
    }
}
