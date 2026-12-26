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

    nonisolated static let picture = BridgeMappingImage(
        fileId: "cover.jpg",
        name: "cover.jpg",
        file: BridgeFileVersion(
            path: Data("/imports/\(ImportPaneFixture.title)/cover.jpg".utf8),
            size: 1,
            modifiedAtNs: 1
        )
    )

    private static let twoTracks = [
        MappingFixtures.pairedRow(1), MappingFixtures.pairedRow(2),
    ]

    /// The picture as a cover names it.
    private nonisolated static var pictureSource: BridgeCoverImageSource {
        .local(file: picture.file)
    }

    /// The fixture's folder with one picture.
    static var withPicture: FakeImportCandidates.Candidate {
        ImportPaneFixture.candidate(runs: twoTracks, images: [picture])
    }

    /// The second folder, with its own album title and track.
    static var secondFolder: FakeImportCandidates.Candidate {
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
