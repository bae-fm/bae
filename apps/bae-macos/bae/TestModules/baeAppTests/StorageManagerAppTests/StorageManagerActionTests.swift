import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import MacComponents
@testable import MacServices
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeStorageTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person picks a storage action from a release's row menu, or pauses or
/// resumes uploads in the footer. Spec §4.2: a release offers each action its
/// place allows, and Unpin and Move to cloud ask first.
@MainActor
@Suite("Storage actions in the Storage manager", .serialized)
struct StorageManagerActionTests {
    @Test("Move to cloud in a row's menu asks before it moves the release")
    func asksBeforeMovingToCloud() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.openMenu(ofRow: 0, run, table)
                let over = try await run.overBudget(
                    .storageManager(.askToMoveToCloud),
                    settling: "the question to show",
                    until: { run.questionPanel != nil }
                ) {
                    try await run.chooseInMenu("Move to cloud")
                }
                #expect(run.calls("uploadReleases").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Move to cloud on the question moves the release")
    func movesToCloud() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.openMenu(ofRow: 0, run, table)
                try await run.chooseInMenu("Move to cloud")
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let panel = try #require(run.questionPanel)
                let move = try run.button("Move to cloud", of: panel)
                let over = try await run.overBudget(
                    .storageManager(.confirmMoveToCloud),
                    settling: "the move to start",
                    until: {
                        run.questionPanel == nil
                            && !run.calls("uploadReleases").isEmpty
                    }
                ) {
                    HostedInput.press(move)
                }
                #expect(run.calls("uploadReleases") == ["[\"rel-row-1\"]"])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Pin in a row's menu queues the release's files to download")
    func pinsRelease() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.openMenu(ofRow: 1, run, table)
                let over = try await run.overBudget(
                    .storageManager(.pinRelease),
                    settling: "the pin to queue",
                    until: { !run.calls("queuePinReleases").isEmpty }
                ) {
                    try await run.chooseInMenu("Pin")
                }
                #expect(run.calls("queuePinReleases") == ["[\"rel-row-2\"]"])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Unpin in a row's menu asks before it removes the release's files")
    func asksBeforeUnpinning() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.openMenu(ofRow: 2, run, table)
                let over = try await run.overBudget(
                    .storageManager(.askToUnpin),
                    settling: "the question to show",
                    until: { run.questionPanel != nil }
                ) {
                    try await run.chooseInMenu("Unpin")
                }
                let panel = try #require(run.questionPanel)
                #expect(
                    try run.layerWords(in: panel).contains("Unpin Album 03?")
                )
                #expect(run.calls("unpinReleases").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Unpin on the question unpins the release")
    func unpinsRelease() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.openMenu(ofRow: 2, run, table)
                try await run.chooseInMenu("Unpin")
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let panel = try #require(run.questionPanel)
                let unpin = try run.button("Unpin", of: panel)
                let over = try await run.overBudget(
                    .storageManager(.confirmUnpin),
                    settling: "the release to unpin",
                    until: {
                        run.questionPanel == nil
                            && !run.calls("unpinReleases").isEmpty
                    }
                ) {
                    HostedInput.press(unpin)
                }
                #expect(run.calls("unpinReleases") == ["[\"rel-row-3\"]"])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Unpin on several selected releases asks, then unpins them all")
    func unpinsSeveralReleases() async throws {
        let rows =
            StorageManagerFixture.rows + [StorageManagerFixture.secondPinned]
        try await StorageManagerFixture.open(rows: rows) { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 2, in: table)
                try HostedInput.click(row: 4, in: table, modifiers: .command)
                try await run.settled("both pinned releases to be selected") {
                    table.selectedRowIndexes == [2, 4]
                }
                try await Self.openMenu(ofRow: 4, run, table)
                let overAsking = try await run.overBudget(
                    .storageManager(.askToUnpin),
                    settling: "the question to show",
                    until: { run.questionPanel != nil }
                ) {
                    try await run.chooseInMenu("Unpin")
                }
                let panel = try #require(run.questionPanel)
                #expect(
                    try run.layerWords(in: panel).contains("Unpin 2 releases?")
                )
                #expect(run.calls("unpinReleases").isEmpty)
                #expect(
                    overAsking.isEmpty,
                    "\(overAsking.joined(separator: "\n"))"
                )

                let unpin = try run.button("Unpin", of: panel)
                let overUnpinning = try await run.overBudget(
                    .storageManager(.confirmUnpin),
                    settling: "the releases to unpin",
                    until: {
                        run.questionPanel == nil
                            && !run.calls("unpinReleases").isEmpty
                    }
                ) {
                    HostedInput.press(unpin)
                }
                #expect(
                    run.calls("unpinReleases")
                        == ["[\"rel-row-3\", \"rel-row-5\"]"]
                )
                #expect(
                    overUnpinning.isEmpty,
                    "\(overUnpinning.joined(separator: "\n"))"
                )
            }
        }
    }

    @Test("A right click before core answers keeps the selection")
    func anEarlyRightClickKeepsTheSelection() async throws {
        let rows =
            StorageManagerFixture.rows + [StorageManagerFixture.secondPinned]
        try await StorageManagerFixture.open(rows: rows) { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 2, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [2]
                }
                try HostedInput.click(row: 4, in: table, modifiers: .command)
                try run.rightClick(row: 4, in: table)
                #expect(table.selectedRowIndexes == [2, 4])
                #expect(OpenMenu.titles() == ["Inspect", "Reading…"])

                try await run.settled("the menu to offer the actions") {
                    OpenMenu.line("Unpin") != nil
                }
                #expect(table.selectedRowIndexes == [2, 4])
                #expect(OpenMenu.line("Reading…") == nil)
                try await run.chooseInMenu("Unpin")
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let panel = try #require(run.questionPanel)
                #expect(
                    try run.layerWords(in: panel).contains("Unpin 2 releases?")
                )
            }
        }
    }

    /// Right-clicks `row`, which opens bae's menu for the release.
    private static func openMenu(
        ofRow row: Int,
        _ run: HarnessWindow,
        _ table: StorageTable
    ) async throws {
        try run.rightClick(row: row, in: table)
        try await run.settled("the row's menu to open") {
            OpenMenu.lines() != nil
        }
    }
}

/// The alerts, questions and panels of the row menu's actions, and the
/// actions on several releases.
extension StorageManagerActionTests {
    /// What the alert says when core ran a confirmed action on no release.
    private static let nothingChanged =
        "Nothing changed. This action no longer applies to what you chose."

    @Test("An action that core refuses opens an alert over the window")
    func errorReportedToThisWindowOpensItsAlertHere() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                run.handle.fakeTransfers.pinError.change {
                    $0 = BridgeError.Diagnostic(
                        category: .config,
                        detail: "Test pin refusal"
                    )
                }
                try await Self.openMenu(ofRow: 1, run, table)
                let over = try await run.overBudget(
                    .storageManager(.refusePin),
                    settling: "the alert to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try await run.chooseInMenu("Pin")
                }
                let alert = try #require(run.window.attachedSheet)
                let words = try run.alertWords(in: alert)
                #expect(
                    words.contains { $0.contains("Test pin refusal") },
                    "\(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Unpin that runs on no release says so")
    func anUnpinThatRanOnNoReleaseSaysSo() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                run.handle.fakeTransfers.storageActionsRunOnNothing.change {
                    $0 = true
                }
                try await Self.openMenu(ofRow: 2, run, table)
                try await run.chooseInMenu("Unpin")
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let panel = try #require(run.questionPanel)
                let unpin = try run.button("Unpin", of: panel)
                let over = try await run.overBudget(
                    .storageManager(.refuseUnpin),
                    settling: "the alert to show",
                    until: {
                        // The question's sheet gives way to the alert's.
                        run.window.attachedSheet.map { $0 !== panel } == true
                    }
                ) {
                    HostedInput.press(unpin)
                }
                let alert = try #require(run.window.attachedSheet)
                let words = try run.alertWords(in: alert)
                #expect(words.contains(Self.nothingChanged), "\(words)")
                #expect(run.calls("unpinReleases") == ["[\"rel-row-3\"]"])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Move to cloud that runs on no release says so")
    func aMoveToCloudThatRanOnNoReleaseSaysSo() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                run.handle.fakeTransfers.storageActionsRunOnNothing.change {
                    $0 = true
                }
                try await Self.openMenu(ofRow: 0, run, table)
                try await run.chooseInMenu("Move to cloud")
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let panel = try #require(run.questionPanel)
                let move = try run.button("Move to cloud", of: panel)
                let over = try await run.overBudget(
                    .storageManager(.refuseMoveToCloud),
                    settling: "the alert to show",
                    until: {
                        run.window.attachedSheet.map { $0 !== panel } == true
                    }
                ) {
                    HostedInput.press(move)
                }
                let alert = try #require(run.window.attachedSheet)
                let words = try run.alertWords(in: alert)
                #expect(words.contains(Self.nothingChanged), "\(words)")
                #expect(run.calls("uploadReleases") == ["[\"rel-row-1\"]"])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Move to This Mac that runs on no release says so")
    func aMoveToThisDeviceThatRanOnNoReleaseSaysSo() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                run.handle.fakeTransfers.storageActionsRunOnNothing.change {
                    $0 = true
                }
                let folder = try Self.folder(run)
                run.panels.answer = .choose(folder)
                try await Self.openMenu(ofRow: 2, run, table)
                let over = try await run.overBudget(
                    .storageManager(.refuseMoveToThisMac),
                    settling: "the alert to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try await run.chooseInMenu("Move to This Mac…")
                }
                let alert = try #require(run.window.attachedSheet)
                let words = try run.alertWords(in: alert)
                #expect(words.contains(Self.nothingChanged), "\(words)")
                #expect(
                    run.calls("moveReleasesToThisDevice") == [
                        "[\"rel-row-3\"], \(folder.path)"
                    ]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Cancel on the Move to cloud question moves nothing")
    func cancelledMoveToCloudMovesNothing() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.openMenu(ofRow: 0, run, table)
                try await run.chooseInMenu("Move to cloud")
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let panel = try #require(run.questionPanel)
                let cancel = try run.button("Cancel", of: panel)
                let over = try await run.overBudget(
                    .storageManager(.cancelMoveToCloud),
                    settling: "the question to close",
                    until: { run.questionPanel == nil }
                ) {
                    HostedInput.press(cancel)
                }
                #expect(run.calls("uploadReleases").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Move to cloud on releases core refuses one of shows why")
    func refusedReleaseOfABatchShowsItsReason() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                let refusal = "Another device has a file of the release"
                run.handle.fakeTransfers.uploadRefusals.change {
                    $0 = [
                        BridgeRefusedUpload(
                            releaseId: StorageManagerFixture.local.id,
                            albumTitle: "Album 01",
                            error: .Diagnostic(
                                category: .config,
                                detail: refusal
                            )
                        ),
                        BridgeRefusedUpload(
                            releaseId: StorageManagerFixture.biggest.id,
                            albumTitle: "Album 04",
                            error: .Diagnostic(
                                category: .database,
                                detail: "The release has no files"
                            )
                        ),
                    ]
                }
                try await Self.select(rows: [0, 3], run, table)
                try await Self.openMenu(ofRow: 3, run, table)
                try await run.chooseInMenu("Move to cloud")
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let panel = try #require(run.questionPanel)
                let move = try run.button("Move to cloud", of: panel)
                let over = try await run.overBudget(
                    .storageManager(.refuseMoveToCloud),
                    settling: "the refusal to show",
                    until: {
                        // The question's sheet gives way to the refusal's.
                        run.window.attachedSheet.map { $0 !== panel } == true
                    }
                ) {
                    HostedInput.press(move)
                }
                #expect(
                    run.calls("uploadReleases")
                        == ["[\"rel-row-1\", \"rel-row-4\"]"]
                )
                let alert = try #require(run.window.attachedSheet)
                let words = try run.alertWords(in: alert)
                let shown = """
                    Album 01: Something went wrong with your settings.
                    Album 04: Something went wrong reading your library.

                    \(refusal)
                    """
                #expect(words.contains(shown), "\(words)")
                #expect(!words.contains { $0.contains("rel-row") }, "\(words)")
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Pin on several selected releases queues them in one call")
    func pinsTheSelectionInOneCall() async throws {
        let rows =
            StorageManagerFixture.rows + [StorageManagerFixture.secondCloud]
        try await StorageManagerFixture.open(rows: rows) { run, table in
            try await run.withKeyFocus {
                try await Self.select(rows: [1, 4], run, table)
                try await Self.openMenu(ofRow: 4, run, table)
                let over = try await run.overBudget(
                    .storageManager(.pinRelease),
                    settling: "the pins to queue",
                    until: { !run.calls("queuePinReleases").isEmpty }
                ) {
                    try await run.chooseInMenu("Pin")
                }
                #expect(
                    run.calls("queuePinReleases")
                        == ["[\"rel-row-2\", \"rel-row-6\"]"]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Cancel in the menu of moving releases cancels each move")
    func cancelsEachReleasesTransition() async throws {
        let rows = [
            StorageManagerFixture.pinning, StorageManagerFixture.uploading,
        ]
        try await StorageManagerFixture.open(rows: rows) { run, table in
            try await run.withKeyFocus {
                try await Self.select(rows: [0, 1], run, table)
                try await Self.openMenu(ofRow: 1, run, table)
                let over = try await run.overBudget(
                    .storageManager(.cancelTransitions),
                    settling: "both moves to be cancelled",
                    until: { run.calls("cancelReleaseTransition").count == 2 }
                ) {
                    try await run.chooseInMenu("Cancel")
                }
                #expect(
                    run.calls("cancelReleaseTransition")
                        == ["rel-row-7", "rel-row-8"]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Move to This Mac on several releases asks for one folder")
    func moveToThisMacAsksForOneFolder() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.select(rows: [1, 2], run, table)
                try await Self.openMenu(ofRow: 2, run, table)
                let overCancelling = try await run.overBudget(
                    .storageManager(.moveToThisMac),
                    settling: "the folder panel to answer",
                    until: { run.panels.shown != nil }
                ) {
                    try await run.chooseInMenu("Move to This Mac…")
                }
                #expect(run.panels.shown?.prompt == "Move here")
                #expect(run.calls("moveReleasesToThisDevice").isEmpty)
                #expect(
                    overCancelling.isEmpty,
                    "\(overCancelling.joined(separator: "\n"))"
                )

                let folder = try Self.folder(run)
                run.panels.answer = .choose(folder)
                try await Self.openMenu(ofRow: 2, run, table)
                let overMoving = try await run.overBudget(
                    .storageManager(.moveToThisMac),
                    settling: "the move to start",
                    until: { !run.calls("moveReleasesToThisDevice").isEmpty }
                ) {
                    try await run.chooseInMenu("Move to This Mac…")
                }
                #expect(
                    run.calls("moveReleasesToThisDevice") == [
                        "[\"rel-row-2\", \"rel-row-3\"], \(folder.path)"
                    ]
                )
                #expect(
                    overMoving.isEmpty,
                    "\(overMoving.joined(separator: "\n"))"
                )
            }
        }
    }

    @Test("Cancel in the folder panel of an export queues no export")
    func cancelledFolderPanelSendsNoCall() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.openMenu(ofRow: 0, run, table)
                let over = try await run.overBudget(
                    .storageManager(.exportReleases),
                    settling: "the folder panel to answer",
                    until: { run.panels.shown != nil }
                ) {
                    try await run.chooseInMenu("Export…")
                }
                #expect(run.panels.shown?.prompt == "Export here")
                #expect(run.calls("enqueueExport").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A second export's folder panel opens in the first one's folder")
    func secondExportStartsInTheFirstOnesFolder() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                Self.keepExportFolder(run)
                let folder = try Self.folder(run)
                run.panels.answer = .choose(folder)
                try await Self.select(rows: [0, 1], run, table)
                try await Self.openMenu(ofRow: 1, run, table)
                try await run.chooseInMenu("Export…")
                try await run.settled("both exports to queue") {
                    run.calls("enqueueExport").count == 2
                }
                #expect(
                    run.calls("enqueueExport") == [
                        "rel-row-1, \(folder.path)",
                        "rel-row-2, \(folder.path)",
                    ]
                )

                run.panels.answer = .cancel
                try await Self.openMenu(ofRow: 2, run, table)
                let over = try await run.overBudget(
                    .storageManager(.exportReleases),
                    settling: "the folder panel to answer",
                    until: { run.panels.shown?.folder == folder.path }
                ) {
                    try await run.chooseInMenu("Export…")
                }
                #expect(run.calls("enqueueExport").count == 2)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Edit formats… in the save panel opens Settings at Save as")
    func editFormatsOpensSettingsAtSaveAs() async throws {
        var opened: [SettingsPage] = []
        try await StorageManagerFixture.open(
            openSettings: { opened.append($0) },
            { run, table in
                try await run.withKeyFocus {
                    run.panels.staysOpen = true
                    try await Self.openMenu(ofRow: 0, run, table)
                    try await run.chooseInMenu("Save as…")
                    try await run.settled("the save panel to open") {
                        run.panels.open != nil
                    }
                    let accessory = try #require(
                        run.panels.open?.panel.accessoryView
                    )
                    let formats = try #require(
                        SnapshotTestSupport.descendants(of: accessory)
                            .compactMap { $0 as? NSPopUpButton }
                            .first
                    )
                    let over = try await run.overBudget(
                        .storageManager(.editSaveFormats),
                        settling: "Settings to open",
                        until: { !opened.isEmpty }
                    ) {
                        formats.selectItem(withTitle: "Edit formats…")
                        formats.sendAction(formats.action, to: formats.target)
                    }
                    #expect(opened == [.saveAs])
                    #expect(run.panels.open != nil)
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

                    run.panels.answerOpen()
                    try await run.settled()
                    #expect(run.calls("enqueueReleaseSave").isEmpty)
                }
            }
        )
    }

    @Test("The Unpin question says what it asks and starts on Unpin")
    func alertHasItsNamesAndStartsOnUnpin() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.openMenu(ofRow: 2, run, table)
                try await run.chooseInMenu("Unpin")
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let panel = try #require(run.questionPanel)
                let words = try run.layerWords(in: panel)
                for name in [
                    "Unpin Album 03?", "Unpin", "Cancel",
                    "Do not show this again",
                ] {
                    #expect(words.contains(name), "\(name): \(words)")
                }
                let content = try #require(panel.contentView)
                let over = try await run.overBudget(
                    .storageManager(.confirmUnpin),
                    settling: "the release to unpin",
                    until: {
                        run.questionPanel == nil
                            && !run.calls("unpinReleases").isEmpty
                    }
                ) {
                    let pressed = try HostedInput.keyEquivalent(
                        .return,
                        in: content
                    )
                    #expect(pressed)
                }
                #expect(run.calls("unpinReleases") == ["[\"rel-row-3\"]"])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Selects `rows`: a click on the first and a Command-click on each other.
    private static func select(
        rows: [Int],
        _ run: HarnessWindow,
        _ table: StorageTable
    ) async throws {
        try #require(HostedInput.focus(table, in: run.window))
        for (place, row) in rows.enumerated() {
            try HostedInput.click(
                row: row,
                in: table,
                modifiers: place == 0 ? [] : .command
            )
            try await run.settled("row \(row) to be selected") {
                table.selectedRowIndexes
                    == IndexSet(rows.prefix(through: place))
            }
        }
    }

    /// A new folder the person can choose in a panel, removed once the window
    /// has closed.
    private static func folder(_ run: HarnessWindow) throws -> URL {
        let folder = FileManager.default.temporaryDirectory
            .resolvingSymlinksInPath()
            .appending(path: UUID().uuidString, directoryHint: .notDirectory)
        try FileManager.default.createDirectory(
            at: folder,
            withIntermediateDirectories: false
        )
        run.afterwards {
            do { try FileManager.default.removeItem(at: folder) }
            catch { Issue.record(error, "the chosen folder stayed") }
        }
        return folder
    }

    /// Puts the app's last export folder back once the window has closed.
    private static func keepExportFolder(_ run: HarnessWindow) {
        let key = OutputTarget.lastOutputFolderKey
        let kept = UserDefaults.standard.string(forKey: key)
        run.afterwards { UserDefaults.standard.set(kept, forKey: key) }
    }
}
