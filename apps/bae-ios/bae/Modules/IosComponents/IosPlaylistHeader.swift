import BaeKit
import BaeKitViews
import SwiftUI

/// A playlist page's head, stacked and centred as the album page's: its
/// picture, its name, the owner on a line of their own, the facts line
/// (`facts`: its count and length), and Play across the page.
/// `sharing`: on the person's own playlist, who sees it, as a lock (Only me)
/// or people (Everyone) glyph at the facts line's end; nil on a playlist
/// someone else shared.
public struct IosPlaylistHeader: View {
    @CountsBody(IosPlaylistHeader.self)
    private var countsBody

    private let name: String
    private let owner: BridgeMemberRef
    private let facts: String
    private let sharing: BridgeSharing?
    private let cover: BridgePlaylistCover
    private let onPlay: () -> Void

    /// The owner's picture's side, as the board draws it.
    private static var ownerSide: CGFloat { 16 }

    public init(
        name: String,
        owner: BridgeMemberRef,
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

    public var body: some View {
        IosPageHead(title: name) {
            PlaylistPicture(cover, cornerRadius: ThemeRadius.cover)
        } byline: {
            VStack(spacing: ThemeSpace.inline) {
                HStack(spacing: ThemeSpace.compact) {
                    Avatar(
                        initials: owner.initials,
                        picture: owner.avatarVersion.map { (owner.member, $0) },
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
            }
        } actions: {
            IosButton(Text("Play"), large: true, action: onPlay)
        }
        .countsLayout(countsBody)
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
