import BaeKit
import SwiftUI

extension View {
    /// Add device over this screen while `pairing` is open: the Add a device
    /// sheet, which gives way to an alert while a new device's request
    /// waits for the person's decision.
    func addDeviceSheet(_ pairing: AddDevicePairing) -> some View {
        modifier(AddDeviceSheetModifier(pairing: pairing))
    }
}

/// Add device's sheet and its request's alert, by where the pairing is. A
/// declined request closes Add device.
private struct AddDeviceSheetModifier: ViewModifier {
    let pairing: AddDevicePairing

    @Environment(MembershipStore.self)
    private var store
    @Environment(Sync.self)
    private var sync

    func body(content: Content) -> some View {
        let face = pairing.face(in: store)
        content
            .sheet(
                isPresented: Binding(
                    get: { pairing.isOpen && !face.isRequest },
                    set: { shown in
                        // The sheet also goes while the request's alert
                        // shows; only the person closes Add device.
                        if !shown, !pairing.face(in: store).isRequest {
                            pairing.close()
                        }
                    }
                )
            ) {
                AddDeviceSheet(pairing: pairing)
                    .presentationDetents([.height(AddDeviceSheet.height)])
            }
            .overlay {
                if pairing.isOpen,
                    case .request(let deviceName, let confirmation) = face,
                    case .waiting(let request?)? = store.addDeviceStatus
                {
                    IosAlert(
                        Text("\(deviceName) wants to join"),
                        message: Text("Add it if its screen shows this code:"),
                        // The alert stays until the pairing's status moves on
                        // from the request.
                        isPresented: .constant(true),
                        buttons: [
                            IosAlertButton(Text("Decline")) {
                                pairing.decide(request, with: sync.addDevice.decline)
                            },
                            IosAlertButton(Text("Add"), preferred: true) {
                                pairing.decide(request, with: sync.addDevice.approve)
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

/// The Add a device sheet, with Done: a spinner while bae makes the code;
/// then the code to scan, with Copy code and Share, which hand out the code
/// to type; "Adding <name>…" once the person added a new device, then that
/// it was added; or that the code ended or the request was refused.
struct AddDeviceSheet: View {
    let pairing: AddDevicePairing

    @Environment(MembershipStore.self)
    private var store

    /// The sheet's height, as the board draws it.
    static let height: CGFloat = 520

    var body: some View {
        IosSheet(Text("Add a device"), end: .done) {
            content
        }
    }

    @ViewBuilder
    private var content: some View {
        switch pairing.face(in: store) {
        case .added(let name):
            IosContentUnavailable(Text("\(name) added"))
        case .adding(let name):
            waiting(Text("Adding \(name)…"))
        case .expired, .forgotten:
            IosContentUnavailable(
                Text("This code has ended. Choose Add device again for a new one.")
            )
        case .refused:
            IosContentUnavailable(
                Text(
                    "The new device’s request was refused, so it was not added. Try again with a new code."
                )
            )
        case .code, .request, .declined:
            switch pairing.started {
            case nil:
                waiting(Text("Making a code for your new device…"))
            case .success(let adding):
                ScrollView {
                    // Copy code and Share hand out the code to type; on S3
                    // the QR code holds the key too, so a device that scans
                    // it asks for none.
                    IosScanCode(
                        Text("Scan or enter the code on the new device."),
                        qr: adding.qrText
                    ) {
                        IosButton(Text("Copy code"), icon: "doc.on.doc", kind: .plain) {
                            Pasteboard.copy(adding.code)
                        }
                        ShareLink(item: adding.code) {
                            IosButtonLabel(Text("Share"), icon: "square.and.arrow.up")
                        }
                        .iosButtonStyle(.plain)
                    }
                    .padding(.vertical, ThemeSpace.section)
                    .padding(.horizontal, ThemeSpace.edge)
                }
            case .failure(let error):
                IosNotice(Text(verbatim: error.line), tone: .danger)
                    .padding(ThemeSpace.edge)
            }
        }
    }
}

extension AddDeviceSheet {
    /// A wait in the middle of the sheet, in `words`.
    private func waiting(_ words: Text) -> some View {
        IosSpinner(words)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

extension AddDeviceFace {
    /// Whether a new device's request waits for the person's decision.
    fileprivate var isRequest: Bool {
        if case .request = self { return true }
        return false
    }
}
