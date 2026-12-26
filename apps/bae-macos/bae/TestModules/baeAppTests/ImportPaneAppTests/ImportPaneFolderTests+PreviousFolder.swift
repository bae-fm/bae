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

/// What the pane takes of the folder it still shows while the newly selected
/// one's reads are out. Spec §3.2.
extension ImportPaneFolderTests {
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
                let overLeaving = try await Self.leaveForAFolderBeingRead(
                    off: off,
                    holding: summary,
                    in: run
                )
                let overPress = try await Self.pressPreviousFoldersControls(
                    separate: separate,
                    in: run
                )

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
                try Self.expect(controls, enabled: true, in: run)
                let over = overLeaving + overPress + overShowing
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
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

    /// Selects the second folder while `summary` and its last read are held,
    /// and answers the views over their budgets.
    private static func leaveForAFolderBeingRead(
        off: [(String, HarnessWindow.Role)],
        holding summary: String,
        in run: HarnessWindow
    ) async throws -> [String] {
        let overLeaving = try await run.overBudget(
            .importPane(.leaveForAFolderBeingRead)
        ) {
            try HostedInput.click(
                row: 1,
                in: ImportListFixture.table(in: run)
            )
        }
        // The controls turn off by themselves: the views around them draw
        // nothing new. Read before the accessibility tree, whose reads run
        // bodies.
        let ran = ["MacImportFolder", "MacReleaseEditor"]
            .filter { (run.viewWork.work(of: $0)?.instances ?? 0) > 0 }
        #expect(ran == [], "\(ran) ran their body")
        // Before core says what the selection is now.
        try expect(off, enabled: false, in: run)
        let secondFolderRead: @MainActor @Sendable () -> Bool = {
            run.calls("importCandidateLeftOut.setId").last
                == ImportPaneFixture.secondKey.base64EncodedString()
        }
        let overReading = try await run.overBudget(
            .importPane(.readTheSelectedFolder),
            settling: "the second folder's reads to start",
            until: secondFolderRead
        ) {
            #expect(run.app.line.handOn(read: summary))
        }
        try expect(off, enabled: false, in: run)
        return overLeaving + overReading
    }

    /// Presses the first folder's controls, none of which may send a call.
    private static func pressPreviousFoldersControls(
        separate: String,
        in run: HarnessWindow
    ) async throws -> [String] {
        let start = try #require(
            try run.element(named: "Import", as: .button)
        )
        let keepSeparate = try #require(
            try run.element(named: separate, as: .button)
        )
        let cover = try #require(
            try run.element(named: "Change cover", as: .button)
        )
        let over = try await run.overBudget(
            .importPane(.pressPreviousFoldersControls)
        ) {
            try HostedInput.click(start, in: run.window)
            try HostedInput.click(keepSeparate, in: run.window)
            try dragPicture(onto: cover, in: run)
        }
        #expect(run.calls("import.startImport").isEmpty)
        #expect(run.calls("importList.separateSelection").isEmpty)
        #expect(run.calls("import.setCandidateCover").isEmpty)
        return over
    }

    private static func expect(
        _ controls: [(String, HarnessWindow.Role)],
        enabled: Bool,
        in run: HarnessWindow
    ) throws {
        for (name, role) in controls {
            #expect(
                try run.element(named: name, as: role)?.enabled == enabled,
                "\(name)"
            )
        }
    }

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
}
