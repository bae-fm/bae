import AlbumTracks
import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import LibraryKit
import MacComponents
import SwiftUI

struct MacSearchCard: View {
    @CountsBody(MacSearchCard.self)
    private var countsBody

    /// The card's width, which the overlay reads to align it under the field.
    static let width: CGFloat = 440

    let results: SearchResults?
    let onSelectAlbum: (String) -> Void
    let onSelectTrack: (BridgeListedTrack) -> Void
    let onSelectArtist: (String) -> Void
    let onSelectComposer: (String) -> Void
    let onSelectWork: (String) -> Void

    /// The result list's measured height, which the card shows from.
    @State
    private var contentHeight: CGFloat = 0

    var body: some View {
        Group {
            if let results {
                if showsEmptyState {
                    MacContentUnavailable(title: "No matches")
                        .frame(height: 240)
                }
                else {
                    ContentSizedScrollView(
                        maxHeight: 455,
                        onMeasure: { contentHeight = $0 }
                    ) {
                        resultsList(results)
                    }
                }
            }
        }
        .frame(width: Self.width)
        .card(elevated: true)
        .overlay {
            RoundedRectangle(cornerRadius: ThemeRadius.card)
                .strokeBorder(Theme.hairline, lineWidth: 1)
        }
        // Hidden until the list is measured, so it never shows as a sliver.
        .opacity(showsEmptyState || contentHeight > 0 ? 1 : 0)
        .clearsPicksWhenShown()
        .countsLayout(countsBody)
    }

    /// Whether the card shows the no-results state.
    private var showsEmptyState: Bool {
        guard let results else {
            return false
        }
        return !results.found
    }

    private func resultsList(_ results: SearchResults) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.hairline) {
            resultsSection(
                "Albums",
                results.albums,
                count: results.sectionCounts.albums,
                id: \.id
            ) { album in
                MacLibraryRowButton(
                    picture: album.cover,
                    title: album.title,
                    subtitle: albumSubtitle(album),
                    action: { onSelectAlbum(album.id) }
                )
            }
            resultsSection(
                "Artists",
                results.artists,
                count: results.sectionCounts.artists,
                id: \.id
            ) { artist in
                MacLibraryRowButton(
                    picture: artist.image,
                    title: artist.name,
                    action: { onSelectArtist(artist.personId) }
                )
            }
            resultsSection(
                "Tracks",
                results.tracks,
                count: results.sectionCounts.tracks,
                id: \.id
            ) { row in
                SearchTrackRow(
                    track: row.track,
                    current: row.current,
                    list: .search(query: results.query),
                    onSelect: { onSelectTrack(row.track) }
                )
            }
            writingSections(results)
        }
        .padding(ThemeSpace.related)
    }

    /// Shows the composers and works the search found. The view leaves out a
    /// section when the search found none of its rows.
    @ViewBuilder
    private func writingSections(_ results: SearchResults) -> some View {
        resultsSection(
            "Composers",
            results.composers,
            count: results.sectionCounts.composers,
            id: \.id
        ) { composer in
            MacLibraryRowButton(
                picture: composer.image,
                title: composer.name,
                action: { onSelectComposer(composer.id) }
            )
        }
        resultsSection(
            "Works",
            results.works,
            count: results.sectionCounts.works,
            id: \.id
        ) { work in
            MacLibraryRowButton(
                picture: work.representativeCover,
                title: work.title,
                subtitle: work.composerNames,
                action: { onSelectWork(work.id) }
            )
        }
    }

    /// Draws a header and a row per item, and draws nothing when the search's
    /// `count` of the section's rows is zero.
    @ViewBuilder
    private func resultsSection<Item, ID: Hashable, Row: View>(
        _ title: LocalizedStringKey,
        _ items: [Item],
        count: UInt64,
        id: KeyPath<Item, ID>,
        @ViewBuilder row: @escaping (Item) -> Row
    ) -> some View {
        if count > 0 {
            MacSearchSection(title)
            ForEach(items, id: id) { row($0) }
        }
    }

    private func albumSubtitle(_ album: AlbumSearchResult) -> String {
        if let year = album.year {
            "\(album.artistLine.text) (\(year))"
        }
        else {
            album.artistLine.text
        }
    }
}

/// A track a search found: a click closes the search and shows the track in
/// its album, cmd-click and shift-click pick it with the other tracks the
/// search found, and its menu and drag are the track list's.
private struct SearchTrackRow: View {
    @CountsBody(SearchTrackRow.self)
    private var countsBody

    let track: BridgeListedTrack
    /// What playback does with the track while it is the current track.
    let current: BridgeCurrentTrackState?
    /// The list of the tracks the search found, which core reads the order of
    /// the card's tracks from.
    let list: BridgeTrackList
    let onSelect: () -> Void

    @Environment(\.listedTrackActions)
    private var actions

    @State
    private var hovering = false

    var body: some View {
        MacTrackRow(
            listed: track,
            current: current,
            hover: hovering,
            picked: actions.picks.contains(track.trackId)
        )
        .onHover { hovering = $0 }
        .contentShape(Rectangle())
        .onTapGesture {
            // A cmd-click or shift-click picks; only a plain click selects.
            let picking = NSEvent.modifierFlags.intersection([.command, .shift])
            if picking.isEmpty {
                onSelect()
            }
        }
        // One button, named by the row's words and stars.
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isButton)
        .accessibilityAction { onSelect() }
        .picksTrack(track.trackId, in: list)
        .listedTrackMenu(track, picksIn: list)
        .countsLayout(countsBody)
    }
}
