import BaeKit
import SwiftUI

/// A playlist page's head, stacked and centred as the album page's: its
/// picture, its name, the owner on a line of their own, the facts line
/// (`facts`: its count and length), and Play across the page.
/// `sharing`: on the person's own playlist, who sees it, as a lock (Only me)
/// or people (Everyone) glyph at the facts line's end; nil on a playlist
/// someone else shared.
struct IosPlaylistHeader: View {
    private let name: String
    private let owner: BridgePersonRef
    private let facts: String
    private let sharing: BridgeSharing?
    private let cover: BridgePlaylistCover
    private let onPlay: () -> Void

    /// The picture's side, as the album page's cover.
    private static var pictureSide: CGFloat { 240 }
    /// The owner's picture's side, as the board draws it.
    private static var ownerSide: CGFloat { 16 }

    init(
        name: String,
        owner: BridgePersonRef,
        facts: String,
        sharing: BridgeSharing?,
        cover: BridgePlaylistCover,
        onPlay: @escaping () -> Void
    ) {
        self.name = name
        self.owner = owner
        self.facts = facts
        self.sharing = sharing
        self.cover = cover
        self.onPlay = onPlay
    }

    var body: some View {
        VStack(spacing: ThemeSpace.inline) {
            PlaylistPicture(cover, cornerRadius: ThemeRadius.cover)
                .frame(width: Self.pictureSide, height: Self.pictureSide)
                .padding(.bottom, ThemeSpace.group)
            Text(verbatim: name)
                .themeText(.title)
                .foregroundStyle(Theme.textPrimary)
                .multilineTextAlignment(.center)
                .accessibilityAddTraits(.isHeader)
            HStack(spacing: ThemeSpace.compact) {
                Avatar(
                    initials: owner.initials,
                    picture: owner.avatarVersion.map { (owner.person, $0) },
                    size: Self.ownerSide
                )
                Text(verbatim: owner.name)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
            HStack(spacing: ThemeSpace.compact) {
                Text(verbatim: facts)
                    .lineLimit(1)
                if let sharing {
                    sharingGlyph(sharing)
                }
            }
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            IosButton(Text("Play"), large: true, action: onPlay)
                .padding(.top, ThemeSpace.group)
        }
        .frame(maxWidth: .infinity)
        .padding(.top, ThemeSpace.related)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.section)
    }

    private func sharingGlyph(_ sharing: BridgeSharing) -> some View {
        Group {
            switch sharing {
            case .private:
                Image(systemName: "lock.fill")
                    .accessibilityLabel(Text("Only me"))
            case .household:
                Image(systemName: "person.2.fill")
                    .accessibilityLabel(Text("Everyone"))
            }
        }
        .themeIcon(.small)
    }
}
