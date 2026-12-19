import SwiftUI

/// A scrolling column of `IosSection`s. Each section sets the space above
/// it, so the column adds none: a `ScrollView` would otherwise set its
/// children 8 pt apart. `onContentHeight` takes the column's height, which a
/// sheet as tall as its content needs.
///
/// A function and no `View`, so the views in the column stay part of the
/// caller's body, which counts their work.
@MainActor
public func iosSectionScroll<Content: View>(
    onContentHeight: @escaping (CGFloat) -> Void = { _ in },
    @ViewBuilder content: () -> Content
) -> some View {
    ScrollView {
        VStack(spacing: 0) {
            content()
        }
        .onGeometryChange(for: CGFloat.self) { proxy in
            proxy.size.height
        } action: { height in
            onContentHeight(height)
        }
    }
}
