import BaeKit
import BaeKitViews
import SwiftUI

/// A scroll view as tall as its content, up to `maxHeight`, where it
/// scrolls. Until the content has been measured it takes the height its
/// container proposes; `onMeasure` hears each height measured, for a caller
/// that hides the view until then.
public struct ContentSizedScrollView<Content: View>: View {
    @CountsBody(ContentSizedScrollView.self)
    private var countsBody

    let maxHeight: CGFloat
    var onMeasure: (CGFloat) -> Void = { _ in }
    @ViewBuilder
    let content: Content

    public init(
        maxHeight: CGFloat,
        onMeasure: @escaping (CGFloat) -> Void = { _ in },
        @ViewBuilder content: () -> Content
    ) {
        self.maxHeight = maxHeight
        self.onMeasure = onMeasure
        self.content = content()
    }

    @State
    private var contentHeight: CGFloat?

    public var body: some View {
        ScrollView {
            content
                .onGeometryChange(for: CGFloat.self, of: { $0.size.height }) {
                    contentHeight = $0
                    onMeasure($0)
                }
        }
        .scrollBounceBehavior(.basedOnSize)
        .frame(height: contentHeight.map { min($0, maxHeight) })
        .countsLayout(countsBody)
    }
}
