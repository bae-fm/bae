import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The playlist's picture, name, owner, facts and Play button.
struct IosPlaylistHeader: View, Equatable {
    @CountsBody(IosPlaylistHeader.self)
    private var countsBody

    let head: PlaylistPageHead
    @Environment(Playback.self)
    private var playback

    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.head === rhs.head
    }

    var body: some View {
        Group {
            if let presentation = head.presentation {
                iosPlaylistHead(
                    name: presentation.name,
                    cover: presentation.cover,
                    owner: presentation.owner
                ) {
                    // The facts take one line. A count change can lay out the
                    // text within that line without resizing the list row.
                    Text(verbatim: " ")
                        .themeText(.detail)
                        .frame(maxWidth: .infinity)
                        .hidden()
                        .overlay {
                            PlaylistHeaderFacts(head: head).equatable()
                        }
                } play: {
                    playback.playPlaylist(presentation.id, nil, false)
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// The count, length and sharing that the playlist's head read returns.
private struct PlaylistHeaderFacts: View, Equatable {
    @CountsBody(PlaylistHeaderFacts.self)
    private var countsBody

    let head: PlaylistPageHead

    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.head === rhs.head
    }

    var body: some View {
        HStack(spacing: ThemeSpace.compact) {
            if let facts = head.facts {
                Text(
                    verbatim: FactList.joined([
                        facts.count.localizedLine, facts.duration?.text,
                    ])
                )
                .lineLimit(1)
                if let sharing = facts.sharing {
                    sharingGlyph(sharing)
                }
            }
        }
        .themeText(.detail)
        .foregroundStyle(Theme.textSecondary)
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
