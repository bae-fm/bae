import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// A playlist page's head in the side pane: the picture beside a column of the
/// name, the owner, the count and length, and Play with the ⋯ menu, as an
/// album's page lays its header out.
struct MacPlaylistHeader: View, Equatable {
    @CountsBody(MacPlaylistHeader.self)
    private var countsBody

    let summary: BridgePlaylistSummary
    /// The page's Edit playlist sheet and delete confirmation, which the ⋯
    /// menu's commands open.
    @Binding
    var editing: EditPlaylistSheetState?
    @Binding
    var deleting: BridgePlaylistSummary?

    @Environment(Playback.self)
    private var playback

    private static var pictureSize: CGFloat { 103 }

    /// Whether the header shows what `other` shows. It opens the page's sheet
    /// and confirmation through bindings to the page's own state and draws
    /// neither, so the header runs no body as one of them opens or closes.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.summary == rhs.summary
    }

    var body: some View {
        HStack(alignment: .top, spacing: ThemeSpace.edge) {
            PlaylistPicture(cover: summary.card.cover, size: Self.pictureSize)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.cover))
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                Text(summary.card.name)
                    .themeText(.title)
                    .lineLimit(2)
                MacPersonTag(person: summary.owner, strong: true)
                facts
                    .padding(.top, ThemeSpace.inline)
                HStack(spacing: ThemeSpace.related) {
                    MacButton("Play", kind: .primary) {
                        playback.playPlaylist(summary.card.id, nil, false)
                    }
                    MacMoreMenu(look: .boxed, label: Text("Playlist options")) {
                        MacPlaylistsMenu(
                            onShuffle: {
                                playback.playPlaylist(
                                    summary.card.id,
                                    nil,
                                    true
                                )
                            },
                            owner: summary.yours
                                ? MacPlaylistsMenu.OwnerActions(
                                    edit: {
                                        editing = EditPlaylistSheetState(
                                            summary
                                        )
                                    },
                                    delete: { deleting = summary }
                                ) : nil
                        )
                    }
                }
                .padding(.top, ThemeSpace.line)
            }
        }
        .countsLayout(countsBody)
    }

    /// The count and length; on the person's own playlist, who sees it as a
    /// glyph after them. A playlist someone else made says nothing about
    /// sharing, since it is shared to be seen at all.
    private var facts: some View {
        HStack(spacing: ThemeSpace.compact) {
            Text(
                FactList.joined([
                    summary.card.trackCount.localizedLine,
                    summary.totalDuration?.text,
                ])
            )
            .themeText(.detail)
            .lineLimit(1)
            if let sharing = summary.headerSharing {
                Image(
                    systemName: sharing == .household
                        ? "person.2.fill" : "lock.fill"
                )
                .themeIcon(.small)
                .accessibilityLabel(Text(verbatim: sharing.label))
            }
        }
        .foregroundStyle(Theme.textTertiary)
    }
}
