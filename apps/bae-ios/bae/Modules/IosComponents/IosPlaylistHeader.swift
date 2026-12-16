import BaeKit
import BaeKitViews
import SwiftUI

/// The playlist's picture, name, owner, facts and Play button.
public struct IosPlaylistHeader: View {
    @CountsBody(IosPlaylistHeader.self)
    private var countsBody

    private let read: @MainActor () -> Subject?
    private let facts: IosPlaylistFacts
    private let play: () -> Void

    public struct Subject {
        let name: String
        let cover: BridgePlaylistCover
        let owner: BridgeMemberRef

        public init(name: String, cover: BridgePlaylistCover, owner: BridgeMemberRef) {
            self.name = name
            self.cover = cover
            self.owner = owner
        }
    }

    public init(
        name: String,
        cover: BridgePlaylistCover,
        owner: BridgeMemberRef,
        facts: String,
        sharing: BridgeSharing?,
        play: @escaping () -> Void
    ) {
        self.init(
            reading: { Subject(name: name, cover: cover, owner: owner) },
            facts: IosPlaylistFacts(line: facts, sharing: sharing),
            play: play
        )
    }

    /// Read the picture, name and owner where the header draws them.
    public init(
        reading: @escaping @MainActor () -> Subject?,
        facts: IosPlaylistFacts,
        play: @escaping () -> Void
    ) {
        read = reading
        self.facts = facts
        self.play = play
    }

    public var body: some View {
        Group {
            if let header = read() {
                iosPageHead(title: header.name) {
                    PlaylistPicture(header.cover, cornerRadius: ThemeRadius.cover)
                } byline: {
                    VStack(spacing: ThemeSpace.inline) {
                        HStack(spacing: ThemeSpace.compact) {
                            Avatar(
                                initials: header.owner.initials,
                                picture: header.owner.avatarVersion.map {
                                    (header.owner.member, $0)
                                },
                                size: 16
                            )
                            Text(verbatim: header.owner.name)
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
            }
        }
        .countsLayout(countsBody)
    }
}

/// The playlist's track count and duration, and who can see it when it is yours.
public struct IosPlaylistFacts: View {
    @CountsBody(IosPlaylistFacts.self)
    private var countsBody

    private let read: @MainActor () -> (line: String, sharing: BridgeSharing?)?

    public init(line: String, sharing: BridgeSharing?) {
        read = { (line, sharing) }
    }

    public init(reading: @escaping @MainActor () -> (line: String, sharing: BridgeSharing?)?) {
        read = reading
    }

    public var body: some View {
        Group {
            if let facts = read() {
                HStack(spacing: ThemeSpace.compact) {
                    Text(verbatim: facts.line).lineLimit(1)
                    if let sharing = facts.sharing {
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
            }
        }
        .countsLayout(countsBody)
    }
}
