import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A Found folder's import pane: the folder it is about, its cover, and the
/// pane that replaces it when another folder is selected. Spec §3.2 and §3.7,
/// The cover.
@MainActor
@Suite("An import folder's pane")
struct ImportPaneFolderTests {
    @Test("A picture of the folder dropped on the cover becomes it")
    func aPictureDraggedOntoTheCoverBecomesIt() async throws {
        try await ImportPaneFixture.open(
            candidate: Self.withPicture,
            pictureBytes: BoardArtwork.gradient(named: "Import pane cover")
        ) { fake in
            fake.candidates.write.change {
                $0 = { command, candidate in
                    guard case .setCover = command else {
                        throw ImportPaneFixture.unexpected(command)
                    }
                    var covered = candidate
                    covered.summary?.cover = Self.pictureSource
                    return covered
                }
            }
        } _: { run in
            let cover = try run.control("Change cover")
            // The pane's gallery has read the picture already.
            let reads = ImportPaneFixture.pictureCalls(
                of: Self.pictureSource,
                in: run
            )
            let over = try await run.overBudget(
                .importPane(.dropCover),
                settling: "the cover to read the picture",
                until: {
                    ImportPaneFixture.pictureCalls(
                        of: Self.pictureSource,
                        in: run
                    ) > reads
                }
            ) {
                try FakeDrag.drop(
                    Self.picture.fileId,
                    on: cover,
                    in: run.window
                )
            }
            let selection = BridgeCoverSelection.releaseImage(
                fileId: Self.picture.fileId
            )
            #expect(
                run.calls("import.setCandidateCover") == [
                    "\(ImportPaneFixture.encodedKey), \(selection)"
                ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A refused cover is told after the person leaves the folder")
    func aRefusedCoverIsToldAfterThePersonLeavesTheFolder() async throws {
        let write = "import.setCandidateCover"
        let refusal = BridgeError.Diagnostic(
            category: .import,
            detail: "the disc would not read"
        )
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.withPicture,
            pictureBytes: BoardArtwork.gradient(named: "Import pane cover")
        ) { fake in
            ImportPaneFixture.addSecondFolder(to: fake)
            fake.candidates.write.change {
                $0 = { _, _ in throw refusal }
            }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: write)
                try FakeDrag.drop(
                    Self.picture.fileId,
                    on: try run.control("Change cover"),
                    in: run.window
                )
                try await run.settled("the cover to be sent") {
                    run.calls(write).count == 1
                }
                try await ImportPaneLookupTests.showSecondFolder(in: run)
                let over = try await run.overBudget(
                    .importPane(.refuseCoverAfterLeaving),
                    settling: "the refusal to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    #expect(run.app.line.handOnHeld(call: write))
                }
                let alert = try #require(run.window.attachedSheet)
                #expect(
                    try run.alertWords(in: alert)
                        .contains {
                            $0.hasPrefix("Could not change the cover: ")
                        }
                )
                try await run.closeAlert(
                    saying: try #require(DisplayError(refusal)).line
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A return to a folder shows its new tracks")
    func aReturnToTheShownFolderShowsItsNewTracks() async throws {
        let renamed = MappingFixtures.audioRow(
            1,
            track: MappingFixtures.trackEdit(
                0,
                title: "Renamed Track",
                file: .standalone(fileId: "1.flac")
            ),
            lengthMs: 201_000
        )
        try await ImportPaneFixture.open(
            candidate: ImportPaneFixture.candidate(runs: Self.twoTracks)
        ) { fake in
            ImportPaneFixture.addSecondFolder(to: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await ImportPaneLookupTests.showSecondFolder(in: run)
                // No pane reads the first folder, so its tracks change
                // unseen.
                run.app.handle.fakeImport.candidates.candidates.change {
                    $0[ImportPaneFixture.key] = ImportPaneFixture.candidate(
                        runs: [renamed]
                    )
                }
                let over = try await run.overBudget(
                    .importPane(.returnToAFolder),
                    settling: "the first folder to be read again",
                    until: {
                        run.calls("importCandidateLeftOut.setId").last
                            == ImportPaneFixture.encodedKey
                    }
                ) {
                    try HostedInput.click(
                        row: 0,
                        in: ImportListFixture.table(in: run)
                    )
                }
                #expect(try Self.titles(in: run) == ["Renamed Track"])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The folder before takes no change until the next one's reads answer")
    func aPreviousFoldersControlsAreOffUntilTheNextOnesReadsAnswer()
        async throws
    {
        let summary = "ImportSelectionSubscription"
        let lastRead = "ImportCandidateLeftOutSubscription"
        let separate = BridgeCandidateAction.separate.rowLabel
        let controls: [(String, HarnessWindow.Role)] = [
            ("Import", .button), ("Album title", .textField),
        ]
        try await ImportPaneFixture.open(
            candidate: Self.combinedWithPicture,
            pictureBytes: BoardArtwork.gradient(named: "Import pane cover")
        ) { fake in
            ImportPaneFixture.addSecondFolder(
                to: fake,
                candidate: Self.secondFolder
            )
            fake.folderImages.change {
                $0 = { _ in
                    BridgeFolderImages(
                        images: [Self.picture],
                        focus: .init(image: Self.picture, neighbors: nil)
                    )
                }
            }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(read: summary)
                run.app.line.hold(read: lastRead)
                let off = controls + [(separate, .button)]
                let overLeaving = try await run.overBudget(
                    .importPane(.leaveForAFolderBeingRead)
                ) {
                    try HostedInput.click(
                        row: 1,
                        in: ImportListFixture.table(in: run)
                    )
                }
                // Before core says what the selection is now.
                for (name, role) in off {
                    #expect(
                        try run.element(named: name, as: role)?.enabled
                            == false,
                        "\(name)"
                    )
                }
                let overReading = try await run.overBudget(
                    .importPane(.readTheSelectedFolder),
                    settling: "the second folder's reads to start",
                    until: {
                        run.calls("importCandidateLeftOut.setId").last
                            == ImportPaneFixture.secondKey
                            .base64EncodedString()
                    }
                ) {
                    #expect(run.app.line.handOn(read: summary))
                }
                for (name, role) in off {
                    #expect(
                        try run.element(named: name, as: role)?.enabled
                            == false,
                        "\(name)"
                    )
                }
                let start = try #require(
                    try run.element(named: "Import", as: .button)
                )
                let keepSeparate = try #require(
                    try run.element(named: separate, as: .button)
                )
                let cover = try #require(
                    try run.element(named: "Change cover", as: .button)
                )
                let overPress = try await run.overBudget(
                    .importPane(.pressPreviousFoldersControls)
                ) {
                    try HostedInput.click(start, in: run.window)
                    try HostedInput.click(keepSeparate, in: run.window)
                    try Self.dragPicture(onto: cover, in: run)
                }
                #expect(run.calls("import.startImport").isEmpty)
                #expect(run.calls("importList.separateSelection").isEmpty)
                #expect(run.calls("import.setCandidateCover").isEmpty)

                // The folder's line and its pictures still work.
                try run.press("Reveal in Finder")
                #expect(run.panels.revealed.count == 2)
                try run.press(Self.picture.name)
                try await run.settled("the picture to open") {
                    run.target.uiStore.lightbox != nil
                }
                run.target.uiStore.closeLightbox()
                try await run.settled()

                let overShowing = try await run.overBudget(
                    .importPane(.showTheFolderAfterACombinedOne)
                ) {
                    #expect(run.app.line.handOn(read: lastRead))
                }
                for (name, role) in controls {
                    #expect(
                        try run.element(named: name, as: role)?.enabled
                            == true,
                        "\(name)"
                    )
                }
                let over = overLeaving + overReading + overPress + overShowing
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A second folder's partial answers show no row of both folders")
    func aSecondCandidatesPartialAnswersShowNoRowOfBoth() async throws {
        let lastRead = "ImportCandidateLeftOutSubscription"
        try await ImportPaneFixture.open(
            candidate: ImportPaneFixture.candidate(runs: Self.twoTracks)
        ) { fake in
            ImportPaneFixture.addSecondFolder(
                to: fake,
                candidate: Self.secondFolder
            )
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(read: lastRead)
                try HostedInput.click(
                    row: 1,
                    in: ImportListFixture.table(in: run)
                )
                try await run.settled("the second folder's reads to start") {
                    run.calls("importCandidateLeftOut.setId").last
                        == ImportPaneFixture.secondKey.base64EncodedString()
                }
                #expect(
                    try ImportPaneLookupTests.field(
                        "Album title",
                        shows: "Album Title",
                        in: run
                    )
                )
                #expect(try Self.titles(in: run) == ["Track 1", "Track 2"])
                let start = try #require(
                    try run.element(named: "Import", as: .button)
                )
                let overPress = try await run.overBudget(
                    .importPane(.pressPreviousFoldersControls)
                ) {
                    try HostedInput.click(start, in: run.window)
                }
                #expect(run.calls("import.startImport").isEmpty)
                let over = try await run.overBudget(
                    .importPane(.showTheSecondFolder)
                ) {
                    #expect(run.app.line.handOn(read: lastRead))
                }
                #expect(
                    try ImportPaneLookupTests.field(
                        "Album title",
                        shows: "Second Album",
                        in: run
                    )
                )
                #expect(try Self.titles(in: run) == ["Second Track"])
                let allOver = overPress + over
                #expect(
                    allOver.isEmpty,
                    "\(allOver.joined(separator: "\n"))"
                )
            }
        }
    }

    @Test("An imported folder's editor is off while the next one is read")
    func anImportedFoldersEditorIsOffUntilTheNextOnesReadsAnswer()
        async throws
    {
        let lastRead = "ImportCandidateLeftOutSubscription"
        let handle = ImportPaneFixture.imported()
        ImportPaneFixture.addSecondFolder(
            to: handle.fakeImport,
            candidate: Self.secondFolder
        )
        try await HarnessWindow.open(handle: handle) {
            ImportListFixture.window
        } _: { run in
            run.target.uiStore.navigateToImport()
            try await run.settled()
            let table = try ImportListFixture.table(in: run)
            try await run.withKeyFocus {
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the release's editor to show") {
                    try run.element(named: "Save", as: .button) != nil
                }
                let save = try #require(
                    try run.element(named: "Save", as: .button)
                )
                run.app.line.hold(read: lastRead)
                let overLeaving = try await run.overBudget(
                    .importPane(.leaveAnImportedFolderForOneBeingRead),
                    settling: "the second folder's reads to start",
                    until: {
                        run.calls("importCandidateLeftOut.setId").last
                            == ImportPaneFixture.secondKey.base64EncodedString()
                    }
                ) {
                    try HostedInput.click(row: 1, in: table)
                }
                #expect(
                    try run.element(named: "Save", as: .button)?.enabled
                        == false
                )
                let overPress = try await run.overBudget(
                    .importPane(.pressPreviousFoldersControls)
                ) {
                    try HostedInput.click(save, in: run.window)
                }
                #expect(run.calls("saveReleaseEdit").isEmpty)

                let overShowing = try await run.overBudget(
                    .importPane(.showTheFolderAfterAnImportedOne)
                ) {
                    #expect(run.app.line.handOn(read: lastRead))
                }
                #expect(
                    try ImportPaneLookupTests.field(
                        "Album title",
                        shows: "Second Album",
                        in: run
                    )
                )
                let over = overLeaving + overPress + overShowing
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Reveal in Finder shows each folder the release is read from")
    func theFolderButtonShowsEachFolderCoreLists() async throws {
        let folders = ["disc-1", "disc-2"]
            .map {
                BridgeReleasePart(
                    folderPath: Data("/Music/Downloads/\($0)".utf8),
                    name: $0
                )
            }
        var reads = MappingFixtures.reads(
            mapping: nil,
            candidateKey: ImportPaneFixture.key,
            folderName: ImportPaneFixture.title
        )
        reads.head.partCount = UInt64(folders.count)
        reads.head.candidate.parts = folders
        try await ImportPaneFixture.open(
            candidate: FakeImportCandidates.Candidate(reads)
        ) { run in
            let reveal = try run.control("Reveal in Finder")
            let over = try await run.overBudget(.importPane(.revealFolders)) {
                try HostedInput.click(reveal, in: run.window)
            }
            #expect(run.panels.revealed == folders.map(\.folderPath))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A screen reader reads the pane's controls in the order shown")
    func theFolderPaneNamesItsControlsInOrder() async throws {
        try await ImportPaneFixture.open { run in
            let controls = try ImportPaneFixture.paneControls(in: run)
            // The release's fields follow these.
            #expect(
                controls.starts(with: [
                    "AXButton: Found",
                    "AXButton: Reveal in Finder",
                    "AXButton: Automatic",
                    "AXButton: Search",
                    "AXPopUpButton: Metadata",
                    "AXButton: Import",
                    "AXButton: Change cover",
                    "AXTextField: Album title",
                    "AXButton: Album artist",
                    "AXTextField: Album year",
                ])
            )
        }
    }
}

extension ImportPaneFolderTests {
    // MARK: - Folders

    private nonisolated static let picture = BridgeMappingImage(
        fileId: "cover.jpg",
        name: "cover.jpg",
        file: BridgeFileVersion(
            path: Data("/imports/\(ImportPaneFixture.title)/cover.jpg".utf8),
            size: 1,
            modifiedAtNs: 1
        )
    )

    /// The fixture's folder with one picture, read from two folders that
    /// *Keep as separate releases* reads apart.
    private static var combinedWithPicture: FakeImportCandidates.Candidate {
        var candidate = withPicture
        candidate.head.partCount = 2
        candidate.head.candidate.parts = ["disc-1", "disc-2"]
            .map {
                BridgeReleasePart(
                    folderPath: Data("/Music/Downloads/\($0)".utf8),
                    name: $0
                )
            }
        candidate.head.live.offers = [
            .fixture(.separate, count: 1, enabled: true)
        ]
        return candidate
    }

    /// Drags the folder's picture onto `cover` and lets it go there.
    private static func dragPicture(
        onto cover: AccessibilityTree.Node,
        in run: HarnessWindow
    ) throws {
        let drag = try FakeDrag(
            payload: picture.fileId,
            type: .string,
            operations: [.copy, .generic],
            at: HostedInput.point(of: cover, in: run.window, xOffset: 0)
        )
        try drag.hold(in: run.window)
        _ = try drag.letGo(in: run.window)
    }

    private static let twoTracks = [
        MappingFixtures.pairedRow(1), MappingFixtures.pairedRow(2),
    ]

    /// The picture as a cover names it.
    private nonisolated static var pictureSource: BridgeCoverImageSource {
        .local(file: picture.file)
    }

    /// The fixture's folder with one picture.
    private static var withPicture: FakeImportCandidates.Candidate {
        ImportPaneFixture.candidate(runs: twoTracks, images: [picture])
    }

    /// The second folder, with its own album title and track.
    private static var secondFolder: FakeImportCandidates.Candidate {
        var edit = MappingFixtures.albumEdit
        edit.albumTitle = "Second Album"
        let row = MappingFixtures.audioRow(
            1,
            track: MappingFixtures.trackEdit(
                0,
                title: "Second Track",
                file: .standalone(fileId: "1.flac")
            ),
            lengthMs: 201_000
        )
        return FakeImportCandidates.Candidate(
            MappingFixtures.reads(
                mapping: PreviewMappingTable(
                    images: [],
                    trackSides: [MappingFixtures.flatSide([row])],
                    files: [],
                    untitledTrackCount: 0
                ),
                edit: edit,
                candidateKey: ImportPaneFixture.secondKey,
                folderName: ImportPaneFixture.secondTitle
            )
        )
    }

    /// The words of each track's title field, from the top.
    private static func titles(in run: HarnessWindow) throws -> [String] {
        try run.elements(of: .textField)
            .filter { run.names($0).contains("Title") }
            .compactMap(\.valueWords)
    }
}
