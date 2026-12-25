import BaeKit
import BaeKitViews
import SwiftUI

/// The playlist's picture, name, owner, facts and Play button.
public struct IosPlaylistHeader<Facts: View>: View {
    @CountsBody(IosPlaylistHeader.self)
    private var countsBody

    private let name: String
    private let cover: BridgePlaylistCover
    private let owner: BridgeMemberRef
    private let play: () -> Void
    private let facts: Facts

    @Environment(\.dynamicTypeSize)
    private var textSize

    public init(
        name: String,
        cover: BridgePlaylistCover,
        owner: BridgeMemberRef,
        play: @escaping () -> Void,
        @ViewBuilder facts: () -> Facts
    ) {
        self.name = name
        self.cover = cover
        self.owner = owner
        self.play = play
        self.facts = facts()
    }

    public var body: some View {
        iosPageHead(title: name, textSize: textSize) {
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
                // A facts update can lay out the text within its line
                // without resizing the entire header.
                Text(verbatim: " ")
                    .themeText(.detail)
                    .frame(maxWidth: .infinity)
                    .hidden()
                    .overlay { facts }
            }
        } actions: {
            IosButton(Text("Play"), large: true, action: play)
        }
        .countsLayout(countsBody)
    }
}

/// The playlist's track count and duration, and who can see it when it is yours.
public struct IosPlaylistFacts: View {
    @CountsBody(IosPlaylistFacts.self)
    private var countsBody

    private let line: String
    private let sharing: BridgeSharing?

    public init(line: String, sharing: BridgeSharing?) {
        self.line = line
        self.sharing = sharing
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.compact) {
            Text(verbatim: line).lineLimit(1)
            if let sharing {
                switch sharing {
                case .private:
                    Image(systemName: "lock.fill")
                        .accessibilityLabel(Text("Only me"))
                        .themeIcon(.small)
                case .household:
                    Image(systemName: "person.2.fill")
                        .accessibilityLabel(Text("Everyone"))
                        .themeIcon(.small)
                }
            }
        }
        .themeText(.detail)
        .foregroundStyle(Theme.textSecondary)
        .countsLayout(countsBody)
    }
}
