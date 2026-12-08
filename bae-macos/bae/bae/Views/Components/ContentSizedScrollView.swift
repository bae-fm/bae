import BaeKit
import SwiftUI

/// A scroll view as tall as its content, up to `maxHeight`, where it
/// scrolls. Until the content has been measured it takes the height its
/// container proposes; `onMeasure` hears each height measured, for a caller
/// that hides the view until then.
struct ContentSizedScrollView<Content: View>: View {
    @CountsBody(ContentSizedScrollView.self)
    private var countsBody

    let maxHeight: CGFloat
    var onMeasure: (CGFloat) -> Void = { _ in }
    @ViewBuilder
    let content: Content

    @State
    private var contentHeight: CGFloat?

    var body: some View {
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
