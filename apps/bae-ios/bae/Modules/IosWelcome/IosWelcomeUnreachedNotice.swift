import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// Says that the computer that keeps the code's library does not answer, or
/// that iOS refuses bae the local network, where that computer may be.
struct IosWelcomeUnreachedNotice: View {
    @CountsBody(IosWelcomeUnreachedNotice.self)
    private var countsBody

    let unreached: ComputerUnreached
    /// The attempt goes on by itself once the computer answers.
    var keepsTrying = false

    @Environment(\.openURL)
    private var openURL

    var body: some View {
        IosNotice(
            Text(verbatim: unreached.title),
            subtitle: Text(verbatim: unreached.iosAdvice(keepsTrying: keepsTrying)),
            tone: .warning,
            look: .quiet,
            primary: unreached == .localNetworkOff
                ? IosNoticeButton(label: Text("Open Settings")) { openURL(.appSettings) }
                : nil
        )
        .countsLayout(countsBody)
    }
}

/// Says over the welcome that a saved code's restore did not reach the
/// computer that keeps the library: Try again runs the restore again, and
/// while iOS refuses bae the local network, Open Settings opens bae's page
/// there. Each button but Try again leaves the flow (`onClose`).
struct IosWelcomeUnreachedAlert: View {
    @CountsBody(IosWelcomeUnreachedAlert.self)
    private var countsBody

    let form: BootstrapCodeForm
    let unreached: ComputerUnreached
    let onClose: () -> Void

    @Environment(\.openURL)
    private var openURL

    var body: some View {
        IosAlert(
            unreached.title,
            message: unreached.iosAdvice(keepsTrying: false),
            isPresented: Binding(
                get: { true },
                set: { if !$0, !form.isRunning { onClose() } }
            ),
            buttons: [IosAlertButton(String(localized: "Cancel")), fix]
        )
        .countsLayout(countsBody)
    }

    private var fix: IosAlertButton {
        switch unreached {
        case .noAnswer:
            IosAlertButton(String(localized: "Try again"), preferred: true) {
                form.tryAgain()
            }
        case .localNetworkOff:
            IosAlertButton(String(localized: "Open Settings"), preferred: true) {
                openURL(.appSettings)
            }
        }
    }
}

extension ComputerUnreached {
    /// What to do about it on an iPhone.
    fileprivate func iosAdvice(keepsTrying: Bool) -> String {
        advice(
            keepsTrying: keepsTrying,
            turnOn: String(localized: "Turn on Local Network for bae in Settings.")
        )
    }
}
