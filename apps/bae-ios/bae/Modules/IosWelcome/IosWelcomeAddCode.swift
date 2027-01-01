import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI
import OSLog

private let logger = Logger.bae("IosWelcomeAddCode")

/// The welcome while a code is scanned, entered or resumed, or a saved
/// restore code restores. Scan code shows the scanner, a screen of its own,
/// and a scanned code starts at once; Enter code, and the S3 key a restore
/// needs, are sheets over the welcome (`background`). An invite's code goes
/// on to the step that asks the person's name. A running restore takes the
/// screen, with Cancel while Cancel can stop it, and a running join takes it
/// with its wait for approval, as a running pairing does with the code to
/// check. A join or pairing that ends without letting this iPhone in takes
/// it with one step that says so. A restore or join that stops, or a code
/// that doesn't read, says so on the sheet; a saved code's restore that
/// stops says so in an alert. One that did not reach the computer that keeps
/// the library says so there, with Try again. Cancel on the sheet, or leaving
/// the scanner, closes the flow (`onClose`).
struct IosWelcomeAddCode<Background: View>: View {
    @CountsBody(IosWelcomeAddCode.self)
    private var countsBody

    @State
    private var form: BootstrapCodeForm
    /// The camera the scanner reads from while it shows, as it does until
    /// a code is scanned; nil while no scanner shows.
    @State
    private var scanner: ScannerCamera?
    /// Why the scanner's camera did not start, over Enter code.
    @State
    private var cameraFailure: DisplayError?
    @Environment(BugReports.self)
    private var bugReports
    private let onClose: () -> Void
    private let background: Background

    /// `scanner` opens the scanner as the flow starts. The flow keeps the
    /// first form it is handed for as long as it shows.
    init(
        form: BootstrapCodeForm,
        scanner: ScannerCamera?,
        onClose: @escaping () -> Void,
        @ViewBuilder background: () -> Background
    ) {
        _form = State(initialValue: form)
        _scanner = State(initialValue: scanner)
        self.onClose = onClose
        self.background = background()
    }

    var body: some View {
        Group {
            switch form.stage {
            case .running:
                IosWelcomeAddCodeRunning(form: form, onBack: onClose)
            case .pairingEnded:
                IosWelcomeAddThisDeviceEnded(onOK: onClose)
            case .joinEnded(let invite):
                IosWelcomeJoinEnded(inviter: invite.inviter, onOK: onClose)
            case .askingName(let invite):
                IosWelcomeJoinName(
                    libraryName: invite.libraryName,
                    name: $form.joinName,
                    error: form.error,
                    unreached: form.stoppedUnreached,
                    canJoin: form.canJoin,
                    onJoin: form.join,
                    onBack: onClose
                )
            case .enteringCode:
                enteringCode
            }
        }
        .onAppear {
            form.begin()
            // Tapping a saved code restores it at once, unless it needs the
            // S3 key first.
            if case .restoreSaved = form.entry, form.ready {
                form.start()
            }
        }
        // Leaving stops a restore; a join's call is dropped and the join
        // resumes at bae's next start.
        .onDisappear { form.leave() }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var enteringCode: some View {
        if let scanner {
            IosQRScanner(
                camera: scanner,
                instructions: Text(
                    "Scan a restore code shown in bae on one of your devices, or an invite."
                ),
                onScan: { code in
                    self.scanner = nil
                    form.acceptCode(code)
                },
                onCameraFailure: showCameraFailure,
                onCancel: onClose
            )
        }
        else if showsSheet {
            background.environmentSheet(
                isPresented: Binding(
                    get: { true },
                    set: { if !$0 { onClose() } }
                )
            ) {
                sheet
                    .failureAlert($cameraFailure)
            }
        }
        else if let unreached = form.stoppedUnreached {
            background.overlay {
                IosWelcomeUnreachedAlert(form: form, unreached: unreached, onClose: onClose)
            }
        }
        else {
            background.failureAlert(
                Binding(
                    get: { form.error },
                    set: { if $0 == nil { onClose() } }
                )
            )
        }
    }

    /// Close the scanner whose camera did not start, for Enter code, and say
    /// why. A capture session that refused the camera is a bug, reported.
    private func showCameraFailure(_ failure: ScannerCameraFailure) {
        scanner = nil
        let line = String(localized: "The camera could not start. Enter the code instead.")
        switch failure {
        case .unavailable(let detail):
            cameraFailure = DisplayError(line: line, detail: detail)
        case .refused:
            logger.reportBug(
                operation: "IosQRScanner.start",
                detail: "the capture session refused the camera or its output",
                to: bugReports
            )
            cameraFailure = DisplayError(line: line)
        }
    }

    /// Whether a sheet shows over the welcome: the S3 key a restore needs,
    /// or Enter code. A saved code's restore has no code to enter.
    private var showsSheet: Bool {
        if form.attempt?.needsS3Key == true { return true }
        if case .restoreSaved = form.entry { return false }
        return true
    }

    @ViewBuilder
    private var sheet: some View {
        if form.attempt?.needsS3Key == true {
            IosWelcomeAddCodeS3Key(form: form) {
                // A saved code has no code to go back to.
                if case .restoreSaved = form.entry {
                    onClose()
                }
                else {
                    form.clearReading()
                }
            }
        }
        else {
            IosWelcomeAddCodeEntering(form: form)
        }
    }
}

/// The person's current restore code restores a library over this iPhone's
/// copy, after another of their devices replaced their keys, or finishes
/// such a restore that stopped partway, which begins at once from what core
/// kept. Restore reads the code, off until the field holds something; the
/// running restore takes the screen. After one that did not reach the
/// computer that keeps the library, Try again is in Restore's place. Back
/// leaves (`onBack`).
public struct RestoreOverScreen: View {
    @CountsBody(RestoreOverScreen.self)
    private var countsBody

    @State
    private var form: BootstrapCodeForm
    private let title: String
    private let message: String
    private let onBack: () -> Void

    public init(
        form: BootstrapCodeForm,
        title: String,
        message: String,
        onBack: @escaping () -> Void
    ) {
        _form = State(initialValue: form)
        self.title = title
        self.message = message
        self.onBack = onBack
    }

    public var body: some View {
        Group {
            if form.isRunning {
                IosWelcomeAddCodeRunning(form: form, onBack: onBack)
            }
            else {
                IosScreen(back: Text("Back")) {
                    IosStep(title, text: message, top: true) {
                        IosSection(flush: true) {
                            IosList {
                                IosTextField(
                                    text: $form.typedCode,
                                    placeholder: Text("Restore code"),
                                    label: Text("Restore code"),
                                    kind: .code
                                )
                            }
                        }
                        if let unreached = form.stoppedUnreached {
                            IosWelcomeUnreachedNotice(unreached: unreached)
                            IosButton(Text("Try again"), large: true, action: form.tryAgain)
                        }
                        else {
                            ForEach(notices, id: \.line) { error in
                                IosNotice(Text(verbatim: error.line), tone: .danger, look: .quiet)
                            }
                            IosButton(
                                Text("Restore"),
                                large: true,
                                off: !form.canContinue,
                                action: form.submit
                            )
                        }
                    }
                }
                .iosBack(onBack)
                .environmentSheet(
                    isPresented: Binding(
                        get: { form.attempt?.needsS3Key == true },
                        set: { if !$0 { form.closeS3KeyRequest() } }
                    )
                ) {
                    IosWelcomeAddCodeS3Key(form: form) { form.clearReading() }
                }
            }
        }
        .onAppear { form.begin() }
        .onDisappear { form.leave() }
        .countsLayout(countsBody)
    }

    private var notices: [DisplayError] {
        [form.decodeError, form.error].compactMap { $0 }
    }
}
