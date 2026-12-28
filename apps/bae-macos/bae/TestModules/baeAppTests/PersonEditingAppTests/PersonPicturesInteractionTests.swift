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
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person works in a person's pictures sheet, which the editor's
/// **Browse sources…** opens, in a window of the test's own over a fake core
/// (`FakePeopleState.runLibrary`).
///
/// Spec, §2.3, *A person's pictures*: each picture is a button that picks it,
/// which VoiceOver reads by its section with the picture's chip as its value,
/// and VoiceOver says which picture is picked. A kept picture offers Use as
/// main and Remove, a source's picture offers Keep, and Add picture… keeps a
/// picked file.
///
/// Spec, §2.5, *Discogs' data notice*: the notice ends the Discogs section and
/// shows under a picture from Discogs picked in the sheet.
@MainActor
@Suite("A person's pictures sheet")
struct PersonPicturesInteractionTests {
    private static let keptName = "Kept in your library"
    /// The call that reaches core's people, which each write and fetch makes
    /// first.
    private static let people = RecordedCall("people")
    private static let commons = "https://commons.invalid/picture"
    private static let discogs = "https://discogs.invalid/picture"
    private static let twoKept = ["main-picture", "other-picture"]
        .map {
            BridgePersonPicture(
                pictureId: $0,
                image: nil,
                isMain: $0 == "main-picture",
                originUrl: nil,
                discogsPage: nil
            )
        }
    private static let discogsAddress = "https://www.discogs.com/artist/1"

    @Test("The notice under the Discogs section opens the page with the data")
    func theDiscogsSectionsNoticeOpensThePage() async throws {
        let page = try #require(URL(string: Self.discogsAddress))
        try await withPictures(
            sections: [
                Self.section(.discogs, Self.discogs, discogsPage: page)
            ]
        ) { run, pictures in
            let link = try #require(
                try AccessibilityTree.layerNodes(in: pictures)
                    .first { $0.names.contains(bridgeDiscogsDataNotice()) }
            )

            try await run.interact(.personPictures(.openDiscogsNotice)) {
                try run.press(LayerControl(window: pictures, node: link))
            } check: {
                #expect(run.openedLinks.addresses == [page])
            }
        }
    }

    @Test("A picked Discogs picture shows the notice, not where it is from")
    func aPickedDiscogsPictureShowsTheNotice() async throws {
        let page = try #require(URL(string: Self.discogsAddress))
        try await withPictures(
            sections: [
                Self.section(.discogs, Self.discogs, discogsPage: page)
            ]
        ) { run, pictures in
            try await run.pick(
                0,
                of: "Discogs",
                in: pictures,
                offering: "Keep"
            )

            // One under the section and one under the picked picture.
            let words = try run.layerWords(in: pictures)
            #expect(
                words.filter { $0 == bridgeDiscogsDataNotice() }.count == 2
            )
            #expect(!words.contains("From Discogs, not kept"))
        }
    }

    @Test("Only a kept picture copied from Discogs shows the notice")
    func aKeptDiscogsPictureShowsTheNotice() async throws {
        let page = try #require(URL(string: Self.discogsAddress))
        var kept = Self.twoKept
        kept[1].discogsPage = page
        try await withPictures(
            kept: kept,
            sections: [Self.section(.commons, Self.commons)]
        ) { run, pictures in
            try await run.pick(
                0,
                of: Self.keptName,
                in: pictures,
                offering: "Remove"
            )
            #expect(
                !(try run.layerWords(in: pictures))
                    .contains(bridgeDiscogsDataNotice())
            )

            try await run.pick(
                1,
                of: Self.keptName,
                in: pictures,
                offering: "Remove"
            )
            try await run.settled()

            let words = try run.layerWords(in: pictures)
            #expect(words.contains(bridgeDiscogsDataNotice()))
            #expect(words.contains(Self.keptName))
        }
    }

    @Test("A click on a kept picture picks it")
    func clickPicksAKeptPicture() async throws {
        try await withPictures(kept: Self.twoKept) { run, pictures in
            let tiles = try run.pictureTiles(named: Self.keptName, in: pictures)
            try #require(tiles.count == 2)
            #expect(tiles.map { $0.selected == true } == [false, false])

            let over = try await run.overBudget(
                .personPictures(.pickKeptPicture),
                settling: "the picked picture to show large",
                until: {
                    !run.calls("subscribePersonPicture").isEmpty
                }
            ) {
                try run.press(LayerControl(window: pictures, node: tiles[1]))
            }

            #expect(
                try run.layerWords(in: pictures).contains("Use as main")
            )
            #expect(
                try run.pictureTiles(named: Self.keptName, in: pictures)
                    .map { $0.selected == true } == [false, true]
            )
            #expect(
                run.calls("subscribePersonPicture")
                    == ["person-artist, other-picture"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click on a source's picture picks it")
    func clickPicksASourcesPicture() async throws {
        try await withPictures(
            sections: [Self.section(.commons, Self.commons)]
        ) { run, pictures in
            let name = "Wikimedia Commons"
            let tiles = try run.pictureTiles(named: name, in: pictures)
            try #require(tiles.count == 1)
            #expect(tiles.map { $0.selected == true } == [false])

            let over = try await run.overBudget(
                .personPictures(.pickSourcePicture),
                settling: "the picked picture to show large",
                until: {
                    !run.calls("subscribeSourcePictureKept").isEmpty
                }
            ) {
                try run.press(LayerControl(window: pictures, node: tiles[0]))
            }

            #expect(try run.layerWords(in: pictures).contains("Keep"))
            #expect(
                try run.pictureTiles(named: name, in: pictures)
                    .map { $0.selected == true } == [true]
            )
            #expect(
                run.calls("subscribeSourcePictureKept")
                    == ["person-artist, \(Self.commons)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

/// What the sheet's buttons write, and what it asks core for.
extension PersonPicturesInteractionTests {
    @Test("A cancelled Add picture… writes nothing and shows no error")
    func aCancelledAddPictureWritesNothing() async throws {
        try await withPictures(kept: Self.twoKept) { run, pictures in
            try await run.interact(.personPictures(.addPersonPicture)) {
                try run.press(
                    try run.listedControl(named: "Add picture…", in: pictures)
                )
            } check: {
                #expect(run.panels.shown != nil)
                #expect(pictures.attachedSheet == nil)
                #expect(run.target.uiStore.alert.errors.isEmpty)
            }
        }
    }

    @Test("A file that core cannot read as a picture is refused")
    func aFileThatIsNoPictureIsRefused() async throws {
        let bytes = Data("not a picture".utf8)
        let file = try Self.file(bytes)
        defer { try? FileManager.default.removeItem(at: file) }
        try await withPictures(kept: Self.twoKept) { run, pictures in
            run.app.handle.fakePeople.keepPictureError.change {
                $0 = BridgeError.Diagnostic(
                    category: .unreadablePicture,
                    detail: "not a picture"
                )
            }
            run.panels.answer = .choose(file)

            try await run.interact(
                .personPictures(.addPersonPicture),
                calls: [Self.people, Self.keeping(bytes)]
            ) {
                try run.press(
                    try run.listedControl(named: "Add picture…", in: pictures)
                )
            } check: {
                let tiles = try run.pictureTiles(
                    named: Self.keptName,
                    in: pictures
                )
                #expect(tiles.count == 2)
            }

            try await run.closeAlert(saying: "Could not read that picture.")
        }
    }

    @Test("A tile is named by its source, with its chip as its value")
    func aTileIsNamedByItsSourceAndChip() async throws {
        let bytes = Data("a picture".utf8)
        let file = try Self.file(bytes)
        defer { try? FileManager.default.removeItem(at: file) }
        try await withPictures(
            kept: Self.twoKept,
            sections: [Self.section(.discogs, Self.discogs, kept: true)]
        ) { run, pictures in
            run.panels.answer = .choose(file)

            try await run.interact(
                .personPictures(.addPersonPicture),
                calls: [Self.people, Self.keeping(bytes)]
            ) {
                try run.press(
                    try run.listedControl(named: "Add picture…", in: pictures)
                )
            } check: {
                let kept = try run.pictureTiles(
                    named: Self.keptName,
                    in: pictures
                )
                #expect(
                    kept.map { $0.valueWords ?? "" }
                        == ["Main", "", "From this Mac"]
                )
                let source = try run.pictureTiles(
                    named: "Discogs",
                    in: pictures
                )
                #expect(source.map { $0.valueWords ?? "" } == ["Kept"])
                let buttons = try AccessibilityTree.layerNodes(in: pictures)
                    .filter { $0.role == NSAccessibility.Role.button.rawValue }
                #expect(
                    buttons.flatMap { $0.names }
                        == [
                            "Add picture…", "Done", Self.keptName,
                            Self.keptName, Self.keptName, "Discogs",
                        ]
                )
            }
        }
    }

    @Test("Keep shows a refusal, and turns into Kept once core keeps it")
    func keepingASourcePictureTurnsKeepOff() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        let keep = Self.keeping(source: Self.commons)
        try await withPictures(
            sections: [Self.section(.commons, Self.commons)]
        ) { run, pictures in
            try await run.pick(
                0,
                of: "Wikimedia Commons",
                in: pictures,
                offering: "Keep"
            )
            run.app.handle.fakePeople.keepPictureError.change { $0 = refusal }

            try await run.interact(
                .personPictures(.keepSourcePicture),
                calls: [Self.people, keep]
            ) {
                try run.press(
                    try run.listedControl(named: "Keep", in: pictures)
                )
            } check: {
            }

            try await run.closeAlert(
                saying: try #require(DisplayError(refusal)).line
            )
            run.app.handle.fakePeople.keepPictureError.change { $0 = nil }

            try await run.interact(
                .personPictures(.keepSourcePicture),
                calls: [Self.people, keep]
            ) {
                try run.press(
                    try run.listedControl(named: "Keep", in: pictures)
                )
            } check: {
                let buttons = try AccessibilityTree.layerNodes(in: pictures)
                    .filter {
                        $0.role == NSAccessibility.Role.button.rawValue
                    }
                #expect(
                    buttons.filter { $0.names.contains("Kept") }
                        .map { $0.enabled } == [false]
                )
                #expect(!buttons.contains { $0.names.contains("Keep") })
            }
        }
    }

    @Test("Removing the main picture gives the next one the Main mark")
    func removingTheMainPictureShowsTheNextMain() async throws {
        try await withPictures(kept: Self.twoKept) { run, pictures in
            try await run.pick(
                0,
                of: Self.keptName,
                in: pictures,
                offering: "Remove"
            )

            try await run.interact(
                .personPictures(.removePersonPicture),
                calls: [
                    Self.people,
                    RecordedCall(
                        "removePersonPicture",
                        "person-artist, main-picture"
                    ),
                ]
            ) {
                try run.press(
                    try run.listedControl(named: "Remove", in: pictures)
                )
            } check: {
                let tiles = try run.pictureTiles(
                    named: Self.keptName,
                    in: pictures
                )
                #expect(tiles.map { $0.valueWords ?? "" } == ["Main"])
                #expect(tiles.map { $0.selected == true } == [false])
                let remove = try run.enabledLayerControl(
                    named: "Remove",
                    in: pictures
                )
                #expect(remove == nil)
            }
        }
    }

    @Test("Use as main moves the Main mark to the picked picture")
    func usingAPictureAsMainMovesTheMark() async throws {
        try await withPictures(kept: Self.twoKept) { run, pictures in
            try await run.pick(
                1,
                of: Self.keptName,
                in: pictures,
                offering: "Use as main"
            )

            try await run.interact(
                .personPictures(.useMainPersonPicture),
                calls: [
                    Self.people,
                    RecordedCall(
                        "setMainPersonPicture",
                        "person-artist, other-picture"
                    ),
                ]
            ) {
                try run.press(
                    try run.listedControl(named: "Use as main", in: pictures)
                )
            } check: {
                let tiles = try run.pictureTiles(
                    named: Self.keptName,
                    in: pictures
                )
                #expect(tiles.map { $0.valueWords ?? "" } == ["", "Main"])
                #expect(tiles.map { $0.selected == true } == [false, true])
                let buttons = try AccessibilityTree.layerNodes(in: pictures)
                    .filter { $0.names.contains("Use as main") }
                #expect(buttons.map { $0.enabled } == [false])
            }
        }
    }

    @Test("Done ends the sheet's reads, while its write goes on and can fail")
    func aWriteTheSheetStartedGoesOnAfterDone() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        let keep = Self.keeping(source: Self.commons)
        try await withArtist(
            sections: [Self.section(.commons, Self.commons)]
        ) { run in
            // The sheet ends its reads once its window goes, so the test
            // keeps that window only weakly.
            weak let pictures = try await run.openPersonPictures()
            let editor = try #require(run.window.attachedSheet)
            try await run.pick(
                0,
                of: "Wikimedia Commons",
                in: try #require(pictures),
                offering: "Keep"
            )
            run.app.handle.fakePeople.keepPictureError.change { $0 = refusal }
            run.app.line.hold(call: keep.name)
            try autoreleasepool {
                let sheet = try #require(pictures)
                try run.press(try run.listedControl(named: "Keep", in: sheet))
            }
            try await run.settled("the keep to reach core") {
                run.app.line.waitingCalls == [keep]
            }

            try await run.interact(.personPictures(.closePersonPictures)) {
                try autoreleasepool {
                    let sheet = try #require(pictures)
                    try run.press(
                        try run.listedControl(named: "Done", in: sheet)
                    )
                }
            } check: {
                #expect(editor.attachedSheet == nil)
                #expect(run.app.line.waitingCalls == [keep])
            }
            try await run.settled("the closed sheet's reads to end") {
                // The editor's read of the kept pictures stays.
                run.app.line.openReads.map(\.subscription.name)
                    .filter { $0.contains("Picture") }
                    == ["PersonPicturesSubscription"]
            }

            #expect(run.app.line.handOnHeld(call: keep.name))
            try await run.settled("the failed keep to show") {
                editor.attachedSheet != nil
            }
            try await run.closeAlert(
                saying: try #require(DisplayError(refusal)).line
            )
        }
    }

    @Test("Picking another source picture drops the first one's bytes")
    func aLateSourcePictureIsDropped() async throws {
        let commonsBytes = RecordedCall("sourcePictureBytes", Self.commons)
        let discogsBytes = RecordedCall("sourcePictureBytes", Self.discogs)
        try await withPictures(
            sections: [
                Self.section(.commons, Self.commons),
                Self.section(.discogs, Self.discogs),
            ]
        ) { run, pictures in
            run.app.line.hold(call: "sourcePictureBytes")
            let commons = try #require(
                try run.pictureTiles(named: "Wikimedia Commons", in: pictures)
                    .first
            )
            let discogs = try #require(
                try run.pictureTiles(named: "Discogs", in: pictures).first
            )
            try run.press(LayerControl(window: pictures, node: commons))
            try await run.settled("the first picture's bytes to be asked") {
                run.app.line.waitingCalls == [commonsBytes]
            }

            try await run.interact(
                .personPictures(.pickAnotherSourcePicture),
                calls: [
                    Self.people,
                    RecordedCall(
                        "subscribeSourcePictureKept",
                        "person-artist, \(Self.discogs)"
                    ),
                    Self.people,
                    discogsBytes,
                ]
            ) {
                try run.press(LayerControl(window: pictures, node: discogs))
            } check: {
                #expect(run.app.line.waitingCalls == [discogsBytes])
            }

            #expect(run.app.line.handOnHeld(call: "sourcePictureBytes"))
            try await run.settled("the picked picture to arrive") {
                try !run.layerWords(in: pictures).contains("Loading")
            }
            #expect(run.target.uiStore.alert.errors.isEmpty)

            // The picture that arrived is not shown under the next pick.
            try run.press(LayerControl(window: pictures, node: commons))
            try await run.settled("the next picture's bytes to be asked") {
                run.app.line.waitingCalls == [commonsBytes]
            }
            #expect(try run.layerWords(in: pictures).contains("Loading"))
        }
    }
}

extension PersonPicturesInteractionTests {
    /// Opens the artist's pictures sheet and runs `body` in its key focus.
    /// The artist keeps `kept`, and the linked sources answer `sections`.
    private func withPictures(
        kept: [BridgePersonPicture] = [],
        sections: [BridgePictureSection] = [],
        _ body: (HarnessWindow, NSWindow) async throws -> Void
    ) async throws {
        try await withArtist(kept: kept, sections: sections) { run in
            try await body(run, try await run.openPersonPictures())
        }
    }

    /// Opens the artist's page and runs `body` in its window's key focus. The
    /// artist keeps `kept`, and the linked sources answer `sections`.
    private func withArtist(
        kept: [BridgePersonPicture] = [],
        sections: [BridgePictureSection],
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            artistPictures: kept,
            artistSources: BridgePersonSourcePictures(
                sections: sections,
                asking: nil,
                unreachable: nil,
                musicbrainzBusy: false
            ),
            sourceImage: FakeAlbumPage.runCover
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                try await body(run)
            }
        }
    }

    /// The section of `source` with one picture, at `url`.
    private static func section(
        _ source: BridgeFetchedSource,
        _ url: String,
        kept: Bool = false,
        discogsPage: URL? = nil
    ) -> BridgePictureSection {
        BridgePictureSection(
            source: source,
            state: .pictures(
                pictures: [BridgeSourcePicture(url: url, kept: kept)],
                count: 1,
                discogsPage: discogsPage
            )
        )
    }

    /// A file the person can choose, with `bytes` in it.
    private static func file(_ bytes: Data) throws -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("\(UUID().uuidString).png")
        try bytes.write(to: url)
        return url
    }

    /// The call that keeps a picked file of `bytes` for the artist.
    private static func keeping(_ bytes: Data) -> RecordedCall {
        RecordedCall(
            "keepPersonPicture",
            "person-artist, \(bytes.base64EncodedString())"
        )
    }

    /// The call that keeps the source picture at `url` for the artist.
    private static func keeping(source url: String) -> RecordedCall {
        RecordedCall("keepPersonSourcePicture", "person-artist, \(url)")
    }
}

extension HarnessWindow {
    /// Picks the tile at `index` of those named `name` in the pictures sheet,
    /// as setup, and returns once the sheet offers the button `action`.
    fileprivate func pick(
        _ index: Int,
        of name: String,
        in pictures: NSWindow,
        offering action: String
    ) async throws {
        let tiles = try pictureTiles(named: name, in: pictures)
        try #require(tiles.indices.contains(index))
        try press(LayerControl(window: pictures, node: tiles[index]))
        try await settled("the picked picture to offer \(action)") {
            try enabledLayerControl(named: action, in: pictures) != nil
        }
    }
}
