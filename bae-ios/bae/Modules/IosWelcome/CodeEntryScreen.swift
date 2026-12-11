import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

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
/// stops says so in an alert. Cancel on the sheet, or leaving the scanner,
/// closes the flow (`onClose`).
struct CodeEntryScreen<Background: View>: View {
    @CountsBody(CodeEntryScreen.self)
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
            if form.isRunning {
                running
            }
            else if form.pairingEnded {
                PairingEndedStep(onOK: onClose)
            }
            else if let invite = form.ended {
                JoinEndedStep(inviter: invite.inviter, onOK: onClose)
            }
            else if let invite = form.asksName {
                JoinNameStep(
                    libraryName: invite.libraryName,
                    name: $form.joinName,
                    error: form.error,
                    canJoin: form.canJoin,
                    onJoin: form.join,
                    onBack: onClose
                )
            }
            else if let scanner {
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
            else {
                background.failureAlert(
                    Binding(
                        get: { form.error },
                        set: { if $0 == nil { onClose() } }
                    )
                )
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

    /// Close the scanner whose camera did not start, for Enter code, and say
    /// why. A capture session that refused the camera is a bug, reported.
    private func showCameraFailure(_ failure: ScannerCameraFailure) {
        scanner = nil
        let line = String(localized: "The camera could not start. Enter the code instead.")
        switch failure {
        case .unavailable(let detail):
            cameraFailure = DisplayError(line: line, detail: detail)
        case .refused:
            bugReports.report(
                operation: "IosQRScanner.start",
                detail: "the capture session refused the camera or its output"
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
    private var running: some View {
        if let invite = form.attempt?.invite {
            // While the join's step shows, the join checks for approval every
            // few seconds.
            JoinWaitingStep(
                invite: invite,
                status: form.status,
                steps: form.steps,
                error: form.error,
                cancellable: form.cancellable,
                onCancel: form.cancel,
                onBack: onClose
            )
            .onAppear { form.setWaitingScreenShown(true) }
            .onDisappear { form.setWaitingScreenShown(false) }
        }
        else if case .pair = form.attempt {
            PairingWaitingStep(
                status: form.status,
                steps: form.steps,
                cancellable: form.cancellable,
                onCancel: form.cancel,
                onBack: onClose
            )
            .onAppear { form.setWaitingScreenShown(true) }
            .onDisappear { form.setWaitingScreenShown(false) }
        }
        else {
            CodeRunningStep(
                status: form.status,
                openSteps: form.openSteps,
                steps: form.steps,
                cancellable: form.cancellable,
                onCancel: form.cancel
            )
        }
    }

    @ViewBuilder
    private var sheet: some View {
        if form.attempt?.needsS3Key == true {
            S3KeySheet(form: form) {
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
            EnterCodeSheet(form: form)
        }
    }
}

/// The person's current restore code restores a library over this iPhone's
/// copy, after another of their devices replaced their keys, or finishes
/// such a restore that stopped partway, which begins at once from what core
/// kept. Restore reads the code, off until the field holds something; the
/// running restore takes the screen. Back leaves (`onBack`).
public struct RestoreOverScreen: View {
    @CountsBody(RestoreOverScreen.self)
    private var countsBody

    @State
    private var form: BootstrapCodeForm
    private let title: Text
    private let message: Text
    private let onBack: () -> Void

    public init(
        form: BootstrapCodeForm,
        title: Text,
        message: Text,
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
                CodeRunningStep(
                    status: form.status,
                    openSteps: form.openSteps,
                    steps: form.steps,
                    cancellable: form.cancellable,
                    onCancel: form.cancel
                )
            }
            else {
                IosScreen(back: Text("Back")) {
                    IosStep(title, text: message, top: true) {
                        IosSection(flush: true) {
                            IosList {
                                IosTextField(
                                    text: Binding(
                                        get: { form.codeInput },
                                        set: { form.edit(code: $0) }
                                    ),
                                    placeholder: Text("Restore code"),
                                    kind: .code
                                )
                            }
                        }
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
                .environment(\.iosBack, onBack)
                .environmentSheet(
                    isPresented: Binding(
                        get: { form.attempt?.needsS3Key == true },
                        set: { if !$0 { form.clearReading() } }
                    )
                ) {
                    S3KeySheet(form: form) { form.clearReading() }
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
