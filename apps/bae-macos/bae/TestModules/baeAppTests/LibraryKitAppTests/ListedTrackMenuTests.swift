import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The menu, the picks and the drags of a track in a list, on the page of a
/// playlist.
@MainActor
@Suite("Listed track menu", .serialized)
struct ListedTrackMenuTests {
    private typealias Fixture = PlaybackInteractionWindow

    private static let harbor = FakePlaylistState.harborLights
    private static let second = FakePlaylistState.secondFloor
    private static let last = FakePlaylistState.lastExit
    private static let list = BridgeTrackList.playlist(
        playlistId: FakePlaylistState.nightDriveId
    )
    private static let refusal = BridgeError.Diagnostic(
        category: .internal,
        detail: "The track is not in the library"
    )

    @Test("A playlist in Add to playlist gets the track")
    func addToPlaylistAppendsTheTrack() async throws {
        try await Fixture.openPlaylistPage { run, _ in
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .albumDetail(.addTrackToPlaylist)
                ) {
                    try Self.rightClick(Self.second, in: run)
                    try await run.chooseInMenu("Add to playlist")
                    try await run.chooseInMenu("Playlist To Edit")
                }
                #expect(
                    run.calls("appendPickedToPlaylist") == [
                        "\(FakePlaylistState.toEditId), \(Self.list), \([Self.second.trackId])"
                    ]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
            run.target.uiStore.closePlaylist()
            try await run.openPlaylistPage("Playlist To Edit")
            #expect(try run.lists(Self.second.display.title))
        }
    }

    @Test("New playlist… on a picked row asks for one of the picked tracks")
    func newPlaylistAsksForOneOfThePickedTracks() async throws {
        try await Fixture.openPlaylistPage { run, _ in
            try await run.withKeyFocus {
                try await Self.pick(Self.last, in: run)
                try await Self.pick(Self.harbor, in: run)

                let over = try await run.overBudget(
                    .queueAndPlaylists(.newPlaylistWithTrack)
                ) {
                    try Self.rightClick(Self.harbor, in: run)
                    try await run.chooseInMenu("Add to playlist")
                    try await run.chooseInMenu("New playlist…")
                    _ = try await run.openSheet()
                }
                let asked = try #require(
                    run.target.uiStore.newPlaylistSheet?.picked
                )
                #expect(asked.list == Self.list)
                #expect(
                    asked.trackIds.sorted()
                        == [Self.harbor.trackId, Self.last.trackId].sorted()
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

                let sheet = try #require(run.window.attachedSheet)
                try run.press(
                    try run.listedControl(named: "Cancel", in: sheet)
                )
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
            }
        }
    }

    @Test("Play next on a picked row puts the picked tracks next")
    func playNextOnPickedTracksQueuesThemNext() async throws {
        let picked = [Self.harbor, Self.last]
        try await Self.pickedCommand(
            "Play next",
            as: .albumDetail(.playPickedNext),
            call: "addPickedNext",
            answer: { run in Self.oweUpNext(picked, in: run) },
            shows: { run in
                let listed = try await Self.upNext(in: run)
                #expect(listed == picked.map(\.display.title))
            }
        )
    }

    @Test("Play on a picked row plays the picked tracks")
    func playOnPickedTracksPlaysThem() async throws {
        try await Self.pickedCommand(
            "Play 2 tracks",
            as: .albumDetail(.playPickedTracks),
            call: "playPickedTracks",
            answer: { run in
                // Core plays the first picked track and lists the other one
                // under Playing from.
                let playback = run.app.handle.fakePlayback
                playback.oweNowPlaying(
                    Self.harbor,
                    playing: true,
                    volume: 0.25,
                    muted: false
                )
                playback.timeline.owe(Fixture.line(for: Self.harbor, at: 0))
                var status = BridgeQueueStatus.fake(hasContext: true)
                status.context = BridgePlaybackContext(
                    kind: .tracks,
                    sourceTitle: nil
                )
                playback.upcoming = [
                    BridgeQueueEntry(entryId: "picked", track: Self.last)
                ]
                playback.queueStatus.owe(status)
            },
            shows: { run in
                #expect(try run.isPlaying(Self.harbor.display.title))
                try await Self.openQueue(in: run)
                #expect(try run.lists("These tracks"))
                #expect(try run.lists(Self.last.display.title))
            }
        )
    }

    @Test("A line of Rate gives the track its stars")
    func rateGivesTheTrackTheChosenStars() async throws {
        // A track of an album the fake core has, which a rating write reaches.
        var rated = Fixture.next
        rated.rating = .stars(mine: nil)
        try await FakeApp.with(
            albums: (1...12)
                .map {
                    .album(number: $0, tracks: 1, hasCover: false)
                } + [.album(number: 40, tracks: 3, hasCover: false)],
            albumChange: .trackRating(.stars(mine: .five)),
            playlists: Self.nightDrive([Self.harbor, rated])
        ) { app in
            try await GridWindow.open(.landscape, on: app) { run in
                try await run.openPlaylistPage("Night Drive")
                let stars5 = "5 of 5 stars"
                #expect(try !run.windowWords().contains(stars5))
                try await run.withKeyFocus {
                    let over = try await run.overBudget(
                        .albumDetail(.rateTrack)
                    ) {
                        try Self.rightClick(rated, in: run)
                        try await run.chooseInMenu("Rate")
                        try await run.chooseInMenu(stars5)
                    }
                    let target = BridgeRatingTarget.track(id: rated.trackId)
                    let stars: BridgeStars? = .five
                    #expect(
                        run.calls("setRating") == [
                            "\(target), \(String(describing: stars))"
                        ]
                    )
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                }
                #expect(try run.windowWords().contains(stars5))
            }
        }
    }

    @Test("Tracks picked from the last up join the queue in one call")
    func reversePicksSendOneQueueCommand() async throws {
        // The badge's time stands still, so its going is no part of the work.
        try await Fixture.openPlaylistPage(debounceClock: ManualClock()) {
            run,
            line in
            try await run.withKeyFocus {
                let tracks = [Self.harbor, Self.second, Self.last]
                for track in tracks.reversed() {
                    try await Self.pick(track, in: run)
                }
                let call = RecordedCall(
                    "addPickedToQueue",
                    "\(Self.list), \(tracks.map(\.trackId).sorted())"
                )
                try await run.checkPlaybackInteraction(
                    .albumDetail(.addPickedToQueue),
                    on: line,
                    call: call,
                    answer: { Self.oweUpNext(tracks, in: run) },
                    perform: {
                        try Self.rightClick(Self.harbor, in: run)
                        try await run.chooseInMenu("Add to queue")
                    },
                    shows: {
                        let listed = try await Self.upNext(in: run)
                        #expect(listed == tracks.map(\.display.title))
                    }
                )
            }
        }
    }

    @Test("Save as… asks where to save the listed track")
    func saveAsOpensTheListedTracksSavePanel() async throws {
        try await Fixture.openPlaylistPage { run, _ in
            let title = Self.second.display.title
            run.app.handle.fakeTransfers.suggestedNames.change {
                $0[Self.second.trackId] = title
            }
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .queueAndPlaylists(.saveListedTrackAs)
                ) {
                    try Self.rightClick(Self.second, in: run)
                    try await run.chooseInMenu("Save as…")
                }
                let name = run.panels.shown?.name
                #expect(name?.contains(title) == true, "\(name ?? "")")
                #expect(
                    run.calls("saveTrackSuggestedName")
                        == [Self.second.trackId]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

// MARK: Picks

extension ListedTrackMenuTests {
    @Test("A list clears the picks when it appears and when it goes")
    func aListClearsThePicksAsItAppearsAndAsItGoes() async throws {
        try await Self.searchingWithPick(of: Self.harbor) {
            run,
            typeSearch in
            let overAppear = try await run.overBudget(
                .search(.typeSearchOverPickedTrack),
                performing: typeSearch
            )
            #expect(try Self.selected(in: run) == [])

            let card = try #require(
                try Self.result(Self.harbor, in: run)
            )
            try run.queuedClick(
                at: run.frame(of: card).center,
                modifiers: .command
            )
            try await run.settled("the found track to be picked")
            #expect(try Self.selected(in: run) == [Self.harbor])

            // The search card's list goes.
            try await run.focusSearchField()
            let overGo = try await run.overBudget(.search(.hideSearchByEscape))
            {
                try run.key(.escape)
                try await run.settled("the search card to close") {
                    !run.target.uiStore.showSearchPopover
                }
            }
            #expect(try Self.selected(in: run) == [])
            let over = overAppear + overGo
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A list that appears draws its rows once over another track's pick")
    func aListThatAppearsDrawsItsRowsOnceOverAnotherTracksPick() async throws {
        try await Self.searchingWithPick(of: Self.last) { run, typeSearch in
            let over = try await run.overBudget(
                .search(.typeSearch),
                performing: typeSearch
            )
            #expect(try Self.selected(in: run) == [])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Opens the playlist's page with `track` picked and the search field
    /// focused. `typeSearch` types the search that finds `harbor`, whose card
    /// lists it.
    private static func searchingWithPick(
        of track: BridgeListedTrack,
        _ body:
            @MainActor (
                _ run: GridWindow,
                _ typeSearch: @MainActor () async throws -> Void
            ) async throws -> Void
    ) async throws {
        let query = "harbor"
        let clock = ManualClock()
        try await FakeApp.with(
            albums: (1...12)
                .map {
                    .album(number: $0, tracks: 1, hasCover: false)
                },
            // The search finds a track that the playlist lists too, whose row
            // shows the picks of the card's list.
            searchResults: [query: .fake(tracks: [harbor])],
            searchClock: clock,
            playlists: .household()
        ) { app in
            app.handle.fakeSync.syncStatus.values.owe(.fakeSynced())
            try await GridWindow.open(.landscape, on: app) { run in
                try await run.openPlaylistPage("Night Drive")
                try await run.withKeyFocus {
                    try await pick(track, in: run)
                    #expect(try selected(in: run) == [track])

                    // The search card's list appears.
                    try await run.focusSearchField()
                    try await body(run) {
                        try run.type(query)
                        try await clock.untilSleeps(begun: 1)
                        try await run.settled(
                            "the search subscription to open"
                        )
                        clock.advance(by: .milliseconds(300))
                        try await run.settled("the found track to show") {
                            try result(harbor, in: run) != nil
                        }
                    }
                }
            }
        }
    }

    @Test("VoiceOver reads the picked rows as selected and the menu's lines")
    func aReaderHearsThePicksAndTheMenusLines() async throws {
        try await Fixture.openPlaylistPage { run, _ in
            try await run.withKeyFocus {
                try await Self.pick(Self.harbor, in: run)
                try await Self.pick(Self.last, in: run)
                #expect(try Self.selected(in: run) == [Self.harbor, Self.last])

                let over = try await run.overBudget(
                    .queueAndPlaylists(.openListedTrackMenu)
                ) {
                    try Self.rightClick(Self.harbor, in: run)
                }
                #expect(
                    OpenMenu.titles() == [
                        "Play 2 tracks", "Play next", "Add to queue",
                        "Add to playlist",
                    ]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

                try run.key(.escape)
                try await run.settled("the menu to close") {
                    OpenMenu.lines() == nil
                }
            }
        }
    }

    @Test("VoiceOver's menu command opens a row's menu")
    func aReaderOpensARowsMenu() async throws {
        try await Fixture.openPlaylistPage { run, _ in
            try await run.withKeyFocus {
                // The picked rows' menu, whose opening the budget counts.
                try await Self.pick(Self.harbor, in: run)
                try await Self.pick(Self.last, in: run)
                let title = try AccessibilityTree.element(
                    of: run.window,
                    role: kAXStaticTextRole,
                    saying: Self.harbor.display.title,
                    subject: "the playlist's page"
                )
                try await Self.showsMenu(
                    of: try Self.group(around: title),
                    rightClickedAt: try Self.row(Self.harbor, in: run),
                    in: run
                )
            }
        }
    }

    @Test("VoiceOver's menu command opens a found track's menu")
    func aReaderOpensAFoundTracksMenu() async throws {
        let query = "harbor"
        let clock = ManualClock()
        try await FakeApp.with(
            albums: (1...12)
                .map {
                    .album(number: $0, tracks: 1, hasCover: false)
                },
            searchResults: [query: .fake(tracks: [Self.harbor, Self.last])],
            searchClock: clock
        ) { app in
            app.handle.fakeSync.syncStatus.values.owe(.fakeSynced())
            try await GridWindow.open(.landscape, on: app) { run in
                try await run.withKeyFocus {
                    try await run.focusSearchField()
                    try run.type(query)
                    try await clock.untilSleeps(begun: 1)
                    try await run.settled("the search subscription to open")
                    clock.advance(by: .milliseconds(300))
                    try await run.settled("the found tracks to show") {
                        try Self.result(Self.last, in: run) != nil
                    }
                    // The picked rows' menu, as on the playlist's page.
                    for track in [Self.harbor, Self.last] {
                        let card = try #require(
                            try Self.result(track, in: run)
                        )
                        try run.queuedClick(
                            at: run.frame(of: card).center,
                            modifiers: .command
                        )
                        try await run.settled("the found track to be picked")
                    }
                    let found = try #require(
                        try Self.result(Self.harbor, in: run)
                    )
                    try await Self.showsMenu(
                        of: try AccessibilityTree.element(
                            of: run.window,
                            role: kAXButtonRole,
                            saying: try #require(found.description),
                            subject: "the search card"
                        ),
                        rightClickedAt: run.frame(of: found).center,
                        in: run
                    )
                }
            }
        }
    }

    @Test("A Shift-click picks the rows between, and a plain click clears")
    func shiftClickPicksTheRowsBetweenAndAClickClears() async throws {
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                try await Self.pick(Self.harbor, in: run)

                let overExtend = try await run.overBudget(
                    .albumDetail(.pickTrackRange)
                ) {
                    try Self.click(Self.last, .shift, in: run)
                }
                #expect(
                    try Self.selected(in: run)
                        == [Self.harbor, Self.second, Self.last]
                )
                #expect(
                    line.calls.all.filter { $0.name == "trackIdsBetween" } == [
                        RecordedCall(
                            "trackIdsBetween",
                            "\(Self.list), \(Self.harbor.trackId), \(Self.last.trackId)"
                        )
                    ]
                )

                let overClear = try await run.overBudget(
                    .albumDetail(.clearPickedTracks)
                ) {
                    try Self.click(Self.second, [], in: run)
                }
                #expect(try Self.selected(in: run) == [])
                let over = overExtend + overClear
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

// MARK: The playing track's menu

extension ListedTrackMenuTests {
    @Test("The playing track's menu has no Play and acts on that track alone")
    func thePlayingTracksMenuActsOnThatTrackAlone() async throws {
        // The badge's time stands still, so its going is no part of the work.
        try await Fixture.openPlaylistPage(debounceClock: ManualClock()) {
            run,
            line in
            try await run.withKeyFocus {
                try await Self.pick(Self.harbor, in: run)
                try await Self.pick(Self.second, in: run)
                // The playing track is one of the picked rows.
                run.app.handle.fakePlayback.oweNowPlaying(
                    Self.second,
                    playing: false,
                    volume: 0.25,
                    muted: false
                )
                let name = "Now playing, \(Self.second.display.title) by "
                try await run.settled("the bar to show the picked track") {
                    try run.element(startingWith: name, as: .button) != nil
                }
                let bar = try #require(
                    try run.element(startingWith: name, as: .button)
                )

                try await run.checkPlaybackInteraction(
                    .albumDetail(.playTrackNext),
                    on: line,
                    call: RecordedCall(
                        "addPickedNext",
                        "\(BridgeTrackList.release), \([Self.second.trackId])"
                    ),
                    answer: { Self.oweUpNext([Self.second], in: run) },
                    perform: {
                        try run.rightClick(at: run.frame(of: bar).center)
                        try await run.settled("the track's menu to open") {
                            OpenMenu.lines() != nil
                        }
                        #expect(
                            OpenMenu.titles().first == "Play next",
                            "\(OpenMenu.titles())"
                        )
                        try await run.chooseInMenu("Play next")
                    },
                    shows: {
                        let listed = try await Self.upNext(in: run)
                        #expect(listed == [Self.second.display.title])
                    }
                )
            }
        }
    }

    @Test("No menu opens for a playing track the library no longer has")
    func noMenuOpensForAPlayingTrackThatLeftTheLibrary() async throws {
        try await Fixture.open { playback, run, _ in
            let title = Fixture.current.display.title
            try await run.withKeyFocus {
                let bar = try #require(
                    try run.element(
                        startingWith: "Now playing, \(title) by ",
                        as: .button
                    )
                )
                let spot = run.frame(of: bar).center
                try run.rightClick(at: spot)
                try await run.settled("the track's menu to open") {
                    OpenMenu.lines() != nil
                }
                try run.key(.escape)
                try await run.settled("the menu to close") {
                    OpenMenu.lines() == nil
                }

                playback.oweState(
                    .paused(
                        track: .fake(Fixture.current, shows: .removed),
                        reason: .manual
                    )
                )
                try await run.settled("the bar to show the removed track") {
                    try run.element(
                        named: BridgeNowPlayingDisplay.removed.title,
                        as: .button
                    ) != nil
                }
                let over = try await run.overBudget(
                    .playback(.openNowPlayingMenu)
                ) {
                    try run.rightClick(at: spot)
                }
                #expect(OpenMenu.lines() == nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

// MARK: Drops

extension ListedTrackMenuTests {
    @Test("A drop whose tracks core cannot read adds none and says why")
    func aDropThatNamesNoTrackAddsNoneAndSaysWhy() async throws {
        try await Fixture.openPlaylistPage { run, _ in
            run.app.handle.choiceTracks.change { $0 = .failure(Self.refusal) }
            let queue = try run.control("Queue")
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .queueAndPlaylists(.refuseDropOnQueueButton)
                ) {
                    try FakeDrag.drop(
                        TrackDragPayload.encode(
                            [Self.second.trackId],
                            from: Self.list
                        ),
                        on: queue,
                        in: run.window
                    )
                    try await run.settled("the alert to show") {
                        run.window.attachedSheet != nil
                    }
                }
                #expect(run.calls("addToQueue") == [])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                try await run.closeAlert(
                    saying: try #require(DisplayError(Self.refusal)).line
                )
            }
        }
    }

    @Test("Grouped albums dropped on the queue reach core in the grid's order")
    func groupedAlbumsDropInTheGridsOrder() async throws {
        let albums = GridLibraryFixture.albums[1...2].map(\.album.id)
        // What core answers: the albums' tracks in the grid's order.
        let ordered = ["track-b", "track-a"]
        try await GridWindow.openFake(
            .landscape,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                albumTrackIds: ordered
            ),
            // The badge's time stands still, so its going is no part of the
            // drop's work.
            debounceClock: ManualClock()
        ) { run in
            try await run.groupByArtist()
            let queue = try run.control("Queue")
            let over = try await run.overBudget(
                .queueAndPlaylists(.dropAlbumsOnQueueButton),
                settling: "the albums to be queued",
                until: { !run.calls("addToQueue").isEmpty }
            ) {
                try FakeDrag.drop(
                    AlbumDragPayload.encode(albums),
                    on: queue,
                    in: run.window
                )
            }
            let choices: [BridgeTrackChoice] = [.albums(albumIds: albums)]
            #expect(
                run.calls("trackIdsOfChoices")
                    == ["\(choices), \(GridLibraryFixture.newestFirst), true"]
            )
            #expect(run.calls("addToQueue") == ["\(ordered)"])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Picked rows dropped on the queue join it in the order core reads")
    func reversePicksDropInTheOrderCoreReads() async throws {
        // Core's order of the drop's tracks, a repeated one among them.
        let ordered = [Self.harbor, Self.last, Self.harbor].map(\.trackId)
        let theirs = Self.nightDrive(
            [Self.harbor, Self.second, Self.last],
            yours: false
        )
        try await Fixture.openPlaylistPage(
            of: theirs,
            albumTrackIds: ordered,
            // The badge's time stands still, so its going is no part of the
            // drop's work.
            debounceClock: ManualClock()
        ) { run, _ in
            try await run.withKeyFocus {
                try await Self.pick(Self.last, in: run)
                try await Self.pick(Self.harbor, in: run)
            }
            let targets = run.target.uiStore.pickedTracks.targets(
                for: Self.last.trackId
            )
            let queue = try run.control("Queue")
            let over = try await run.overBudget(
                .queueAndPlaylists(.dropTracksOnQueueButton),
                settling: "the tracks to be queued",
                until: { !run.calls("addToQueue").isEmpty }
            ) {
                try FakeDrag.drop(
                    TrackDragPayload.encode(targets, from: Self.list),
                    on: queue,
                    in: run.window
                )
            }
            #expect(
                targets.sorted()
                    == [Self.harbor.trackId, Self.last.trackId].sorted()
            )
            let choices: [BridgeTrackChoice] = [
                .picked(list: Self.list, trackIds: targets)
            ]
            #expect(
                run.calls("trackIdsOfChoices")
                    == ["\(choices), \(GridLibraryFixture.newestFirst), false"]
            )
            #expect(run.calls("addToQueue") == ["\(ordered)"])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

extension ListedTrackMenuTests {
    /// The playlist Night Drive with `tracks`, which is the person's own when
    /// `yours`.
    private static func nightDrive(
        _ tracks: [BridgeListedTrack],
        yours: Bool = true
    ) -> FakePlaylistState {
        let id = FakePlaylistState.nightDriveId
        return FakePlaylistState(
            playlists: [
                .init(
                    id: id,
                    name: "Night Drive",
                    yours: yours,
                    entries: tracks.map {
                        .init(positionId: "\(id)-\($0.trackId)", track: $0)
                    }
                )
            ],
            tracks: tracks
        )
    }

    /// Where the list's row of `track` reads its title, the first text in the
    /// window that does.
    private static func row(
        _ track: BridgeListedTrack,
        in run: HarnessWindow
    ) throws -> CGPoint {
        try run.textFrame(track.display.title).center
    }

    private static func click(
        _ track: BridgeListedTrack,
        _ modifiers: NSEvent.ModifierFlags,
        in run: HarnessWindow
    ) throws {
        try run.queuedClick(at: row(track, in: run), modifiers: modifiers)
    }

    /// Cmd-clicks the row of `track` and returns once the window has settled.
    private static func pick(
        _ track: BridgeListedTrack,
        in run: HarnessWindow
    ) async throws {
        try click(track, .command, in: run)
        try await run.settled("the row of \(track.display.title) to be picked")
    }

    private static func rightClick(
        _ track: BridgeListedTrack,
        in run: HarnessWindow
    ) throws {
        try run.rightClick(at: row(track, in: run))
    }

    /// The first group that holds `element`: the row around a row's text.
    private static func group(around element: AXUIElement) throws
        -> AXUIElement
    {
        var element = element
        while true {
            var parent: CFTypeRef?
            AXUIElementCopyAttributeValue(
                element,
                kAXParentAttribute as CFString,
                &parent
            )
            element = unsafeDowncast(
                try #require(parent, "No group holds the text"),
                to: AXUIElement.self
            )
            let role = try AccessibilityTree.Reader.string(
                element,
                kAXRoleAttribute
            )
            if role == kAXGroupRole { return element }
        }
    }

    /// Expects the show-menu action of `element` to open the lines that a
    /// right click at `point` opens.
    private static func showsMenu(
        of element: AXUIElement,
        rightClickedAt point: CGPoint,
        in run: HarnessWindow
    ) async throws {
        try run.rightClick(at: point)
        try await run.settled("the menu to open") { OpenMenu.lines() != nil }
        let lines = OpenMenu.titles()
        try run.key(.escape)
        try await run.settled("the menu to close") { OpenMenu.lines() == nil }

        let over = try await run.overBudget(
            .queueAndPlaylists(.openListedTrackMenu)
        ) {
            #expect(
                AXUIElementPerformAction(
                    element,
                    kAXShowMenuAction as CFString
                ) == .success
            )
        }
        #expect(OpenMenu.titles() == lines)
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

        try run.key(.escape)
        try await run.settled("the menu to close") { OpenMenu.lines() == nil }
    }

    /// The tracks of Night Drive whose titles the window reads as selected.
    private static func selected(in run: HarnessWindow) throws
        -> [BridgeListedTrack]
    {
        let words = try run.nodes().filter { $0.selected == true }
            .compactMap(\.textWords)
        return [harbor, second, last]
            .filter {
                words.contains($0.display.title)
            }
    }

    /// The search card's row of `track`, one button named by its words.
    private static func result(
        _ track: BridgeListedTrack,
        in run: HarnessWindow
    ) throws -> AccessibilityTree.Node? {
        try run.element(
            startingWith: "\(track.display.title),",
            as: .button
        )
    }

    /// Owes a queue whose Up next lists `tracks`.
    private static func oweUpNext(
        _ tracks: [BridgeListedTrack],
        in run: HarnessWindow
    ) {
        let entries = tracks.map {
            BridgeQueueEntry(entryId: "added-\($0.trackId)", track: $0)
        }
        let playback = run.app.handle.fakePlayback
        playback.upNext.owe(entries)
        playback.queueStatus.owe(Fixture.status(upNext: entries))
    }

    /// Shows the queue in the side pane in place of the playlist's page.
    private static func openQueue(in run: HarnessWindow) async throws {
        run.target.uiStore.openSidePane(.queue)
        try await run.settled("the queue to show") {
            try run.lists("Up next") || run.lists("These tracks")
        }
    }

    /// The titles of Night Drive's tracks that the queue lists under Up next.
    private static func upNext(in run: HarnessWindow) async throws -> [String] {
        try await openQueue(in: run)
        let titles = [harbor, second, last].map(\.display.title)
        return try run.upNext(listing: titles.contains)
    }

    /// Picks the first and last rows, chooses `line` from the first one's
    /// menu, and expects core to get both tracks in one `call`.
    private static func pickedCommand(
        _ line: String,
        as interaction: Interaction,
        call name: String,
        answer: @escaping (GridWindow) async throws -> Void,
        shows: (GridWindow) async throws -> Void
    ) async throws {
        // The badge's time stands still, so its going is no part of the work.
        try await Fixture.openPlaylistPage(debounceClock: ManualClock()) {
            run,
            owed in
            try await run.withKeyFocus {
                try await pick(last, in: run)
                try await pick(harbor, in: run)
                let ids = [harbor.trackId, last.trackId].sorted()
                try await run.checkPlaybackInteraction(
                    interaction,
                    on: owed,
                    call: RecordedCall(name, "\(list), \(ids)"),
                    answer: { try await answer(run) },
                    perform: {
                        try rightClick(harbor, in: run)
                        try await run.chooseInMenu(line)
                    },
                    shows: { try await shows(run) }
                )
            }
        }
    }
}
