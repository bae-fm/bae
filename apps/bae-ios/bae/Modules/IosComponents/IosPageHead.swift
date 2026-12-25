import BaeKit
import BaeKitViews
import SwiftUI

/// The stacked, centred head of a page about one thing, so its buttons never
/// move with the title's length: the `picture` in its 240-point square, the
/// `title`, the `byline` under it, and `actions` across the page.
struct IosPageHead<Picture: View, Byline: View, Actions: View>: View {
    @CountsBody(IosPageHead.self)
    private var countsBody

    private let title: String
    private let picture: Picture
    private let byline: Byline
    private let actions: Actions

    @Environment(\.dynamicTypeSize)
    private var textSize

    init(
        title: String,
        @ViewBuilder picture: () -> Picture,
        @ViewBuilder byline: () -> Byline,
        @ViewBuilder actions: () -> Actions
    ) {
        self.title = title
        self.picture = picture()
        self.byline = byline()
        self.actions = actions()
    }

    var body: some View {
        iosPageHead(
            title: title,
            textSize: textSize,
            picture: { picture },
            byline: { byline },
            actions: { actions }
        )
        .countsLayout(countsBody)
    }
}

@MainActor
func iosPageHead<Picture: View, Byline: View, Actions: View>(
    title: String,
    textSize: DynamicTypeSize,
    @ViewBuilder picture: () -> Picture,
    @ViewBuilder byline: () -> Byline,
    @ViewBuilder actions: () -> Actions
) -> some View {
    let pictureSide: CGFloat = 240
    return VStack(spacing: ThemeSpace.inline) {
        picture()
            .frame(width: pictureSide, height: pictureSide)
            .padding(.bottom, ThemeSpace.group)
        // A long title wraps balanced, with no word alone on its last line.
        balancedText(title, role: .title, at: textSize, isHeader: true)
            .foregroundStyle(Theme.textPrimary)
            .multilineTextAlignment(.center)
            // The title wraps whole where the height runs short.
            .fixedSize(horizontal: false, vertical: true)
        byline()
        VStack(spacing: 0) {
            actions()
        }
        .frame(maxWidth: .infinity)
        .padding(.top, ThemeSpace.group)
    }
    .frame(maxWidth: .infinity)
    .padding(.top, ThemeSpace.related)
    .padding(.horizontal, ThemeSpace.edge)
    .padding(.bottom, ThemeSpace.section)
}
