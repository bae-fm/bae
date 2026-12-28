import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosSearchResults")

/// Search's results for the text of `field`, read live through one library search whose
/// query follows the text: nothing until the first results arrive, then the
/// last text's results until the new text's arrive. Under a heading for
/// each kind that found something, in the order Albums, Artists, Tracks,
/// Composers, Works, one row per result: an album, artist, composer or work
/// opens its page, and a track opens its album. When nothing matches it says
/// "No results for" the text; a failed search shows why with Retry.
struct IosSearchResults: View {
    @CountsBody(IosSearchResults.self)
    private var countsBody

    let field: IosLibrarySearch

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
        // As the view goes, not as its task ends, which can come after the
        // results that replace these have started to follow.
        .onDisappear { field.unfollow() }
        .countsLayout(countsBody)
    }

    /// Open a search for the text, in place of the one that runs.
    private func openSearch() {
        search?.reading.stop()
        let opened = library.librarySearch()
        field.follow { ask(opened, $0) }
        let reading = ScreenSubscription(
            opened.values,
            onValue: { state = .read($0) },
            onError: { error in
                logger.error("a search read failed: \(String(reflecting: error))")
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
            _ = try search.setQuery(text)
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
                IosContentUnavailable(Text("No results for \(snapshot.query ?? field.text)"))
                    .iosFillsScreen()
            }
        }
    }

    private func results(_ results: BridgeSearchResults) -> some View {
        TrackMenuOpenerHost { opener in
            resultRows(results, opener: opener)
        }
    }

    private func resultRows(
        _ results: BridgeSearchResults,
        opener: TrackMenuOpener
    ) -> some View {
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
                tracks(results.tracks, opener: opener)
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
        ForEach(albums, id: \.id) { album in
            IosLibraryRow(
                title: album.title,
                subtitle: FactList.joined([
                    album.artistLine.text, album.year.map { PressingText.year($0) },
                ]),
                art: .cover(album.cover.map(ImageContent.libraryImage))
            ) {
                open(.album(id: album.id))
            }
        }
    }

    private func artists(_ artists: [BridgeArtistSummary]) -> some View {
        ForEach(artists, id: \.personId) { artist in
            IosLibraryRow(
                title: artist.name,
                subtitle: artist.countLine.localizedLine,
                art: .picture(artist.image.map(ImageContent.libraryImage))
            ) {
                open(.artist(id: artist.personId))
            }
        }
    }

    /// Each track as the track row with the track menu; a tap opens its
    /// album at the track.
    private func tracks(_ tracks: [BridgeTrackRow], opener: TrackMenuOpener) -> some View {
        ForEach(tracks) { row in
            TrackRow(listed: row.track, opener: opener, current: row.current, tap: .opensAlbum)
        }
    }

    private func composers(_ composers: [BridgeComposerSummary]) -> some View {
        ForEach(composers, id: \.personId) { composer in
            IosLibraryRow(
                title: composer.name,
                subtitle: composer.countLine.localizedLine,
                art: .picture(composer.image.map(ImageContent.libraryImage))
            ) {
                open(.composer(id: composer.personId))
            }
        }
    }

    private func works(_ works: [BridgeWorkSummary]) -> some View {
        ForEach(works, id: \.workId) { work in
            IosLibraryRow(
                title: work.title,
                subtitle: work.composerNames,
                art: .cover(work.representativeCover.map(ImageContent.libraryImage))
            ) {
                open(.work(id: work.workId))
            }
        }
    }
}
