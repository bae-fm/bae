import BaeKit
import CoreGraphics
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person switches the Library's view with the view name's menu, sorts
/// the views, scrolls the album grid, plays albums from their cards' menus
/// and reads the Library with VoiceOver, in a window of the running app: with
/// the grid's recording for what the grid's cards show, and without it for
/// the switches to a list and the lists' sorts. The window shows the Library
/// alone, but for Play, which the main window's now playing bar shows.
///
/// Spec, §2.1: "The library shows one view at a time: albums, artists or
/// composers. The view's name identifies its page, and its menu switches
/// views." The albums are sorted by title, artist, year or date added, either
/// way. *How the album grid moves*: the library's heading above the grid
/// collapses as the grid scrolls through its first 64 points.
@MainActor
@Suite("Switching, sorting and scrolling the Library's views")
struct LibraryViewInteractionTests {
    @Test("Artists in the view's menu shows the artists")
    func artistsShowsTheArtists() async throws {
        try await showView(
            "Artists",
            of: .albums,
            as: .libraryGrid(.showArtists),
            mode: .artists,
            listing: "Artist"
        )
    }

    @Test("Composers in the view's menu shows the composers")
    func composersShowsTheComposers() async throws {
        try await showView(
            "Composers",
            of: .artists,
            as: .libraryGrid(.showComposers),
            mode: .composers,
            listing: "Composer 01"
        )
    }

    @Test("Albums in the view's menu shows the album grid")
    func albumsShowsTheAlbumGrid() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let uiStore = run.target.uiStore
            uiStore.setLibraryBrowserMode(.artists)
            try await run.settled("the artists to show") {
                try run.element(named: "Artist", as: .button) != nil
            }
            let heading = try run.middle(of: "Artists", as: .popUpButton)
            let counts = run.calls("subscribeListCount")
            // The menu takes the Mac's key focus, so the count runs in a key
            // focus scope.
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .libraryGrid(.showAlbums),
                    settling: "the album grid to show",
                    until: {
                        uiStore.libraryBrowserMode == .albums
                            && run.recording.cardRows().count >= 2
                    }
                ) {
                    try await run.choose("Albums", fromMenuAt: heading)
                }

                #expect(run.calls("subscribeListCount") == counts)
                #expect(run.recording.card("Album 39") != nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The sort's direction button puts the oldest album first")
    func directionReversesTheAlbums() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let direction = try run.middle(of: "Descending")

            let over = try await run.overBudget(
                .libraryGrid(.reverseAlbumSort),
                settling: "the oldest album to be first",
                until: {
                    run.recording.cardRows().first?.first?.title == "Album 00"
                }
            ) {
                try run.click(at: direction)
            }

            run.expectBrowse(
                .albumGrid(
                    sort: [.init(field: .dateAdded, direction: .ascending)],
                    groupByArtist: false
                )
            )
            #expect(try run.element(named: "Ascending", as: .button) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Add sort criterion adds a pill for the field chosen")
    func addingACriterionAddsItsPill() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let albums = run.session.albums
            let add = try run.middle(
                of: "Add sort criterion",
                as: .popUpButton
            )
            // A sort by one criterion offers no removal of it.
            #expect(
                try run.element(named: "Remove sort criterion", as: .button)
                    == nil
            )
            // The menu takes the Mac's key focus, so the count runs in a key
            // focus scope.
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .libraryGrid(.addAlbumSortCriterion),
                    settling: "the title to be a second criterion",
                    until: {
                        albums.sortCriteria.map(\.field) == [
                            .dateAdded, .title,
                        ]
                    }
                ) {
                    try await run.choose("Title", fromMenuAt: add)
                }

                run.expectBrowse(
                    .albumGrid(
                        sort: GridLibraryFixture.newestFirst + [
                            .init(field: .title, direction: .ascending)
                        ],
                        groupByArtist: false
                    )
                )
                #expect(
                    try run.element(named: "Title", as: .popUpButton) != nil
                )
                #expect(
                    try run.element(named: "Remove sort criterion", as: .button)
                        != nil
                )
                // No two albums were added at one time, so the order stays.
                #expect(
                    run.recording.cardRows().first?.first?.title == "Album 39"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The composers' direction button reverses the composers")
    func directionReversesTheComposers() async throws {
        try await GridLibraryFixture.openLibrary(showing: .artists) { run in
            let composers = run.target.libraryBrowseSession.composers
            try await run.settled("the artists to show") {
                try run.element(named: "Artist", as: .button) != nil
            }
            // The person comes from the artists, whose sort controls the
            // heading showed.
            run.target.uiStore.setLibraryBrowserMode(.composers)
            try await run.settled("the composers to show") {
                try run.element(named: "Composer 02", as: .button) != nil
            }
            #expect(try run.stands("Composer 01", above: "Composer 02"))
            let direction = try run.middle(of: "Ascending")

            let over = try await run.overBudget(
                .libraryGrid(.reverseComposerSort),
                settling: "the composers to reverse",
                until: {
                    composers.sortCriteria.first?.direction == .descending
                }
            ) {
                try run.click(at: direction)
            }

            run.expectBrowse(
                .composers(sort: [.init(field: .name, direction: .descending)])
            )
            #expect(try run.stands("Composer 02", above: "Composer 01"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A scroll of the album grid collapses the heading")
    func scrollCollapsesTheHeading() async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .library
        ) { run in
            let before = try #require(run.recording.passes().last)
            let heading = try #require(before.heading)

            let over = try await run.overBudget(
                .libraryGrid(.scrollAlbumGrid),
                settling: "the grid to have scrolled",
                until: {
                    (run.recording.passes().last?.offset ?? 0) > before.offset
                }
            ) {
                try await run.scroll(by: 300)
            }

            let after = try #require(run.recording.passes().last?.heading)
            #expect(after.minY < heading.minY - 5)
            #expect(run.recording.card("Album 39") == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Chooses `line` in the menu of the name of the view `shown`, and
    /// expects the view `mode` to list `name`.
    private func showView(
        _ line: String,
        of shown: LibraryBrowserMode,
        as interaction: Interaction,
        mode: LibraryBrowserMode,
        listing name: String
    ) async throws {
        try await GridLibraryFixture.openLibrary(showing: shown) { run in
            let uiStore = run.target.uiStore
            try await run.settled("\(shown.displayName) to show") {
                try run.element(
                    named: shown.displayName,
                    as: .popUpButton
                ) != nil
            }
            let heading = try run.middle(
                of: shown.displayName,
                as: .popUpButton
            )
            // The menu takes the Mac's key focus, so the count runs in a key
            // focus scope.
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    interaction,
                    settling: "\(line) to show",
                    until: { uiStore.libraryBrowserMode == mode }
                ) {
                    try await run.choose(line, fromMenuAt: heading)
                }

                switch mode {
                case .artists:
                    run.expectBrowse(
                        .artists(sort: [
                            .init(field: .name, direction: .ascending)
                        ])
                    )
                case .composers:
                    run.expectBrowse(
                        .composers(sort: [
                            .init(field: .name, direction: .ascending)
                        ])
                    )
                case .albums:
                    preconditionFailure("This test switches to a list.")
                }
                #expect(try run.element(named: name, as: .button) != nil)
                #expect(try run.element(named: line, as: .popUpButton) != nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension LibraryViewInteractionTests {
    @Test("VoiceOver reads the view's name and controls before the albums")
    func aScreenReaderReadsTheHeadingThenTheView() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let read = try run.nodes().flatMap { run.names($0) }
            let start = try #require(
                read.firstIndex(of: "Albums"),
                "VoiceOver reads \(read)"
            )

            #expect(
                Array(read[start...].prefix(5)) == [
                    "Albums", "Group by artist", "Date added", "Descending",
                    "Add sort criterion",
                ],
                "VoiceOver reads \(read)"
            )
            let album = try #require(
                read.firstIndex { $0.hasPrefix("Album ") },
                "VoiceOver reads \(read)"
            )
            #expect(start < album, "VoiceOver reads \(read)")
        }
    }

    /// Play reads the releases of the album's card from core, so a second
    /// Play before the answer cancels the first's read.
    @Test("A second Play replaces one still waiting for its releases")
    func aSecondPlayReplacesOneStillWaitingForItsReleases() async throws {
        let first = GridLibraryFixture.albums[2]
        let second = GridLibraryFixture.albums[3]
        let listed = try #require(
            second.page.trackList.trackGroups.first?.tracks.first
        )
        let track = second.listedTrack(listed)
        try await GridWindow.openFake(
            .landscape,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                orderedReleaseIds: [first.release.id, second.release.id],
                playAnswer: .fakePlaying(
                    .init(
                        track: .init(
                            trackId: track.trackId,
                            durationMs: track.durationMs
                        ),
                        display: .library(track: track)
                    )
                )
            )
        ) { run in
            let line = run.app.line
            let store = run.target.playbackStore
            line.hold(call: "releaseIdsInBrowseOrder")
            try run.chooseFromCardMenu("Play", of: first.album.title)
            try await run.settled("core to receive the first Play's read") {
                run.calls("releaseIdsInBrowseOrder").count == 1
            }

            let over = try await run.overBudget(
                .libraryGrid(.playAlbumFromCardMenu),
                settling: "the second album to play",
                until: { store.nowPlaying.isPlaying }
            ) {
                try run.chooseFromCardMenu("Play", of: second.album.title)
                try await run.settled("core to receive the second's read") {
                    run.calls("releaseIdsInBrowseOrder").count == 2
                }
                // The second Play cancelled the first's read, which left
                // the line.
                #expect(
                    line.waitingCalls.count {
                        $0.name == "releaseIdsInBrowseOrder"
                    } == 1
                )
                try #require(
                    line.handOnHeld(call: "releaseIdsInBrowseOrder")
                )
            }

            #expect(
                run.calls("releaseIdsInBrowseOrder")
                    == [first, second]
                    .map {
                        "\(GridLibraryFixture.newestFirst), \([$0.album.id]), false"
                    }
            )
            #expect(run.calls("playReleases") == ["\([second.release.id])"])
            // The now playing bar names the second album's track.
            #expect(try run.isPlaying(track.display.title))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
