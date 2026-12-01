import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("SearchResultsContainer")

/// Search's results for `text`, read live through one library search whose
/// query follows the text: nothing until the first results arrive, then the
/// last text's results until the new text's arrive. Under a heading for
/// each kind that found something, in the order Albums, Artists, Tracks,
/// Composers, Works, one row per result: an album, artist, composer or work
/// opens its page, and a track opens its album. When nothing matches it says
/// "No results for" the text; a failed search shows why with Retry.
struct SearchResultsContainer: View {
    let text: String

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.openLibraryRoute)
    private var open
    /// The search that runs while the view shows, and the read of its
    /// results; Retry replaces both.
    @State
    private var search:
        (
            search: LibrarySearch,
            reading: ScreenSubscription<PulledValues<BridgeLibrarySearchSnapshot>>
        )?
    @State
    private var state = LiveReadState<BridgeLibrarySearchSnapshot>.reading

    var body: some View {
        // A view that is always there carries the task: SwiftUI runs no task
        // on the empty view Search draws until its first results.
        ZStack(alignment: .top) {
            Color.clear.frame(height: 0)
            content
        }
        .task {
            openSearch()
            await Task.untilCancelled()
            search?.reading.stop()
            search = nil
        }
        .onChange(of: text) { _, text in
            if let search {
                ask(search.search, text)
            }
        }
    }

    /// Open a search for the text, in place of the one that runs.
    private func openSearch() {
        search?.reading.stop()
        let opened = library.librarySearch()
        ask(opened, text)
        let reading = ScreenSubscription(
            opened.values,
            onValue: { state = .read($0) },
            onError: { error in
                guard let shown = DisplayError(error) else { return }
                state = .failed(shown)
            }
        )
        search = (opened, reading)
    }

    /// Point the search at `text`. A query the search refuses shows as a
    /// failed search.
    private func ask(_ search: LibrarySearch, _ text: String) {
        do {
            try search.setQuery(text)
        }
        catch {
            logger.error("search for \(text) refused: \(String(reflecting: error))")
            if let shown = DisplayError(error) {
                state = .failed(shown)
            }
        }
    }

    @ViewBuilder
    private var content: some View {
        switch state {
        case .reading:
            EmptyView()
        case .failed(let error):
            IosNotice(
                Text("Search failed"),
                tone: .danger,
                look: .centered,
                primary: IosNoticeButton(label: Text("Retry"), action: openSearch),
                secondary: IosNoticeButton(label: Text("Details")) { messages.show(error) }
            )
            .padding(.horizontal, ThemeSpace.edge)
            .iosFillsScreen()
        case .read(let snapshot):
            if snapshot.results.found {
                results(snapshot.results)
            }
            else {
                IosContentUnavailable(Text("No results for \(snapshot.query ?? text)"))
                    .iosFillsScreen()
            }
        }
    }

    private func results(_ results: BridgeSearchResults) -> some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            if results.sectionCounts.albums > 0 {
                IosListHeading(Text("Albums"))
                albums(results.albums)
            }
            if results.sectionCounts.artists > 0 {
                IosListHeading(Text("Artists"))
                artists(results.artists)
            }
            if results.sectionCounts.tracks > 0 {
                IosListHeading(Text("Tracks"))
                tracks(results.tracks)
            }
            if results.sectionCounts.composers > 0 {
                IosListHeading(Text("Composers"))
                composers(results.composers)
            }
            if results.sectionCounts.works > 0 {
                IosListHeading(Text("Works"))
                works(results.works)
            }
        }
    }

    private func albums(_ albums: [BridgeAlbumSearchResult]) -> some View {
        ForEach(Array(albums.enumerated()), id: \.element.id) { index, album in
            IosLibraryRow(
                title: album.title,
                subtitle: FactList.joined([
                    album.artistLine.text, album.year.map { PressingText.year($0) },
                ]),
                art: .cover(album.cover.map(ImageContent.libraryImage)),
                first: index == 0
            ) {
                open(.album(id: album.id))
            }
        }
    }

    private func artists(_ artists: [BridgeArtistSummary]) -> some View {
        ForEach(Array(artists.enumerated()), id: \.element.artistId) { index, artist in
            IosLibraryRow(
                title: artist.name,
                subtitle: artist.countLine.localizedLine,
                art: .picture(artist.image.map(ImageContent.libraryImage)),
                first: index == 0
            ) {
                open(.artist(id: artist.artistId))
            }
        }
    }

    /// Each track with its artists and album, joined as names are, and its
    /// length; a tap opens its album.
    private func tracks(_ tracks: [BridgeListedTrack]) -> some View {
        ForEach(Array(tracks.enumerated()), id: \.element.id) { index, track in
            IosLibraryRow(
                title: track.display.title,
                subtitle: [track.display.artistLine.text, track.display.albumTitle]
                    .filter { !$0.isEmpty }
                    .joined(separator: localizedCoreString("core.label.list_separator")),
                trailing: track.durationLabel,
                art: .none,
                first: index == 0
            ) {
                open(.album(id: track.display.albumId))
            }
        }
    }

    private func composers(_ composers: [BridgeComposerSummary]) -> some View {
        ForEach(Array(composers.enumerated()), id: \.element.artistId) { index, composer in
            IosLibraryRow(
                title: composer.name,
                subtitle: composer.countLine.localizedLine,
                art: .picture(composer.image.map(ImageContent.libraryImage)),
                first: index == 0
            ) {
                open(.composer(id: composer.artistId))
            }
        }
    }

    private func works(_ works: [BridgeWorkSummary]) -> some View {
        ForEach(Array(works.enumerated()), id: \.element.workId) { index, work in
            IosLibraryRow(
                title: work.title,
                subtitle: work.composerNames,
                art: .cover(work.representativeCover.map(ImageContent.libraryImage)),
                first: index == 0
            ) {
                open(.work(id: work.workId))
            }
        }
    }
}
