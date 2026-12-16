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
        pageHead(title: title, picture: { picture }, byline: { byline }, actions: { actions })
            .countsLayout(countsBody)
    }
}

@MainActor
private func pageHead<Picture: View, Byline: View, Actions: View>(
    title: String,
    @ViewBuilder picture: () -> Picture,
    @ViewBuilder byline: () -> Byline,
    @ViewBuilder actions: () -> Actions
) -> some View {
    let pictureSide: CGFloat = 240
    return VStack(spacing: ThemeSpace.inline) {
        picture()
            .frame(width: pictureSide, height: pictureSide)
            .padding(.bottom, ThemeSpace.group)
        Text(verbatim: title)
            .themeText(.title)
            .foregroundStyle(Theme.textPrimary)
            .multilineTextAlignment(.center)
            .accessibilityAddTraits(.isHeader)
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

/// The playlist's picture, name, owner, facts and Play button.
@MainActor
public func iosPlaylistHead<Facts: View>(
    name: String,
    cover: BridgePlaylistCover,
    owner: BridgeMemberRef,
    @ViewBuilder facts: () -> Facts,
    play: @escaping () -> Void
) -> some View {
    pageHead(title: name) {
        PlaylistPicture(cover, cornerRadius: ThemeRadius.cover)
    } byline: {
        VStack(spacing: ThemeSpace.inline) {
            HStack(spacing: ThemeSpace.compact) {
                Avatar(
                    initials: owner.initials,
                    picture: owner.avatarVersion.map { (owner.member, $0) },
                    size: 16
                )
                Text(verbatim: owner.name)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
            facts()
        }
    } actions: {
        IosButton(Text("Play"), large: true, action: play)
    }
}
