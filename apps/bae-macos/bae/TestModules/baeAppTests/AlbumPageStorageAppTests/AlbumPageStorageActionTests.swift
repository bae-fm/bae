import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person pins, unpins or moves a release from its Storage sheet, on the
/// album's page over a fake core. Each test checks the call the action makes
/// and what the sheet then shows, and each view's work against its budget.
///
/// Spec, §4.2, §4.3 and §4.4: the Storage sheet offers the release's storage
/// actions; Unpin and Move to cloud ask first, Pin queues a failed pin again,
/// and Move to This Mac asks for the folder the files go to.
@MainActor
@Suite("Storage actions from an album's page", .serialized)
struct AlbumPageStorageActionTests {
    private static let released = "[\"\(PageAlbum.releaseId)\"]"

    @Test("Pin queues the release's files to download to this Mac")
    func pinQueuesTheRelease() async throws {
        try await Self.open(
            band(.inStorage(pinned: false), actions: [.pin]),
            then: band(
                .inStorage(pinned: false),
                actions: [.pin],
                download: .queued,
                change: .pinning(step: .queued)
            )
        ) { run, sheet in
            let pin = try await run.layerControl(containing: "Pin", "Pin")
            let over = try await run.overBudget(
                .storageAction(.pinRelease),
                settling: "the pin to queue",
                until: { !run.calls("queuePinReleases").isEmpty }
            ) {
                try run.press(pin)
            }
            #expect(run.calls("queuePinReleases") == [Self.released])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            _ = try await run.layerControl(
                containing: "Cancel pinning",
                "Cancel pinning"
            )
            _ = sheet
        }
    }

    @Test("Cancel pinning ends the pin that waits to download")
    func cancelPinningEndsTheQueuedPin() async throws {
        try await Self.open(
            band(
                .inStorage(pinned: false),
                actions: [.pin],
                download: .queued,
                change: .pinning(step: .queued)
            ),
            then: band(.inStorage(pinned: false), actions: [.pin])
        ) { run, _ in
            let cancel = try await run.layerControl(
                containing: "Cancel pinning",
                "Cancel pinning"
            )
            let over = try await run.overBudget(
                .storageAction(.cancelPinning),
                settling: "the pin to end",
                until: { !run.calls("cancelDownload").isEmpty }
            ) {
                try run.press(cancel)
            }
            #expect(run.calls("cancelDownload") == [PageAlbum.releaseId])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Unpin asks before it removes the release's files from this Mac")
    func unpinAsksFirst() async throws {
        try await Self.open(
            band(.inStorage(pinned: true), actions: [.unpin])
        ) { run, sheet in
            let unpin = try await run.layerControl(
                named: "Unpin",
                "Unpin"
            )
            let over = try await run.overBudget(
                .storageAction(.askToUnpinRelease),
                settling: "the question to show",
                until: { sheet.attachedSheet != nil }
            ) {
                try run.press(unpin)
            }
            #expect(run.calls("unpinReleases").isEmpty)
            let question = try #require(sheet.attachedSheet)
            let words = try run.layerWords(in: question)
            #expect(
                words.contains { $0.hasPrefix("Unpin ") },
                "\(words)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Move to cloud asks before it moves the release")
    func moveToCloudAsksFirst() async throws {
        try await Self.open(
            band(.onOneDevice, actions: [.upload])
        ) { run, sheet in
            let move = try await run.layerControl(
                named: "Move to cloud",
                "Move to cloud"
            )
            let over = try await run.overBudget(
                .storageAction(.askToMoveReleaseToCloud),
                settling: "the question to show",
                until: { sheet.attachedSheet != nil }
            ) {
                try run.press(move)
            }
            #expect(run.calls("uploadReleases").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Cancel upload ends the release's failed move to the cloud")
    func cancelUploadInTheSheetEndsTheMove() async throws {
        var failed = band(.onOneDevice, actions: [])
        failed.moveFailure = BridgeMoveFailure(
            changed: "01 Harbor Lights.flac",
            detail: nil
        )
        try await Self.open(
            failed,
            then: band(.onOneDevice, actions: [.upload])
        ) { run, sheet in
            let words = try run.layerWords(in: sheet)
            #expect(words.contains("Could not move to the cloud"), "\(words)")
            #expect(!words.contains("Move to cloud"), "\(words)")
            let cancel = try await run.layerControl(
                containing: "Cancel upload",
                "Cancel upload"
            )
            let over = try await run.overBudget(
                .storageAction(.cancelFailedMove),
                settling: "the move to end",
                until: { !run.calls("cancelReleaseTransition").isEmpty }
            ) {
                try run.press(cancel)
            }
            #expect(
                run.calls("cancelReleaseTransition") == [PageAlbum.releaseId]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            _ = try await run.layerControl(
                named: "Move to cloud",
                "Move to cloud"
            )
        }
    }

    @Test("Unpin on the question unpins the release")
    func unpinOnTheQuestionUnpins() async throws {
        try await Self.open(
            band(.inStorage(pinned: true), actions: [.unpin]),
            then: band(.inStorage(pinned: false), actions: [.pin])
        ) { run, sheet in
            let unpin = try await run.layerControl(named: "Unpin", "Unpin")
            try run.press(unpin)
            let question = try await run.openSheet(over: sheet)
            let confirm = try run.button("Unpin", of: question)
            let over = try await run.overBudget(
                .storageAction(.confirmUnpinRelease),
                settling: "the release to unpin",
                until: {
                    sheet.attachedSheet == nil
                        && !run.calls("unpinReleases").isEmpty
                }
            ) {
                HostedInput.press(confirm)
            }
            #expect(run.calls("unpinReleases") == [Self.released])
            _ = try await run.layerControl(named: "Pin", "Pin")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Move to cloud on the question moves the release")
    func moveToCloudOnTheQuestionMoves() async throws {
        try await Self.open(
            band(.onOneDevice, actions: [.upload]),
            then: band(
                .inStorage(pinned: false),
                actions: [.pin, .moveToThisDevice]
            )
        ) { run, sheet in
            let move = try await run.layerControl(
                named: "Move to cloud",
                "Move to cloud"
            )
            try run.press(move)
            let question = try await run.openSheet(over: sheet)
            let confirm = try run.button("Move to cloud", of: question)
            let over = try await run.overBudget(
                .storageAction(.confirmMoveReleaseToCloud),
                settling: "the move to start",
                until: {
                    sheet.attachedSheet == nil
                        && !run.calls("uploadReleases").isEmpty
                }
            ) {
                HostedInput.press(confirm)
            }
            #expect(run.calls("uploadReleases") == [Self.released])
            _ = try await run.layerControl(named: "Pin", "Pin")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Move to This Mac asks for the folder to move the files into")
    func moveToThisMacAsksForAFolder() async throws {
        try await Self.open(
            band(.inStorage(pinned: false), actions: [.moveToThisDevice])
        ) { run, _ in
            let move = try await run.layerControl(
                named: "Move to This Mac…",
                "Move to This Mac…"
            )
            let over = try await run.overBudget(
                .storageAction(.askWhereToMoveToThisMac),
                settling: "the folder panel to show",
                until: { run.panels.shown != nil }
            ) {
                try run.press(move)
            }
            #expect(run.panels.shown?.prompt == "Move here")
            #expect(run.calls("moveReleasesToThisDevice").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

/// The sheet names an original that is missing or changed, and shows where it is.
extension AlbumPageStorageActionTests {
    @Test("Reveal in Finder shows where a changed original is")
    func revealsAChangedOriginal() async throws {
        try await Self.open(
            band(
                .onThisComputer(
                    unavailable: BridgeUnavailableOriginals(
                        problem: .changed,
                        fileName: "01 Harbor Lights.flac",
                        files: 1
                    )
                ),
                actions: []
            )
        ) { run, sheet in
            let place = Data("/Music/Low Tide Hours/01 Harbor Lights.flac".utf8)
            run.app.handle.fakeTransfers.setOriginalPlace(place)
            let words = try run.layerWords(in: sheet)
            for line in [
                "On this Mac", "01 Harbor Lights.flac has changed",
                "Put the original file back, or delete this release and import it again.",
            ] {
                #expect(words.contains(line), "\(line): \(words)")
            }
            let reveal = try await run.layerControl(
                named: "Reveal in Finder",
                "Reveal in Finder"
            )
            let over = try await run.overBudget(
                .storageAction(.revealOriginal),
                settling: "Finder to be asked",
                until: { !run.panels.revealed.isEmpty }
            ) {
                try run.press(reveal)
            }
            #expect(run.panels.revealed == [place])
            #expect(
                run.calls("originalPlace") == [
                    "\(PageAlbum.releaseId) 01 Harbor Lights.flac"
                ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The sheet names the computer that keeps the library")
    func theSheetNamesTheComputerThatKeepsTheLibrary() async throws {
        try await Self.open(
            band(.inStorage(pinned: false), actions: [.pin])
        ) { run, sheet in
            #expect(try run.layerWords(in: sheet).contains("In cloud"))

            run.app.handle.fakeSettings.deliverRecordedStorage(
                .test(storage: .ownComputer(computer: "Ana’s Mac"))
            )
            try await run.settled("the sheet to name the computer") {
                try run.layerWords(in: sheet).contains("On Ana’s Mac")
            }
            let words = try run.layerWords(in: sheet)
            #expect(!words.contains("In cloud"), "\(words)")
        }
    }
}

/// A pin that waits for an original or failed starts again from the sheet.
extension AlbumPageStorageActionTests {
    @Test("Retry asks again for a pin that waits for an original")
    func retryAsksAgainForAPinThatWaitsForAnOriginal() async throws {
        let original = BridgeAwaitedOriginal(
            fileName: "01 Harbor Lights.flac",
            problem: .missing,
            computer: "Studio Mac"
        )
        try await Self.open(
            band(
                .inStorage(pinned: false),
                actions: [.pin],
                download: .waiting(original: original),
                change: .waitingToPin(original: original)
            ),
            then: band(
                .inStorage(pinned: false),
                actions: [.pin],
                download: .queued,
                change: .pinning(step: .queued)
            )
        ) { run, sheet in
            let words = try run.layerWords(in: sheet)
            for line in [
                "Waiting to pin",
                "01 Harbor Lights.flac is missing on Studio Mac.",
            ] {
                #expect(words.contains(line), "\(line): \(words)")
            }
            // The notice alone shows the state, so no chip repeats it.
            #expect(!words.contains("Waiting"), "\(words)")
            let retry = try await run.layerControl(named: "Retry", "Retry")
            let over = try await run.overBudget(
                .storageAction(.retryWaitingPin),
                settling: "the pin to queue",
                until: { !run.calls("retryDownload").isEmpty }
            ) {
                try run.press(retry)
            }
            #expect(run.calls("retryDownload") == [PageAlbum.releaseId])
            let after = try run.layerWords(in: sheet)
            #expect(!after.contains("Waiting to pin"), "\(after)")
            #expect(after.contains("Queued to pin"), "\(after)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Pin on a release whose pin failed queues the pin again")
    func pinRetriesTheFailedPin() async throws {
        try await Self.open(
            band(
                .inStorage(pinned: false),
                actions: [.pin],
                download: .failed(
                    error: .Diagnostic(
                        category: .network,
                        detail: "The download stopped"
                    )
                )
            ),
            then: band(
                .inStorage(pinned: false),
                actions: [.pin],
                download: .queued,
                change: .pinning(step: .queued)
            )
        ) { run, _ in
            _ = try await run.layerElement("Could not pin")
            let pin = try await run.layerControl(named: "Pin", "Pin")
            let over = try await run.overBudget(
                .storageAction(.retryFailedPin),
                settling: "the pin to queue again",
                until: { !run.calls("queuePinReleases").isEmpty }
            ) {
                try run.press(pin)
            }
            #expect(run.calls("queuePinReleases") == [Self.released])
            _ = try await run.layerControl(
                containing: "Cancel pinning",
                "Cancel pinning"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

/// What the person asked for outlives the sheet and the page they asked it
/// on.
extension AlbumPageStorageActionTests {
    @Test("Details on a failed pin's notice opens its line and causes")
    func detailsShowsWhyThePinFailed() async throws {
        let cause = "No space left on device (os error 28)"
        try await Self.open(
            band(
                .inStorage(pinned: false),
                actions: [.pin],
                download: .failed(
                    error: .Diagnostic(category: .diskFull, detail: cause)
                )
            )
        ) { run, sheet in
            let details = try await run.layerControl(
                named: "Details",
                "Details"
            )
            let over = try await run.overBudget(
                .storageAction(.showPinFailureDetails),
                settling: "the error to show",
                until: { sheet.attachedSheet != nil }
            ) {
                try run.press(details)
            }
            let alert = try #require(sheet.attachedSheet)
            let words = try run.alertWords(in: alert)
            for said in [
                "There is no space left. Free up some space.", cause,
            ] {
                #expect(
                    words.contains { $0.contains(said) },
                    "\(said): \(words)"
                )
            }
            #expect(run.calls("queuePinReleases").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A move that fails after the sheet closes shows Transfer failed")
    func closingTheSheetLeavesTheMoveRunning() async throws {
        try await Self.open(band(.onOneDevice, actions: [.upload])) {
            run,
            sheet in
            run.app.handle.fakeTransfers.uploadRefusals.change {
                $0 = [
                    BridgeRefusedUpload(
                        releaseId: PageAlbum.releaseId,
                        albumTitle: PageAlbum.title,
                        error: .Diagnostic(
                            category: .config,
                            detail: "Test move refusal"
                        )
                    )
                ]
            }
            run.app.line.hold(call: "uploadReleases")
            let move = try await run.layerControl(
                named: "Move to cloud",
                "Move to cloud"
            )
            try run.press(move)
            try await run.settled("the question to show") {
                sheet.attachedSheet != nil
            }
            let question = try #require(sheet.attachedSheet)
            let confirm = try run.button("Move to cloud", of: question)
            let done = try await run.layerControl(named: "Done", "Done")
            let over = try await run.overBudget(
                .leaving(.closeStorageSheetWhileMoving)
            ) {
                HostedInput.press(confirm)
                try await run.settled("the move to start") {
                    sheet.attachedSheet == nil
                        && !run.calls("uploadReleases").isEmpty
                }
                try run.press(done)
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
                #expect(
                    run.app.line.handOnHeld(call: "uploadReleases"),
                    "Closing the sheet ended the move"
                )
            }
            #expect(run.calls("uploadReleases") == [Self.released])
            let alert = try #require(
                run.questionPanel,
                "The failed move showed no alert"
            )
            let words = try run.layerWords(in: alert)
            #expect(words.contains("Transfer failed"), "\(words)")
            #expect(
                words.contains { $0.contains("\(PageAlbum.title): ") },
                "\(words)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Export… in the Storage sheet asks for a folder")
    func exportInTheStorageSheetAsksForAFolder() async throws {
        try await Self.open(band(.onOneDevice, actions: [])) { run, _ in
            let export = try await run.layerControl(named: "Export…", "Export…")
            let over = try await run.overBudget(
                .storageAction(.askWhereToExport),
                settling: "the folder panel to show",
                until: { run.panels.shown != nil }
            ) {
                try run.press(export)
            }
            #expect(run.panels.shown?.prompt == "Export here")
            #expect(run.panels.shown?.hasAccessory == false)
            #expect(run.calls("enqueueExport").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Save as… in the Storage sheet asks in which format")
    func saveAsInTheStorageSheetAsksInWhichFormat() async throws {
        try await Self.open(band(.onOneDevice, actions: [])) { run, _ in
            var saving = LibrarySessionSeed.fake.saving
            saving.savePresets.append(
                BridgeSavePreset(
                    id: "car",
                    name: "Car",
                    codec: .mp3(bitrateKbps: 320)
                )
            )
            saving.canDeleteSavePreset = true
            run.app.handle.fakeSettings.startWith(saving)
            run.panels.staysOpen = true
            let save = try await run.layerControl(
                named: "Save as…",
                "Save as…"
            )
            let over = try await run.overBudget(
                .storageAction(.askWhichFormat),
                settling: "the save panel to open",
                until: { run.panels.open != nil }
            ) {
                try run.press(save)
            }
            let panel = try #require(run.panels.open).panel
            defer { run.panels.answerOpen() }
            let accessory = try #require(panel.accessoryView)
            let formats = try #require(
                accessory.firstDescendant(ofType: NSPopUpButton.self)
            )
            #expect(
                ["FLAC", "Car"].allSatisfy(formats.itemTitles.contains),
                "\(formats.itemTitles)"
            )
            #expect(run.calls("subscribeSaveChoice") == ["flac"])
            #expect(run.calls("enqueueReleaseSave").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A pin that fails after the page closes shows Transfer failed")
    func closingThePageLeavesThePinQueuing() async throws {
        let shown = AlbumPageScreen.Shown()
        try await Self.open(
            band(.inStorage(pinned: false), actions: [.pin]),
            shown: shown
        ) { run, _ in
            run.app.handle.fakeTransfers.pinError.change {
                $0 = .Diagnostic(category: .config, detail: "Test pin refusal")
            }
            run.app.line.hold(call: "queuePinReleases")
            let pin = try await run.layerControl(containing: "Pin", "Pin")
            let over = try await run.overBudget(
                .leaving(.closeAlbumPageWhilePinning)
            ) {
                try run.press(pin)
                try await run.settled("the pin to be asked for") {
                    !run.calls("queuePinReleases").isEmpty
                }
                shown.isShown = false
                try await run.settled("the page to close") { shown.hasClosed }
                #expect(
                    run.app.line.handOnHeld(call: "queuePinReleases"),
                    "Closing the page ended the pin"
                )
            }
            #expect(run.calls("queuePinReleases") == [Self.released])
            let alert = try #require(
                run.questionPanel,
                "The failed pin showed no alert"
            )
            let words = try run.layerWords(in: alert)
            #expect(words.contains("Transfer failed"), "\(words)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The album's page with its Storage sheet open on a release whose
    /// storage reads as `first`, and as `then` once an action changes it.
    private static func open(
        _ first: BridgeReleaseStorageBand,
        then next: BridgeReleaseStorageBand? = nil,
        shown: AlbumPageScreen.Shown = AlbumPageScreen.Shown(),
        _ body: (HarnessWindow, NSWindow) async throws -> Void
    ) async throws {
        try await PageAlbum.open(
            storage: first,
            change: next.map { .storage($0) },
            shown: shown
        ) { run in
            try await run.withKeyFocus {
                let sheet = try await run.openStorageSheet()
                try await body(run, sheet)
            }
        }
    }

    private func band(
        _ state: BridgeReleaseStorageState,
        actions: [BridgeReleaseStorageAction],
        download: BridgeReleaseDownloadStatus? = nil,
        change: BridgeStorageRowStatus? = nil
    ) -> BridgeReleaseStorageBand {
        Self.band(state, actions: actions, download: download, change: change)
    }

    private static func band(
        _ state: BridgeReleaseStorageState,
        actions: [BridgeReleaseStorageAction],
        download: BridgeReleaseDownloadStatus? = nil,
        change: BridgeStorageRowStatus? = nil
    ) -> BridgeReleaseStorageBand {
        var band = BridgeReleaseStorageBand.fakeOnOneDevice
        band.storageState = state
        band.storageActions = actions
        band.downloadStatus = download
        band.change = change
        return band
    }
}
