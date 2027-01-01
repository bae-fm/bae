import AVFoundation
import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import MacComponents
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

/// Spec, §5.6: the welcome's restore by code, join by invite, pairing and
/// saved restore codes.
@MainActor
@Suite("The welcome screen's codes", .serialized)
struct WelcomeCodeInteractionTests {
    private typealias Codes = WelcomeFlowFixture

    /// A restore that core can cancel.
    private static let connectingRestore = BridgeBootstrapState(
        status: .connecting,
        cancellable: true
    )

    @Test("Continue on a restore code restores the library and opens it")
    func continueOnARestoreCodeRestoresTheLibrary() async throws {
        try await Self.open(opens: true, states: [Self.connectingRestore]) {
            welcome in
            welcome.host.line.hold(call: "restoreFromCode")
            try await welcome.withKeyFocus {
                try await Self.enter(Codes.restoreCode, into: welcome)
                try await welcome.countPress(
                    .welcome(.restoreFromCode),
                    "Continue",
                    closesSheet: true
                ) {
                    try welcome.control("Cancel") != nil
                        && !welcome.calls("restoreFromCode").isEmpty
                }
            }
            #expect(
                welcome.calls("restoreFromCode") == [
                    "\(Codes.restoreCode), no key"
                ]
            )
            #expect(!welcome.app.libraryIsOpen)
            #expect(welcome.host.line.handOnHeld(call: "restoreFromCode"))
            try await welcome.settle { welcome.app.libraryIsOpen }
        }
    }

    @Test("Continue on a restore code without a key asks for the S3 key")
    func continueWithoutAKeyAsksForTheS3Key() async throws {
        try await Self.open { welcome in
            try await welcome.withKeyFocus {
                try await Self.enter(
                    Codes.restoreCodeWithoutKey,
                    into: welcome
                )
                try await welcome.countPress(
                    .welcome(.readRestoreCodeWithoutKey),
                    "Continue"
                ) {
                    try welcome.control("Add") != nil
                }
                #expect(try welcome.words().contains("S3 key"))
                #expect(try welcome.control("Add")?.enabled == false)
            }
            #expect(welcome.calls("restoreFromCode").isEmpty)
        }
    }

    @Test("Add on the S3 key restores with the typed key")
    func addOnTheS3KeyRestoresWithIt() async throws {
        try await Self.open { welcome in
            welcome.host.line.hold(call: "restoreFromCode")
            try await welcome.withKeyFocus {
                try await Self.enter(
                    Codes.restoreCodeWithoutKey,
                    into: welcome
                )
                try welcome.press("Continue")
                try await welcome.settle {
                    try welcome.control("Add") != nil
                }
                try await welcome.fill("Access key ID", "AKIAEXAMPLE")
                try await welcome.fill("Secret access key", "secret")
                try await welcome.settle {
                    try welcome.control("Add")?.enabled == true
                }
                try await welcome.countPress(.welcome(.addS3Key), "Add") {
                    !welcome.calls("restoreFromCode").isEmpty
                }
            }
            #expect(
                welcome.calls("restoreFromCode") == [
                    "\(Codes.restoreCodeWithoutKey), AKIAEXAMPLE"
                ]
            )
        }
    }

    @Test("Continue on an invite asks the person's name")
    func continueOnAnInviteAsksTheName() async throws {
        try await Self.open { welcome in
            try await welcome.withKeyFocus {
                try await Self.enter(Codes.inviteCode, into: welcome)
                try await welcome.countPress(.welcome(.readInvite), "Continue")
                {
                    try welcome.control("Join") != nil
                }
                let words = try welcome.words()
                #expect(
                    words.contains("You are invited to \(Codes.libraryName)"),
                    "\(words)"
                )
            }
        }
    }

    @Test("Join shows the code to tell the inviter")
    func joinShowsTheCodeToTellTheInviter() async throws {
        try await Self.open(opens: true, states: [Codes.waiting]) { welcome in
            welcome.host.line.hold(call: "joinWithInvite")
            try await welcome.withKeyFocus {
                try await Self.askName(welcome)
                try await welcome.countPress(.welcome(.joinLibrary), "Join") {
                    try welcome.words().contains(Codes.confirmation)
                }
                #expect(
                    try welcome.words()
                        .contains("Tell \(Codes.inviter) this code")
                )
            }
            #expect(
                welcome.calls("joinWithInvite") == [
                    "\(Codes.inviteCode), Ines"
                ]
            )
            #expect(!welcome.app.libraryIsOpen)
            #expect(welcome.host.line.handOnHeld(call: "joinWithInvite"))
            try await welcome.settle { welcome.app.libraryIsOpen }
        }
    }

    @Test("OK on an ended invite shows Enter code again with no code")
    func okOnAnEndedInviteShowsEnterCode() async throws {
        try await Self.open(ends: true) { welcome in
            try await welcome.withKeyFocus {
                try await Self.askName(welcome)
                try welcome.press("Join")
                try await welcome.settle { try welcome.control("OK") != nil }
                #expect(try welcome.words().contains("This invite has ended"))
                try await welcome.countPress(
                    .welcomeCode(.acknowledgeEndedInvite),
                    "OK"
                ) {
                    try welcome.control("Continue")?.enabled == false
                }
                #expect(welcome.codeEditor()?.string == "")
            }
        }
    }

    @Test("Cancel on a running restore stops it and shows Enter code again")
    func cancelStopsARunningRestore() async throws {
        try await Self.open(opens: true, states: [Self.connectingRestore]) {
            welcome in
            welcome.host.line.hold(call: "restoreFromCode")
            try await welcome.withKeyFocus {
                try await Self.enter(Codes.restoreCode, into: welcome)
                try welcome.press("Continue")
                try await welcome.settle {
                    welcome.window.attachedSheet == nil
                        && !welcome.calls("restoreFromCode").isEmpty
                }
                try await welcome.countPress(
                    .welcomeCode(.cancelRestore),
                    "Cancel"
                ) {
                    try welcome.control("Continue")?.enabled == true
                }
            }
            #expect(!welcome.host.line.handOnHeld(call: "restoreFromCode"))
            #expect(!welcome.app.libraryIsOpen)
        }
    }

    @Test("Continue on a pairing code shows the code to check")
    func continueOnAPairingCodeShowsTheCodeToCheck() async throws {
        try await Self.open(states: [Codes.waiting]) { welcome in
            welcome.host.line.hold(call: "joinWithPairing")
            try await welcome.withKeyFocus {
                try await Self.enter(Codes.pairingCode, into: welcome)
                try await welcome.countPress(
                    .welcome(.readPairingCode),
                    "Continue"
                ) {
                    try welcome.words().contains(Codes.confirmation)
                }
                #expect(
                    try welcome.words()
                        .contains(
                            "Check that your other device shows this code"
                        )
                )
            }
            #expect(
                welcome.calls("joinWithPairing") == [Codes.pairingCode]
            )
        }
    }

    @Test("Restore on a saved code opens its restore step")
    func restoreOnASavedCodeShowsItsStep() async throws {
        try await Self.open(savedCodes: true) { welcome in
            try await welcome.countPress(
                .welcome(.openSavedCodeRestore),
                "Restore"
            ) {
                try welcome.words()
                    .contains("Restore from iCloud Keychain")
            }
            #expect(welcome.calls("restoreFromSavedCode").isEmpty)
        }
    }

    @Test("Restore on the saved code's step restores its library")
    func restoringASavedCodeCallsCore() async throws {
        try await Self.open(savedCodes: true) { welcome in
            welcome.host.line.hold(call: "restoreFromSavedCode")
            try welcome.press("Restore")
            try await welcome.settle {
                try welcome.control("Back") != nil
            }
            try await welcome.countPress(.welcome(.restoreSavedCode), "Restore")
            {
                !welcome.calls("restoreFromSavedCode").isEmpty
            }
            #expect(welcome.calls("restoreFromSavedCode") == ["library-9"])
        }
    }

    @Test("Delete… on a saved code asks first")
    func deleteOnASavedCodeAsksFirst() async throws {
        try await Self.open(savedCodes: true) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try await welcome.count(.welcome(.askToDeleteSavedCode)) {
                    try OpenMenu.press("Delete…")
                } until: {
                    welcome.window.attachedSheet != nil
                }
                #expect(
                    try welcome.words().contains("Delete this restore code?")
                )
            }
            #expect(welcome.calls("forgetSavedRestoreCode").isEmpty)
        }
    }

    @Test("Confirming Delete removes the saved code")
    func confirmingDeleteRemovesTheSavedCode() async throws {
        try await Self.open(savedCodes: true) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.askToRemove("Delete…")
                try await welcome.countPress(
                    .welcome(.confirmDeleteSavedCode),
                    "Delete"
                ) {
                    try welcome.control("Restore") == nil
                }
            }
            #expect(welcome.calls("forgetSavedRestoreCode") == ["library-9"])
        }
    }
}

extension WelcomeCodeInteractionTests {
    @Test("A request that leaves no join under way says something went wrong")
    func aRequestThatLeavesNoJoinUnderWaySaysSomethingWentWrong()
        async throws
    {
        try await Self.open { welcome in
            welcome.host.bootstrapResult.change { $0 = .joinRequestSent }
            try await welcome.withKeyFocus {
                try await Self.askName(welcome)
                try await welcome.countPress(
                    .welcome(.joinLeavingNoJoinUnderWay),
                    "Join"
                ) {
                    try welcome.shows("Something went wrong.")
                }
            }
            #expect(
                welcome.calls("joinWithInvite") == [
                    "\(Codes.inviteCode), Ines"
                ]
            )
            // Since Join: a look for a join alone, of the invite's library.
            #expect(
                welcome.calls("unfinishedJoinFor") == [
                    WelcomeFlowFixture.invite.metadata.libraryId
                ]
            )
            #expect(welcome.calls("unfinishedSetup").isEmpty)
            #expect(!welcome.app.libraryIsOpen)
        }
    }
}

extension WelcomeCodeInteractionTests {
    /// The field groups the code as it is typed, and Undo takes back the
    /// typing with its grouping.
    @Test("Undo and Redo change the code that Continue reads")
    func undoAndRedoChangeTheCode() async throws {
        try await Self.open { welcome in
            welcome.host.line.hold(call: "restoreFromCode")
            try await welcome.withKeyFocus {
                try await Self.enter(Codes.restoreCode, into: welcome)
                let sheet = try #require(welcome.window.attachedSheet)
                let editor = try #require(welcome.codeEditor())

                try HostedInput.undo(in: sheet)
                try await welcome.settle()
                #expect(editor.string == "")
                #expect(try welcome.control("Continue")?.enabled == false)

                try HostedInput.redo(in: sheet)
                try await welcome.settle()
                #expect(editor.string == "REST ORE0 001")

                try welcome.press("Continue")
                try await welcome.settle {
                    !welcome.calls("restoreFromCode").isEmpty
                }
            }
            #expect(
                welcome.calls("restoreFromCode") == [
                    "\(Codes.restoreCode), no key"
                ]
            )
        }
    }

    @Test("A pairing that core can't cancel yet shows no Cancel")
    func pairingThatCannotBeCancelledShowsNoCancel() async throws {
        let opening = BridgeBootstrapState(
            status: .connecting,
            cancellable: false
        )
        try await Self.open(states: [opening]) { welcome in
            welcome.host.line.hold(call: "joinWithPairing")
            try await welcome.withKeyFocus {
                try await Self.enter(Codes.pairingCode, into: welcome)
                try welcome.press("Continue")
                try await welcome.settle {
                    try welcome.window.attachedSheet == nil
                        && welcome.words().contains("Connecting…")
                }
                #expect(try welcome.control("Cancel") == nil)
            }
            #expect(
                welcome.calls("joinWithPairing") == [Codes.pairingCode]
            )
        }
    }

    @Test("Escape in an S3 key field goes back to the code")
    func escapeOnTheS3KeyGoesBackToTheCode() async throws {
        try await Self.open { welcome in
            try await welcome.withKeyFocus {
                try await Self.enter(
                    Codes.restoreCodeWithoutKey,
                    into: welcome
                )
                try welcome.press("Continue")
                try await welcome.settle {
                    try welcome.control("Add") != nil
                }
                try await welcome.fill("Access key ID", "AKIAEXAMPLE")
                let sheet = try #require(welcome.window.attachedSheet)
                try await welcome.count(.welcomeCode(.leaveS3Key)) {
                    try HostedInput.dispatch(.escape, in: sheet)
                } until: {
                    try welcome.control("Continue") != nil
                }
                #expect(welcome.window.attachedSheet === sheet)
                #expect(try welcome.control("Add") == nil)
            }
            #expect(welcome.calls("restoreFromCode").isEmpty)
        }
    }

    @Test("Scan code opens the scanner")
    func scanCodeOpensScanner() async throws {
        let camera = FakeScannerCamera(showing: .unavailable)
        try await Self.open(scannerCamera: camera.source) { welcome in
            try await welcome.withKeyFocus {
                let message = "No camera available."
                try await welcome.countPress(
                    .welcomeCode(.openScanner),
                    "Scan code"
                ) {
                    try welcome.window.attachedSheet?.isKeyWindow == true
                        && welcome.words().contains(message)
                }
                #expect(try welcome.words().contains("Scan a code"))
                #expect(try welcome.control("Cancel")?.enabled == true)
                #expect(try welcome.reachableWords().contains("Enter code"))
                #expect(camera.requests == 1)
                Self.expectNoCodeAction(welcome)
                try welcome.press("Cancel")
                try await welcome.settle { welcome.window.attachedSheet == nil }
            }
        }
    }

    @Test("Cancel closes the scanner and discards late camera results")
    func cancelClosesScanner() async throws {
        let camera = FakeScannerCamera(showing: .requesting)
        try await Self.open(scannerCamera: camera.source) { welcome in
            try await welcome.withKeyFocus {
                let receive = try await Self.openScanner(camera, in: welcome)
                #expect(try !welcome.reachableWords().contains("Enter code"))
                try await welcome.countPress(
                    .welcomeCode(.cancelScanner),
                    "Cancel",
                    closesSheet: true
                ) {
                    // The first screen reads its lists as the code's screen
                    // closes.
                    try Self.showsChooser(welcome)
                        && !welcome.calls("listLibraries").isEmpty
                }
                receive(Codes.restoreCode)
                try await welcome.settle()
                #expect(try Self.showsChooser(welcome))
                Self.expectNoCodeAction(welcome)
            }
        }
    }

    @Test("With camera access off, the scanner says so and offers Enter code")
    func accessOffOffersTheCodeField() async throws {
        try await Self.offersTheCodeField(
            showing: .denied,
            saying: "Camera access is off. Turn it on in System Settings."
        )
    }

    @Test("With no camera, the scanner says so and offers Enter code")
    func noCameraOffersTheCodeField() async throws {
        try await Self.offersTheCodeField(
            showing: .unavailable,
            saying: "No camera available."
        )
    }

    @Test("The scanner names its parts and keeps the keys")
    func theSheetNamesItsPartsAndKeepsTheKeys() async throws {
        // With no code callback the preview starts no session, so the test
        // uses no camera.
        let capture = CameraCapture(
            session: AVCaptureSession(),
            output: AVCaptureVideoDataOutput()
        )
        let camera = FakeScannerCamera(showing: .ready(capture))
        try await Self.open(scannerCamera: camera.source) { welcome in
            try await welcome.withKeyFocus {
                _ = try await Self.openScanner(camera, in: welcome)
                try await welcome.settle {
                    try welcome.control("Camera", role: "AXImage") != nil
                }
                #expect(try welcome.shows("Scan a code"))
                #expect(try welcome.control("Cancel")?.enabled == true)
                #expect(try !welcome.reachableWords().contains("Enter code"))
                let sheet = try #require(welcome.window.attachedSheet)
                try HostedInput.dispatch(.tab, in: sheet)
                try await welcome.settle()
                #expect(sheet.isKeyWindow)
                try HostedInput.dispatch(.escape, in: sheet)
                try await welcome.settle { welcome.window.attachedSheet == nil }
                Self.expectNoCodeAction(welcome)
            }
        }
    }

    @Test("A scanned code restores the library without Continue")
    func scannedCodeStartsRestore() async throws {
        let camera = FakeScannerCamera(showing: .requesting)
        try await Self.open(
            opens: true,
            states: [Self.connectingRestore],
            scannerCamera: camera.source
        ) { welcome in
            welcome.host.line.hold(call: "restoreFromCode")
            try await welcome.withKeyFocus {
                let receive = try await Self.openScanner(camera, in: welcome)
                try await welcome.count(.welcomeCode(.scanRestoreCode)) {
                    try welcome.window.closeSheet { receive(Codes.restoreCode) }
                } until: {
                    try welcome.window.attachedSheet == nil
                        && welcome.control("Cancel")?.enabled == true
                        && !welcome.calls("restoreFromCode").isEmpty
                }
                receive(Codes.restoreCode)
                try await welcome.settle()
                #expect(
                    welcome.calls("restoreFromCode") == [
                        "\(Codes.restoreCode), no key"
                    ]
                )
                #expect(welcome.window.attachedSheet == nil)
                #expect(try welcome.control("Cancel")?.enabled == true)
            }
            #expect(!welcome.app.libraryIsOpen)
            #expect(welcome.host.line.handOnHeld(call: "restoreFromCode"))
            try await welcome.settle { welcome.app.libraryIsOpen }
        }
    }

    @Test("Enter code over Restore this library types in its code field")
    func enterCodeOverARestoreGoesBackToTheCodeField() async throws {
        let camera = FakeScannerCamera(showing: .unavailable)
        try await Self.open(scannerCamera: camera.source) { welcome in
            welcome.app.restoreOver(libraryId: "library-1")
            try await welcome.settle { try welcome.control("Scan") != nil }
            try await welcome.withKeyFocus {
                // The S3 key that the code lacks takes the keyboard from the
                // code field.
                try welcome.type(Codes.restoreCodeWithoutKey)
                try await welcome.settle {
                    try welcome.control("Restore")?.enabled == true
                }
                try welcome.press("Restore")
                try await welcome.settle {
                    try welcome.control("Access key ID", role: "AXTextField")
                        != nil
                }
                try await welcome.fill("Access key ID", "AKIAEXAMPLE")
                try welcome.press("Scan")
                try await welcome.settle {
                    try welcome.window.attachedSheet?.isKeyWindow == true
                        && welcome.words().contains("No camera available.")
                }
                try await welcome.countPress(
                    .welcomeCode(.returnToCodeField),
                    "Enter code",
                    closesSheet: true
                ) {
                    welcome.window.attachedSheet == nil
                }
                try welcome.type("NEW")
                try await welcome.settle()
                #expect(try welcome.fieldValues().contains("NEW"))
                #expect(camera.requests == 1)
                Self.expectNoCodeAction(welcome)
            }
        }
    }

    /// Opens the scanner over a camera that shows `state`, reads `message`
    /// on it, and goes on to the code field through its Enter code.
    private static func offersTheCodeField(
        showing state: MacQRScanner.CameraState,
        saying message: String
    ) async throws {
        let camera = FakeScannerCamera(showing: state)
        try await Self.open(scannerCamera: camera.source) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.countPress(
                    .welcomeCode(.openScanner),
                    "Scan code"
                ) {
                    try welcome.window.attachedSheet?.isKeyWindow == true
                        && welcome.words().contains(message)
                }
                try await welcome.countPress(
                    .welcomeCode(.enterCodeFromScanner),
                    "Enter code"
                ) {
                    welcome.codeEditor() != nil
                }
                #expect(try welcome.control("Continue") != nil)
                #expect(camera.requests == 1)
                Self.expectNoCodeAction(welcome)
            }
        }
    }

    private static func openScanner(
        _ camera: FakeScannerCamera,
        in welcome: WelcomeWindow
    ) async throws -> MacQRScanner.ScanResult {
        try welcome.press("Scan code")
        try await welcome.settle {
            welcome.window.attachedSheet?.isKeyWindow == true
                && camera.requests == 1
        }
        return try #require(camera.receive)
    }

    private static func showsChooser(_ welcome: WelcomeWindow) throws -> Bool {
        try welcome.window.attachedSheet == nil
            && welcome.control("Scan code")?.enabled == true
    }

    private static func expectNoCodeAction(_ welcome: WelcomeWindow) {
        #expect(welcome.calls("restoreFromCode").isEmpty)
        #expect(welcome.calls("joinWithInvite").isEmpty)
        #expect(welcome.calls("joinWithPairing").isEmpty)
    }
}

/// A restore that core runs, which waits or counts what it downloads, and
/// what the first screen goes on with as it shows.
extension WelcomeCodeInteractionTests {
    /// The bar is a native view that takes each count itself, so a new count
    /// runs no view's body.
    @Test("A new count of a restore's download moves its bar alone")
    func aChangedRestoreCountDrawsTheBarOnce() async throws {
        try await Self.open(states: [Self.connectingRestore]) { welcome in
            try await Self.startRestore(welcome)
            welcome.host.showBootstrapStep(Self.downloading(30))
            try await welcome.settle {
                Self.restoreBar(welcome)?.progress == 0.3
            }
            try await welcome.count(.welcomeCode(.showRestoreCount)) {
                welcome.host.showBootstrapStep(Self.downloading(50))
            } until: {
                Self.restoreBar(welcome)?.progress == 0.5
            }
            #expect(
                welcome.app.counter.bodyRuns.isEmpty,
                "\(welcome.app.counter.bodyRuns)"
            )
        }
    }

    @Test("A restore that waits says what it waits for and why, with Details")
    func aWaitingRestoreSaysWhatWaitsAndWhy() async throws {
        try await Self.open(states: [Self.connectingRestore]) { welcome in
            try await Self.startRestore(welcome)
            let record = BridgePendingRecord(
                subject: BridgeMessage(
                    key: "core.pending.subject.snapshot",
                    args: []
                ),
                reason: BridgePendingReason(
                    key: "core.pending.reason.storage",
                    detail: "the storage refused the request",
                    causes: []
                )
            )
            welcome.host.moveBootstrap(
                to: BridgeBootstrapState(
                    status: .pending(records: [record]),
                    cancellable: true
                )
            )
            try await welcome.settle {
                try welcome.control("Details") != nil
            }
            let words = try welcome.words()
            #expect(
                words.contains("A copy of the library in the cloud"),
                "\(words)"
            )
            #expect(words.contains("Cloud request failed"), "\(words)")
        }
    }

    @Test(
        "An unfinished join goes on as the first screen shows"
    )
    func anUnfinishedJoinResumesOnTheFirstShowing() async throws {
        try await Self.open(
            states: [Codes.waiting],
            prepare: Self.aHeldJoinUnderWay,
            firstScreen: Codes.confirmation
        ) { welcome in
            let words = try welcome.words()
            #expect(
                words.contains("Tell \(Codes.inviter) this code"),
                "\(words)"
            )
            #expect(welcome.calls("resumeJoin") == [Codes.libraryName])
            #expect(welcome.calls("unfinishedSetup") == [""])
        }
    }

    @Test(
        "Discarding a join that can't be read lists what is under way again and goes on with the next join"
    )
    func discardingADamagedInstallationListsWhatIsUnderWayAgain() async throws {
        try await Self.open(
            states: [Codes.waiting],
            prepare: Self.anUnreadableJoinBeforeAnother,
            firstScreen: "Unfinished join that cannot be read"
        ) { welcome in
            try await welcome.withKeyFocus {
                try welcome.press("Discard…")
                try await welcome.settle {
                    welcome.window.attachedSheet != nil
                }
                try await welcome.countPress(
                    .welcomeCode(.discardUnreadableInstallation),
                    "Discard"
                ) {
                    try welcome.words().contains(Codes.confirmation)
                }
            }
            #expect(
                welcome.calls("discardUnfinishedInstallation") == [
                    "damaged-library"
                ]
            )
            #expect(welcome.calls("resumeJoin") == [Codes.libraryName])
        }
    }

    @Test("OK on a resumed join whose invite ended returns to the first screen")
    func okOnAnEndedResumedJoinReturnsToTheFirstScreen() async throws {
        try await Self.open(
            ends: true,
            prepare: Self.aJoinUnderWay,
            firstScreen: "OK"
        ) { welcome in
            #expect(try welcome.words().contains("This invite has ended"))
            try await welcome.withKeyFocus {
                try await welcome.countPress(
                    .welcomeCode(.leaveEndedResumedJoin),
                    "OK"
                ) {
                    try welcome.control("Create new library…") != nil
                }
            }
            #expect(try welcome.control("Continue") == nil)
            #expect(welcome.window.attachedSheet == nil)
        }
    }

    @Test("Join on a failed resumed join goes on with it")
    func joinOnAFailedResumedJoinGoesOnWithIt() async throws {
        try await Self.open(
            ends: true,
            states: [Codes.waiting],
            prepare: Self.aJoinUnderWayThatFails,
            firstScreen: Codes.confirmation
        ) { welcome in
            // The join that fails brings up the Enter code sheet, which
            // takes the keyboard.
            try await welcome.withKeyFocus {
                try #require(
                    welcome.host.line.handOnHeld(call: "resumeJoin")
                )
                try await welcome.settle {
                    welcome.window.attachedSheet?.isKeyWindow == true
                }
            }
            welcome.host.bootstrapError.change { $0 = nil }
            try await welcome.withKeyFocus {
                try await welcome.countPress(
                    .welcomeCode(.resumeFailedJoin),
                    "Join",
                    closesSheet: true
                ) {
                    try welcome.words()
                        .contains(
                            "Tell \(Codes.inviter) this code"
                        )
                }
            }
            try await welcome.withKeyFocus {
                try await welcome.settle {
                    welcome.host.line.handOnHeld(call: "resumeJoin")
                }
                try await welcome.settle { try welcome.control("OK") != nil }
            }
            // Since Join: the join alone, resumed.
            #expect(welcome.calls("resumeJoin") == [Codes.libraryName])
            #expect(try welcome.words().contains("This invite has ended"))
        }
    }

    @Test(
        "OK on an ended invite typed after a resumed restore returns to Enter code"
    )
    func okOnAnInviteTypedAfterAResumedRestoreShowsEnterCode() async throws {
        try await Self.open(
            states: [Self.connectingRestore],
            prepare: Self.aRestoreUnderWayThatFails,
            firstScreen: "Connecting…"
        ) { welcome in
            #expect(welcome.calls("resumeRestore") == ["library-1"])
            // The restore that fails brings up the Enter code sheet, which
            // takes the keyboard.
            try await welcome.withKeyFocus {
                try #require(
                    welcome.host.line.handOnHeld(call: "resumeRestore")
                )
                try await welcome.settle {
                    welcome.window.attachedSheet?.isKeyWindow == true
                }
            }
            welcome.host.bootstrapError.change { $0 = nil }
            welcome.host.bootstrapResult.change { $0 = .declined }
            try await welcome.withKeyFocus {
                try await Self.type(Codes.inviteCode, into: welcome)
                try await Self.nameOnTheInvite(welcome)
                try welcome.press("Join")
                try await welcome.settle { try welcome.control("OK") != nil }
                try await welcome.countPress(
                    .welcomeCode(.acknowledgeEndedInvite),
                    "OK"
                ) {
                    try welcome.control("Continue")?.enabled == false
                }
                #expect(welcome.codeEditor()?.string == "")
            }
        }
    }
}

extension WelcomeCodeInteractionTests {
    private static func aJoinUnderWay(_ host: WelcomeHost) {
        host.unfinished.setup.change {
            $0 = .join(join: FakeUnfinishedJoin())
        }
    }

    /// A join under way, whose held call fails once handed on.
    private static func aJoinUnderWayThatFails(_ host: WelcomeHost) {
        aHeldJoinUnderWay(host)
        host.bootstrapError.change {
            $0 = .Diagnostic(category: .network, detail: "offline")
        }
    }

    /// A join under way, whose call is held.
    private static func aHeldJoinUnderWay(_ host: WelcomeHost) {
        aJoinUnderWay(host)
        host.line.hold(call: "resumeJoin")
    }

    /// A join that can't be read beside one that can, whose call is held.
    private static func anUnreadableJoinBeforeAnother(_ host: WelcomeHost) {
        host.unfinished.unreadableInstallation.change {
            $0 = "damaged-library"
        }
        aJoinUnderWay(host)
        host.line.hold(call: "resumeJoin")
    }

    /// A restore under way, whose held call fails once handed on.
    private static func aRestoreUnderWayThatFails(_ host: WelcomeHost) {
        host.unfinished.setup.change {
            $0 = .restore(restore: FakeUnfinishedRestore())
        }
        host.bootstrapError.change {
            $0 = .Diagnostic(category: .network, detail: "offline")
        }
        host.line.hold(call: "resumeRestore")
    }

    /// Opens the Enter code sheet and types `code` in it.
    private static func enter(_ code: String, into welcome: WelcomeWindow)
        async throws
    {
        try await welcome.openCodeSheet()
        try await type(code, into: welcome)
    }

    /// Types `code` in the open Enter code sheet.
    private static func type(_ code: String, into welcome: WelcomeWindow)
        async throws
    {
        try welcome.type(code)
        try await welcome.settle {
            try welcome.control("Continue")?.enabled == true
        }
    }

    /// Enters the restore code and continues, to the restore that runs until
    /// the test hands its answer on.
    private static func startRestore(_ welcome: WelcomeWindow) async throws {
        welcome.host.line.hold(call: "restoreFromCode")
        try await welcome.withKeyFocus {
            try await enter(Codes.restoreCode, into: welcome)
            try welcome.press("Continue")
            try await welcome.settle {
                welcome.window.attachedSheet == nil
                    && !welcome.calls("restoreFromCode").isEmpty
            }
        }
    }

    /// The step of a restore that has downloaded `done` of 100 units.
    private static func downloading(_ done: UInt64) -> BridgeBootstrapStep {
        .loading(
            progress: BridgeLoadProgress(
                step: .streamingLibrary,
                key: "core.library.load_step.streaming_library",
                done: done,
                total: 100,
                fraction: Double(done) / 100
            )
        )
    }

    /// The bar of the running restore.
    private static func restoreBar(_ welcome: WelcomeWindow)
        -> ProgressTrackNSView?
    {
        welcome.window.contentView?
            .firstDescendant(ofType: ProgressTrackNSView.self)
    }

    /// Continues on the invite's code and types the person's name.
    private static func askName(_ welcome: WelcomeWindow) async throws {
        try await enter(Codes.inviteCode, into: welcome)
        try await nameOnTheInvite(welcome)
    }

    /// Continues on the typed invite and types the person's name.
    private static func nameOnTheInvite(_ welcome: WelcomeWindow) async throws {
        try welcome.press("Continue")
        try await welcome.settle { try welcome.control("Join") != nil }
        try await welcome.fill("Your name", "Ines")
        try await welcome.settle {
            try welcome.control("Join")?.enabled == true
        }
    }

    /// The welcome over a core that reads the fixture's codes and keeps the
    /// saved code of Studio when `savedCodes`. A restore or join says
    /// `states`, then hands the app a library when `opens`, or ends without
    /// letting this Mac in when `ends`. `prepare` sets what else core holds
    /// at launch, and `firstScreen` what the window says first when it does
    /// not show the first screen (`WelcomeWindow.with`).
    private static func open(
        opens: Bool = false,
        ends: Bool = false,
        states: [BridgeBootstrapState] = [],
        savedCodes: Bool = false,
        scannerCamera: @escaping ScannerCamera = { _ in .unavailable },
        prepare: (WelcomeHost) -> Void = { _ in },
        firstScreen: String? = nil,
        _ body: (WelcomeWindow) async throws -> Void
    ) async throws {
        try await WelcomeWindow.with(
            scannerCamera: scannerCamera,
            prepare: { host in
                host.codes.change { $0 = Codes.codes }
                let restored = BridgeBootstrapResult.opened(
                    library: FakeOpenedLibrary(
                        id: "restored-library",
                        line: host.line
                    )
                )
                host.bootstrapResult.change {
                    $0 = ends ? .declined : opens ? restored : nil
                }
                host.bootstrapStates.change { $0 = states }
                if savedCodes {
                    host.savedCodes.change {
                        $0 = [.readable(code: FakeSavedRestoreCode())]
                    }
                }
                prepare(host)
            },
            firstScreen: firstScreen,
            body
        )
    }
}
