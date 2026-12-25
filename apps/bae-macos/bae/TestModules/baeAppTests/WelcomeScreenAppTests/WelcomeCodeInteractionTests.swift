import AVFoundation
import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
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
                    .restoreFromCode,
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
                    .readRestoreCodeWithoutKey,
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
                try await welcome.countPress(.addS3Key, "Add") {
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
                try await welcome.countPress(.readInvite, "Continue") {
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
                try await welcome.countPress(.joinLibrary, "Join") {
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
                try await welcome.countPress(.readPairingCode, "Continue") {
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
            try await welcome.countPress(.openSavedCodeRestore, "Restore") {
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
            try await welcome.countPress(.restoreSavedCode, "Restore") {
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
                try await welcome.count(.askToDeleteSavedCode) {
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
                    .confirmDeleteSavedCode,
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
                    .joinLeavingNoJoinUnderWay,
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
            #expect(welcome.calls("unfinishedJoins") == [""])
            #expect(welcome.calls("unfinishedRestores") == [""])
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

extension WelcomeCodeInteractionTests {
    /// Opens the Enter code sheet and types `code` in it.
    private static func enter(_ code: String, into welcome: WelcomeWindow)
        async throws
    {
        try await welcome.openCodeSheet()
        try welcome.type(code)
        try await welcome.settle {
            try welcome.control("Continue")?.enabled == true
        }
    }

    /// Continues on the invite's code and types the person's name.
    private static func askName(_ welcome: WelcomeWindow) async throws {
        try await enter(Codes.inviteCode, into: welcome)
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
    /// letting this Mac in when `ends`.
    private static func open(
        opens: Bool = false,
        ends: Bool = false,
        states: [BridgeBootstrapState] = [],
        savedCodes: Bool = false,
        scannerCamera: @escaping ScannerCamera = { _ in .unavailable },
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
            },
            body
        )
    }
}
