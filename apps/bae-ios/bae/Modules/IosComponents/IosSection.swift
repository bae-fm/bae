import BaeKit
import BaeKitViews
import SwiftUI

/// A section of a settings screen: its `title` as a prominent header over its
/// `IosList`, and its `note` under the list in secondary text. `flush` drops
/// the space around it, for a section inside something that sets its own,
/// such as a step of a flow.
/// A screen scrolls its sections in an `iosSectionScroll`.
public struct IosSection<Content: View>: View {
    @CountsBody(IosSection.self)
    private var countsBody

    private let title: Text?
    private let note: Text?
    private let isFlush: Bool
    private let content: Content

    public init(
        _ title: Text? = nil,
        note: Text? = nil,
        flush: Bool = false,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.note = note
        self.isFlush = flush
        self.content = content()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if let title {
                title
                    .themeText(.heading)
                    .foregroundStyle(Theme.textPrimary)
                    .accessibilityAddTraits(.isHeader)
                    .padding(.horizontal, ThemeSpace.edge)
                    .padding(.bottom, ThemeSpace.related)
            }
            content
            if let note {
                note
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    // The note wraps whole where the height runs short.
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.horizontal, ThemeSpace.edge)
                    .padding(.top, ThemeSpace.compact)
            }
        }
        .multilineTextAlignment(.leading)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.top, isFlush ? 0 : ThemeSpace.section)
        .padding(.horizontal, isFlush ? 0 : ThemeSpace.edge)
        .countsLayout(countsBody)
    }
}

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
