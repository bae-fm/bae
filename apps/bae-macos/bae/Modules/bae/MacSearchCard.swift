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

    private static let width: CGFloat = 440

    @Environment(\.locale)
    private var locale

    let results: SearchResults
    let onSelectAlbum: (String) -> Void
    let onSelectTrack: (BridgeListedTrack) -> Void
    let onSelectArtist: (String) -> Void
    let onSelectComposer: (String) -> Void
    let onSelectWork: (String) -> Void

    /// Whether the result list has a measured height. The card's body only
    /// hands the binding on, so the measure draws no row again.
    @State
    private var measured = false

    var body: some View {
        Group {
            if results.found {
                ContentSizedScrollView(
                    maxHeight: 455,
                    onMeasure: { measured = true }
                ) {
                    resultsList(results)
                }
            }
            else {
                MacContentUnavailable(title: "No matches")
                    .frame(height: 240)
            }
        }
        .frame(width: Self.width)
        .card(elevated: true)
        .overlay {
            RoundedRectangle(cornerRadius: ThemeRadius.card)
                .strokeBorder(Theme.hairline, lineWidth: 1)
        }
        .modifier(
            HiddenUntilMeasured(found: results.found, measured: $measured)
        )
        .clearsPicksWhenShown()
        .countsLayout(countsBody)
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
                    subtitle: album.subtitle(locale: locale),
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
}

extension AlbumSearchResult {
    /// The album's artists, with its year, if it has one, set off as
    /// `locale`'s language does.
    func subtitle(locale: Locale) -> String {
        if let year {
            String(
                format: localizedCoreString(
                    "ui.search.album_artists_year",
                    locale: locale
                ),
                artistLine.text,
                PressingText.year(year, locale: locale)
            )
        }
        else {
            artistLine.text
        }
    }
}

/// Hides a card with results until their list is measured, so it never shows
/// as a sliver.
private struct HiddenUntilMeasured: ViewModifier {
    let found: Bool
    @Binding
    var measured: Bool

    func body(content: Content) -> some View {
        content.opacity(!found || measured ? 1 : 0)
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
        let picked = actions.picks.contains(track.trackId)
        MacTrackRow(
            listed: track,
            current: current,
            hover: hovering,
            picked: picked,
            isOneControl: true
        )
        .onHover { hovering = $0 }
        .contentShape(Rectangle())
        .onTapGesture {
            // A cmd-click or shift-click picks; only a plain click selects.
            // `picksTrack` reads the same click, and reports a tap that has
            // none.
            if NSApp.currentEvent?.modifierFlags
                .isDisjoint(with: [.command, .shift]) == true
            {
                onSelect()
            }
        }
        // One button, named by the row's words and stars. The combined
        // element drops the row's selected trait, so the button says it.
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isButton)
        .accessibilityAddTraits(picked ? .isSelected : [])
        .accessibilityAction { onSelect() }
        .picksTrack(track.trackId, in: list)
        .listedTrackMenu(track, picksIn: list)
        .countsLayout(countsBody)
    }
}
