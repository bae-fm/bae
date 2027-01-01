import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SettingsWindow
import SwiftUI

/// Says that the computer that keeps the code's library does not answer, or
/// that the system refuses bae the local network, where that computer may be.
struct MacWelcomeUnreachedNotice: View {
    @CountsBody(MacWelcomeUnreachedNotice.self)
    private var countsBody

    let unreached: ComputerUnreached
    /// The attempt goes on by itself once the computer answers. Its step
    /// centers what it shows, so the notice is as wide as its words.
    var keepsTrying = false

    @Environment(\.openURL)
    private var openURL
    /// Why System Settings did not open.
    @State
    private var openingFailure: DisplayError?

    var body: some View {
        Group {
            if keepsTrying {
                ViewThatFits(in: .horizontal) {
                    notices.fixedSize(horizontal: true, vertical: false)
                    notices
                }
            }
            else {
                notices
            }
        }
        .countsLayout(countsBody)
    }

    private var notices: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            switch unreached {
            case .noAnswer:
                notice(
                    String(
                        localized:
                            "The computer that keeps this library does not answer"
                    ),
                    advice: [
                        String(
                            localized:
                                "Check that it is awake and that the library is open there in bae."
                        ),
                        keepsTrying
                            ? String(localized: "bae keeps trying.") : nil,
                    ]
                )
            case .localNetworkOff:
                notice(
                    String(localized: "bae cannot use your local network"),
                    advice: [
                        String(
                            localized:
                                "The computer that keeps this library may be on it."
                        ),
                        String(
                            localized:
                                "Turn on Local Network for bae in System Settings."
                        ),
                    ],
                    action: ErrorAction("Open System Settings…") {
                        SystemSettingsPage.localNetwork.open(openURL) {
                            openingFailure = $0
                        }
                    }
                )
            }
            if let openingFailure {
                MacNotice(error: openingFailure)
            }
        }
    }

    private func notice(
        _ title: String,
        advice: [String?],
        action: ErrorAction? = nil
    ) -> some View {
        MacNotice(
            title: title,
            advice: advice.compactMap { $0 }.joined(separator: " "),
            error: nil,
            tone: .warning,
            look: .quiet,
            action: action,
            buttons: .below
        )
    }
}

/// Why the code's last attempt stopped: that it did not reach the computer that
/// keeps the library, or else its error.
struct MacWelcomeAttemptFailure: View {
    @CountsBody(MacWelcomeAttemptFailure.self)
    private var countsBody

    let form: BootstrapCodeForm

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if let unreached = form.unreached {
            MacWelcomeUnreachedNotice(unreached: unreached)
        }
        else if let error = form.error {
            MacNotice(error: error)
        }
    }
}
