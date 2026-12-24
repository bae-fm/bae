import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person picks a storage action from a release's row menu, or pauses or
/// resumes uploads in the footer. Spec §4.2: a release offers each action its
/// place allows, Unpin and Move to cloud ask first, and the upload queue offers
/// Resume only while the person paused it.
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

    @Test("Pause in the footer pauses uploads")
    func pausesUploads() async throws {
        try await StorageManagerFixture.open(
            uploadQueue: BridgeUploadQueueRun(wait: nil, paused: false)
        ) { run, _ in
            try await run.settled("the footer to show the upload queue") {
                try run.element(named: "Pause uploads", as: .button) != nil
            }
            let over = try await run.overBudget(
                .storageManager(.pauseUploads),
                settling: "the footer to take the paused queue",
                until: { !run.calls("setSyncPaused").isEmpty }
            ) {
                try run.pressElement { $0 == "Pause uploads" }
                try await run.settled("the pause to reach core") {
                    !run.calls("setSyncPaused").isEmpty
                }
                run.app.handle.fakeTransfers.deliverStorageUploadQueue(
                    BridgeUploadQueueRun(wait: .paused, paused: true)
                )
            }
            #expect(run.calls("setSyncPaused") == ["true"])
            #expect(try run.texts().contains { $0.text == "Paused" })
            #expect(
                try run.element(named: "Resume uploads", as: .button) != nil
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Resume in the footer resumes uploads the person paused")
    func resumesUploads() async throws {
        try await StorageManagerFixture.open(
            uploadQueue: BridgeUploadQueueRun(wait: .paused, paused: true)
        ) { run, _ in
            try await run.settled("the footer to show the upload queue") {
                try run.element(named: "Resume uploads", as: .button) != nil
            }
            let over = try await run.overBudget(
                .storageManager(.resumeUploads),
                settling: "the footer to take the resumed queue",
                until: { !run.calls("setSyncPaused").isEmpty }
            ) {
                try run.pressElement { $0 == "Resume uploads" }
                try await run.settled("the resume to reach core") {
                    !run.calls("setSyncPaused").isEmpty
                }
                run.app.handle.fakeTransfers.deliverStorageUploadQueue(
                    BridgeUploadQueueRun(wait: nil, paused: false)
                )
            }
            #expect(run.calls("setSyncPaused") == ["false"])
            #expect(try !run.texts().contains { $0.text == "Paused" })
            #expect(
                try run.element(named: "Pause uploads", as: .button) != nil
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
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
                try Self.rightClick(row: 4, run, table)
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
        try rightClick(row: row, run, table)
        try await run.settled("the row's menu to open") {
            OpenMenu.lines() != nil
        }
    }

    private static func rightClick(
        row: Int,
        _ run: HarnessWindow,
        _ table: StorageTable
    ) throws {
        let rect = table.rect(ofRow: row)
        let spot = table.convert(NSPoint(x: rect.midX, y: rect.midY), to: nil)
        try run.rightClick(
            at: CGPoint(x: spot.x, y: run.window.frame.height - spot.y)
        )
    }
}
