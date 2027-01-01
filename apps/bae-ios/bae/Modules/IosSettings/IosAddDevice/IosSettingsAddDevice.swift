import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

extension View {
    /// Add device over this screen while `pairing` is open: the Add a device
    /// sheet, which gives way to an alert while a new device's request
    /// waits for the person's decision.
    public func addDeviceSheet(_ pairing: AddDevicePairing) -> some View {
        modifier(AddDeviceSheetModifier(pairing: pairing))
    }
}

/// Add device's sheet and its request's alert, by where the pairing is. A
/// declined request closes Add device.
private struct AddDeviceSheetModifier: ViewModifier {
    let pairing: AddDevicePairing

    @Environment(Sync.self)
    private var sync
    @Environment(\.commandCount)
    private var commandCount

    func body(content: Content) -> some View {
        let face = pairing.face
        content
            .environmentSheet(
                isPresented: Binding(
                    get: { pairing.isOpen && !face.isRequest },
                    set: { shown in
                        if !shown { pairing.sheetDismissed() }
                    }
                )
            ) {
                IosSettingsAddDevice(pairing: pairing)
            }
            .overlay {
                if pairing.isOpen, case .request(let deviceName, let confirmation) = face {
                    IosAlert(
                        String(localized: "\(deviceName) wants to join"),
                        message: String(localized: "Add it if its screen shows this code:"),
                        // The alert stays until the pairing's status moves on
                        // from the request.
                        isPresented: .constant(true),
                        buttons: [
                            IosAlertButton(String(localized: "Decline")) {
                                pairing.decide(
                                    with: sync.addDevice.decline,
                                    counting: commandCount
                                )
                            },
                            IosAlertButton(String(localized: "Add"), preferred: true) {
                                pairing.decide(
                                    with: sync.addDevice.approve,
                                    counting: commandCount
                                )
                            },
                        ]
                    ) {
                        IosMatchCode(confirmation, dialog: true)
                        if let error = pairing.decisionError {
                            IosNotice(Text(verbatim: error.line), tone: .danger, look: .quiet)
                        }
                    }
                }
            }
            .onChange(of: face) { _, face in
                if face == .declined { pairing.close() }
            }
    }
}

/// The Add a device sheet, with Cancel and Done, which both close Add device:
/// a spinner while bae makes the code; then the code to scan, with Copy code
/// and Share, which hand out the code to type, and under it that the computer
/// that keeps the library does not answer, while it doesn't; "Adding <name>…"
/// once the person added a new device, then that it was added; or that the code
/// ended or the request was refused. It says why when the code can't be made or
/// the pairing's status can't be read.
struct IosSettingsAddDevice: View {
    @CountsBody(IosSettingsAddDevice.self)
    private var countsBody

    let pairing: AddDevicePairing

    /// The failure whose Details show.
    @State
    private var details: DisplayError?

    /// The sheet's height, as the board draws it.
    static let height: CGFloat = 520

    var body: some View {
        IosSheet(
            Text("Add a device"),
            end: .action(Text("Done"), off: false, run: pairing.close),
            height: IosSheetHeight(points: IosSettingsAddDevice.height)
        ) {
            content
        }
        .failureAlert($details)
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var content: some View {
        switch pairing.face {
        case .added(let name):
            IosContentUnavailable(Text("\(name) added"))
        case .adding(let name):
            waiting(Text("Adding \(name)…"))
        case .expired, .forgotten:
            IosContentUnavailable(
                Text("This code has ended. Choose Add device again for a new one.")
            )
        case .unreadable(let error):
            failure(error)
        case .refused:
            IosContentUnavailable(
                Text(
                    "The new device’s request was refused, so it was not added. Try again with a new code."
                )
            )
        case .code, .request, .declined:
            switch pairing.phase {
            case .starting:
                waiting(Text("Making a code for your new device…"))
            case .started(let started):
                ScrollView {
                    // Copy code and Share hand out the code to type; on S3
                    // the QR code holds the key too, so a device that scans
                    // it asks for none.
                    VStack(spacing: 0) {
                        IosScanCode(
                            Text("Scan or enter the code on the new device."),
                            qr: started.adding.qrText,
                            code: started.adding.code
                        )
                        IosComputerAwayNotice()
                    }
                    .padding(.vertical, ThemeSpace.section)
                    .padding(.horizontal, ThemeSpace.edge)
                }
            case .failed(let error):
                failure(error)
            }
        }
    }
}

extension IosSettingsAddDevice {
    /// A wait in the middle of the sheet, in `words`.
    private func waiting(_ words: Text) -> some View {
        IosSpinner(words)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    /// Why the sheet has no code to show, or can't follow it.
    private func failure(_ error: DisplayError) -> some View {
        IosNotice(failure: error, details: $details)
            .padding(ThemeSpace.edge)
    }
}
