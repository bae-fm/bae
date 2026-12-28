import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What a person's page shows of what the catalogs list for the person, in a
/// window of the test's own over a fake core (`FakePeopleState.runLibrary`).
///
/// Spec, §2.3, *The catalogs' lists*: the albums and works the library holds
/// come first and the ones it lacks follow them, dimmed, See all lists the
/// same items in the same order, and one line above the sections says where
/// the lists are not saved whole.
@MainActor
@Suite("A person's page with what the catalogs list")
struct PersonPageListingTests {
    @Test("The albums and works the library lacks follow the library's")
    func lackedFollowHeld() async throws {
        try await PeopleWindow.open(.artists, handle: Self.handle()) { run in
            try await run.pickPerson("Artist", showing: "Albums")

            #expect(try run.listsHeading("4, 3 in your library"))
            #expect(
                try Self.order(of: Self.albumTitles, in: run)
                    == Self.albumTitles
            )
            #expect(
                try Self.saysNotInLibrary("Lacked Album", in: run),
                "the page shows \(run.shownWords())"
            )
            #expect(try !Self.saysNotInLibrary("Album 01", in: run))
            #expect(try Self.saysNotInLibrary("Lacked Work", in: run))
            #expect(try !Self.saysNotInLibrary("Catalogued Work", in: run))
        }
    }

    @Test("See all lists the same albums in the same order")
    func seeAllListsTheSameOrder() async throws {
        let handle = Self.handle(albumsShown: 2)
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Albums")

            try run.pressElement(of: .link) { $0 == "See all" }
            try await run.settled("the whole list to show") {
                try run.listsHeading(Self.discogsNoticeStart)
                    && run.element(startingWith: "Lacked Album", as: .button)
                        != nil
            }

            #expect(
                try Self.order(of: Self.albumTitles, in: run)
                    == Self.albumTitles
            )
            #expect(try Self.saysNotInLibrary("Lacked Album", in: run))
        }
    }

    @Test("A click on a work the library holds that a catalog lists opens it")
    func aCataloguedWorkOpens() async throws {
        try await PeopleWindow.open(.artists, handle: Self.handle()) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            let uiStore = run.target.uiStore

            try run.pressElement { $0.hasPrefix("Catalogued Work") }
            try await run.settled("the work to open") {
                uiStore.libraryPages.last == .work("work-catalogued")
            }
        }
    }

    @Test("A click on an album the library lacks opens its page, Back returns")
    func aLackedAlbumOpensAndBackReturns() async throws {
        let handle = Self.handle()
        handle.albumArea?.lackedAlbums
            .change {
                $0[Self.lackedAlbum.id] = Self.keptLackedAlbum
            }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            let uiStore = run.target.uiStore

            let over = try await run.overBudget(
                .personPage(.openLackedAlbum),
                settling: "the album's page to show its tracks",
                until: { (try? run.listsHeading("Lacked Track")) == true }
            ) {
                try run.pressElement { $0.hasPrefix("Lacked Album") }
            }

            #expect(
                uiStore.libraryPages.last == .lackedAlbum(Self.lackedAlbum.id)
            )

            let back = try await run.overBudget(
                .personPage(.goBackFromLackedAlbum),
                settling: "the album's page to close",
                until: { uiStore.libraryPages.isEmpty }
            ) {
                try run.pressBack()
            }

            #expect(try run.listsHeading("4, 3 in your library"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            #expect(back.isEmpty, "\(back.joined(separator: "\n"))")
        }
    }

    @Test("A click on a work the library lacks opens its page, Back returns")
    func aLackedWorkOpensAndBackReturns() async throws {
        let handle = Self.handle()
        handle.fakePeople.lackedWorks
            .change {
                $0["lacked-work"] = Self.keptLackedWork
            }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            let uiStore = run.target.uiStore

            let over = try await run.overBudget(
                .personPage(.openLackedWork),
                settling: "the work's page to show its parts",
                until: { (try? run.listsHeading("Lacked Part")) == true }
            ) {
                try run.pressElement { $0.hasPrefix("Lacked Work") }
            }

            #expect(uiStore.libraryPages.last == .lackedWork("lacked-work"))

            let back = try await run.overBudget(
                .personPage(.goBackFromLackedWork),
                settling: "the work's page to close",
                until: { uiStore.libraryPages.isEmpty }
            ) {
                try run.pressBack()
            }

            #expect(try run.listsHeading("4, 3 in your library"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            #expect(back.isEmpty, "\(back.joined(separator: "\n"))")
        }
    }

    @Test(
        "One line says why the lists are not saved whole",
        arguments: [
            (
                BridgeListsNotice.fetching(share: 0.4),
                "Fetching more albums and works"
            ),
            (
                BridgeListsNotice.unreachable,
                "bae cannot reach MusicBrainz or Discogs"
            ),
            (
                BridgeListsNotice.noRecord,
                "bae has no MusicBrainz or Discogs record"
            ),
        ]
    )
    func theNoticeShows(notice: BridgeListsNotice, words: String) async throws {
        try await PeopleWindow.open(.artists, handle: Self.handle()) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            #expect(try !run.listsHeading(words))

            run.handle.fakePeople.publishListing(
                Self.listing(notice: notice),
                for: FakePeopleState.personId("Artist")
            )
            try await run.settled("the line to show") {
                try run.listsHeading(words)
            }

            run.handle.fakePeople.publishListing(
                Self.listing(),
                for: FakePeopleState.personId("Artist")
            )
            try await run.settled("the line to go") {
                try !run.listsHeading(words)
            }
        }
    }

    @Test("A whole list of albums opened at once has Discogs' notice")
    func aWholeListOpenedAtOnceHasDiscogsNotice() async throws {
        let reads = PersonReads.fixed(
            head: BridgePersonHead(
                personId: "person-0",
                name: "Person Name",
                picture: nil,
                alsoKnownAs: nil,
                linked: [],
                unlinked: []
            ),
            sections: [
                BridgeListedSection.ofLibrary(
                    kind: .albums,
                    count: 1,
                    shown: 1,
                    most: 12,
                    showsSeeAll: false
                )
            ],
            listedAlbums: [.albums: [.lacked(item: Self.lackedAlbum)]],
            wholeListDiscogsPage: Self.discogsPage
        )
        try await SnapshotTestSupport.withHostedWindow(
            MacPersonSeeAll(
                seeAll: PersonSeeAll(personId: "person-0", section: .albums),
                headReader: PersonHeadReader(),
                list: nil,
                columns: nil
            )
            .environment(BugReports.recording())
            .environment(Library(personReads: reads))
            .environment(UiStore())
            .environment(ImageStore(fetchLibraryImageBytes: { _, _ in nil })),
            size: NSSize(width: 620, height: 720)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            // The list's read starts from a task of the view's own, and
            // nothing reports a change of the window's words.
            try await Wait.until(
                atFramesOf: LeasedDisplay.screen(),
                by: ContinuousClock.now.advanced(by: HangGuard.duration)
            ) {
                autoreleasepool {
                    let tree = try? AccessibilityTree.read(
                        of: window,
                        subject: "See all"
                    )
                    return tree?.nodes
                        .contains { node in
                            (node.names + [node.textWords].compactMap { $0 })
                                .contains {
                                    $0.hasPrefix(Self.discogsNoticeStart)
                                }
                        } == true
                }
            }
        }
    }
}

/// The page's fixture, and how a test reads the page.
extension PersonPageListingTests {

    private static let albumTitles = [
        "Album 00", "Album 01", "Album 02", "Lacked Album",
    ]

    private static let discogsPage = URL(
        string: "https://example.com/discogs/284731"
    )

    private static var discogsNoticeStart: String {
        String(bridgeDiscogsDataNotice().prefix(20))
    }

    static let lackedAlbum = BridgeLackedItem(
        id: "lacked-album",
        title: "Lacked Album",
        year: 1975,
        credit: nil,
        coverUrl: nil
    )

    static let keptLackedAlbum = BridgeLackedAlbum(
        title: "Lacked Album",
        year: 1975,
        coverUrl: nil,
        catalogs: [],
        heldAlbumId: nil,
        content: .kept(
            album: BridgeKeptLackedAlbum(
                artistLine: BridgeCreditLine(names: [
                    BridgeCreditedName(name: "Artist", join: nil, link: nil)
                ]),
                discogsPage: nil,
                trackGroups: [
                    BridgeLackedTrackGroup(
                        heading: nil,
                        tracks: [
                            BridgeLackedTrack(
                                position: "1",
                                title: "Lacked Track",
                                artistLine: nil,
                                duration: BridgeDurationClock(
                                    negative: false,
                                    hours: nil,
                                    minutes: 3,
                                    seconds: 20
                                )
                            )
                        ],
                        secondColumnStart: nil
                    )
                ],
                sections: [
                    .works(
                        heading: .works,
                        works: [
                            performed(
                                "Held Work",
                                .held(workId: "work-catalogued")
                            ),
                            performed(
                                "Lacked Work",
                                .lacked(workKey: "lacked-work")
                            ),
                        ]
                    )
                ]
            )
        )
    )

    static let keptLackedWork = BridgeLackedWork(
        title: "Lacked Work",
        musicbrainzUrl: URL(string: "https://example.com/work")!,
        heldWorkId: nil,
        content: .kept(
            work: BridgeKeptLackedWork(
                workType: "Suite",
                writers: [
                    BridgeLackedWorkWriter(
                        name: "Artist",
                        link: .artist(id: FakePeopleState.personId("Artist")),
                        picture: nil,
                        role: BridgeCreditRole(
                            role: .verbatim(text: "Composer"),
                            qualifiers: []
                        )
                    )
                ],
                parts: [
                    part("Held Part", .held(workId: "work-catalogued")),
                    part("Lacked Part", .lacked(workKey: "lacked-part")),
                ]
            )
        )
    )

    /// A work that the lacked album's track performs, whose row opens `page`.
    private static func performed(_ title: String, _ page: BridgeWorkPage)
        -> BridgeDetailsWork
    {
        BridgeDetailsWork(
            workId: title,
            title: title,
            depth: 0,
            page: page,
            composers: nil,
            tracks: nil
        )
    }

    /// A part of the lacked work, whose row opens `page`.
    private static func part(_ title: String, _ page: BridgeWorkPage)
        -> BridgeLackedWorkPart
    {
        BridgeLackedWorkPart(
            page: page,
            title: title,
            writers: nil
        )
    }

    /// The fake core where the artist's page has three of the library's
    /// albums and one it lacks, of which the page shows the first
    /// `albumsShown`, and a work of each kind.
    static func handle(albumsShown: UInt64 = 4) -> FakeAppHandle {
        PeopleWindow.handle { people in
            let held = Array(
                (people.persons[0].albums[.albums] ?? []).prefix(3)
            )
            people.persons[0].sections = sections(albumsShown: albumsShown)
            people.persons[0].listing = listing(albumsShown: albumsShown)
            people.persons[0].listedAlbums = [
                .albums: held.map { .held(album: $0) }
                    + [.lacked(item: lackedAlbum)]
            ]
            people.persons[0].listedWorks = [
                .credited(
                    work: BridgePersonWork(
                        id: 1,
                        work: FakeWorkPage.summary(
                            id: "work-credited",
                            title: "Credited Work",
                            composer: "Artist"
                        ),
                        part: false,
                        pageWorkId: "work-credited"
                    )
                ),
                .catalogued(
                    work: FakeWorkPage.summary(
                        id: "work-catalogued",
                        title: "Catalogued Work",
                        composer: "Artist"
                    )
                ),
                .lacked(
                    item: BridgeLackedItem(
                        id: "lacked-work",
                        title: "Lacked Work",
                        year: nil,
                        credit: "Artist",
                        coverUrl: nil
                    )
                ),
            ]
            people.persons[0].wholeListDiscogsPage = discogsPage
        }
    }

    private static func sections(albumsShown: UInt64) -> [BridgeListedSection] {
        [
            BridgeListedSection.ofLibrary(
                kind: .albums,
                count: 4,
                shown: albumsShown,
                most: 12,
                showsSeeAll: albumsShown < 4
            ),
            BridgeListedSection.ofLibrary(
                kind: .works,
                count: 3,
                shown: 3,
                most: 5,
                showsSeeAll: false
            ),
        ]
    }

    private static func listing(
        albumsShown: UInt64 = 4,
        notice: BridgeListsNotice? = nil
    ) -> BridgePersonListing {
        BridgePersonListing(
            sections: sections(albumsShown: albumsShown)
                .map { section in
                    BridgeListedSection(
                        kind: section.kind,
                        count: section.count,
                        held: section.count - 1,
                        shown: section.shown,
                        most: section.most,
                        showsSeeAll: section.showsSeeAll,
                        discogsPage: nil
                    )
                },
            notice: notice
        )
    }

    /// `titles` in the order their rows or tiles read on screen, line by line.
    private static func order(
        of titles: [String],
        in run: HarnessWindow
    ) throws -> [String] {
        try run.elements(of: .button)
            .compactMap { node in
                titles.first { run.isRow(node, titled: $0) }
                    .map { (title: $0, frame: run.frame(of: node)) }
            }
            .sorted {
                // AppKit's screen coordinates grow upward.
                ($1.frame.maxY, $0.frame.minX)
                    < ($0.frame.maxY, $1.frame.minX)
            }
            .map(\.title)
    }

    private static func saysNotInLibrary(
        _ title: String,
        in run: HarnessWindow
    ) throws -> Bool {
        try run.elements(of: .button)
            .filter { run.isRow($0, titled: title) }
            .contains { node in
                run.names(node)
                    .contains { $0.hasSuffix("Not in your library") }
            }
    }
}
