import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The pane of a folder that failed validation: its files play and open. Spec
/// §3.2.
@MainActor
@Suite("A skipped folder's pane")
struct ImportPaneSkippedFolderTests {
    @Test("A folder's file plays, and its document and picture open")
    func aFolderFilePlaysAndItsDocumentsAndPicturesOpen() async throws {
        // The main window draws the document viewer and the lightbox.
        try await Self.openInMainWindow { run in
            try await run.withKeyFocus {
                try await Self.play(in: run)

                let document = try run.control("notes.log")
                let opened = try await run.overBudget(
                    .importPane(.openFolderDocument)
                ) {
                    try HostedInput.click(document, in: run.window)
                }
                _ = try await run.layerElement("Rip log")
                #expect(
                    run.calls("import.readCandidateDocument") == [
                        "\(Self.encodedKey), notes.log"
                    ]
                )
                #expect(opened.isEmpty, "\(opened.joined(separator: "\n"))")
                run.target.uiStore.dismissDocument()
                try await run.settled()

                let picture = try run.control("back.jpg")
                let shown = try await run.overBudget(
                    .importPane(.openFolderPicture),
                    settling: "the lightbox to show the picture",
                    until: { Self.showsZoomedPicture(run) }
                ) {
                    try HostedInput.click(picture, in: run.window)
                }
                #expect(
                    run.calls("folderImages.setRequest") == [
                        "\(Self.encodedKey), \(String(describing: Optional("back.jpg")))"
                    ]
                )
                #expect(shown.isEmpty, "\(shown.joined(separator: "\n"))")
                run.target.uiStore.closeLightbox()
            }
        }
    }

    @Test("A file's button plays it, and stops it while it plays")
    func playsAndStopsAFolderFile() async throws {
        try await Self.open { run in
            try await run.withKeyFocus {
                try await Self.play(in: run)
                // The player holds the file, so the folder's next read shows
                // it playing.
                run.app.handle.fakeImport.deliverInvalidFiles(
                    Self.files(previewing: true),
                    for: Self.folder.candidateKey
                )
                try await run.settled("the file to show Stop") {
                    (try? run.control("Stop")) != nil
                }
                let stops = run.calls("previewStop").count
                let stop = try run.control("Stop")
                let over = try await run.overBudget(
                    .importPane(.stopFolderFile),
                    settling: "the player to be stopped",
                    until: { run.calls("previewStop").count > stops }
                ) {
                    try HostedInput.click(stop, in: run.window)
                }
                #expect(run.calls("previewStop").count == stops + 1)
                #expect(run.calls("previewPlay").count == 1)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A screen reader reads the skipped pane's controls in order")
    func theSkippedPaneNamesItsControlsInOrder() async throws {
        try await Self.open(takesKey: false) { run in
            let controls = try ImportPaneFixture.paneControls(in: run)
            #expect(
                controls == [
                    "AXButton: Skipped",
                    "AXButton: Reveal in Finder",
                    "AXButton: back.jpg",
                    "AXButton: Play",
                    "AXButton: notes.log",
                ]
            )
        }
    }

    // MARK: - The folder

    private static let folder = ImportListFixture.invalidCandidate("Folder 01")

    private static var encodedKey: String {
        folder.candidateKey.base64EncodedString()
    }

    private nonisolated static let audio = BridgePreviewTarget(
        path: Data("/imports/Folder 01/loose.flac".utf8),
        name: "loose.flac",
        startSample: 0,
        endSample: nil
    )

    /// The folder's files: one that plays, and a document.
    private nonisolated static func files(
        previewing: Bool
    ) -> BridgeInvalidCandidateFiles {
        BridgeInvalidCandidateFiles(files: [
            BridgeMappingFile(
                fileId: "loose.flac",
                name: "loose.flac",
                size: 4_000,
                audition: BridgeFileAudition(
                    target: audio,
                    previewing: previewing
                ),
                role: .audio
            ),
            BridgeMappingFile(
                fileId: "notes.log",
                name: "notes.log",
                size: 4_000,
                audition: nil,
                role: .document
            ),
        ])
    }

    private nonisolated static let picture = BridgeMappingImage(
        fileId: "back.jpg",
        name: "back.jpg",
        file: BridgeFileVersion(
            path: Data("/imports/Folder 01/back.jpg".utf8),
            size: 1,
            modifiedAtNs: 1
        )
    )

    /// Opens the import window on the Skipped tab with the folder's row
    /// selected, and runs `body` once its pane shows the folder.
    private static func open(
        takesKey: Bool = true,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ImportListFixture.open(
            takesKey: takesKey,
            answers: ImportListFixture.skipped([folder]),
            pictureBytes: pictureBytes,
            prepare: prepare
        ) { run in
            try await selectFolder(in: run)
            try await body(run)
        }
    }

    /// The same in the main window.
    private static func openInMainWindow(
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: ImportListFixture.handle(
                answers: ImportListFixture.skipped([folder]),
                pictureBytes: pictureBytes,
                prepare: prepare
            ),
            minimumCardRows: 0
        ) { run in
            run.target.uiStore.navigateToImport()
            try await run.settled()
            try await selectFolder(in: run)
            try await body(run)
        }
    }

    private static var pictureBytes: Data {
        BoardArtwork.gradient(named: "Skipped folder back")
    }

    private static func prepare(_ fake: FakeImport) {
        let key = folder.candidateKey
        fake.invalidCandidates.change { $0 = [key: folder] }
        fake.invalidImages.change { $0 = [key: .init(images: [picture])] }
        fake.invalidFiles.change { $0 = [key: files(previewing: false)] }
        fake.folderImages.change {
            $0 = { _ in
                BridgeFolderImages(
                    images: [picture],
                    focus: .init(image: picture, neighbors: nil)
                )
            }
        }
        fake.documents.change { $0 = ["notes.log": "Rip log"] }
        fake.list.selectionSummary.change {
            $0 = { keys in
                .init(
                    count: UInt64(keys.count),
                    single: keys.first.map { .invalidCandidate(key: $0) },
                    offers: []
                )
            }
        }
    }

    private static func selectFolder(in run: HarnessWindow) async throws {
        try run.press("Skipped, 1", as: .tab)
        try await run.settled("the skipped row to arrive") {
            run.handle.fakeImport.list.countRequests.all.last?.view.tab
                == .skipped
        }
        try await run.withKeyFocusIfWindowTakesKey {
            try HostedInput.click(
                row: 0,
                in: ImportListFixture.table(in: run)
            )
            try await run.settled("the folder's files to be read") {
                run.calls("invalidCandidateFiles.setId").last == encodedKey
            }
        }
    }

    /// Whether a layer over the window zooms a picture, which it does once
    /// the picture is decoded.
    private static func showsZoomedPicture(_ run: HarnessWindow) -> Bool {
        (run.window.childWindows ?? [])
            .compactMap(\.contentView)
            .flatMap { SnapshotTestSupport.descendants(of: $0) }
            .contains { $0 is ZoomScrollView }
    }

    /// Clicks the audio file's Play and checks that the player takes it.
    private static func play(in run: HarnessWindow) async throws {
        let button = try run.control("Play")
        let over = try await run.overBudget(
            .importPane(.playFolderFile),
            settling: "the player to take the file"
        ) {
            !run.calls("previewPlay").isEmpty
        } _: {
            try HostedInput.click(button, in: run.window)
        }
        #expect(run.calls("previewPlay") == ["\(audio)"])
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }
}
