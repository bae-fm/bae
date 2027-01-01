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
    /// The attempt goes on by itself once the computer answers.
    var keepsTrying = false
    /// The step around the notice centers what it shows, so the notice is as
    /// wide as its words.
    var isCentered = false

    @Environment(\.openURL)
    private var openURL
    /// Why System Settings did not open.
    @State
    private var openingFailure: DisplayError?

    var body: some View {
        Group {
            if isCentered {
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
            MacNotice(
                title: unreached.title,
                advice: unreached.advice(
                    keepsTrying: keepsTrying,
                    turnOn: String(
                        localized:
                            "Turn on Local Network for bae in System Settings."
                    )
                ),
                error: nil,
                tone: .warning,
                look: .quiet,
                action: action,
                buttons: .below
            )
            if let openingFailure {
                MacNotice(error: openingFailure)
            }
        }
    }

    private var action: ErrorAction? {
        switch unreached {
        case .noAnswer: nil
        case .localNetworkOff:
            ErrorAction("Open System Settings…") {
                SystemSettingsPage.localNetwork.open(openURL) {
                    openingFailure = $0
                }
            }
        }
    }
}

/// Why the code's last attempt stopped: that it did not reach the computer that
/// keeps the library, or else its error.
struct MacWelcomeAttemptFailure: View {
    @CountsBody(MacWelcomeAttemptFailure.self)
    private var countsBody

    let form: BootstrapCodeForm
    /// The step around the failure centers what it shows.
    var isCentered = false

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if let unreached = form.unreached {
            MacWelcomeUnreachedNotice(
                unreached: unreached,
                isCentered: isCentered
            )
        }
        else if let error = form.error {
            MacNotice(error: error)
        }
    }
}
