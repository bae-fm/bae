import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosSyncStatus` signed out of S3: in its tone and with none; with its
    /// cause; waiting, with the countdown under the cause; with its fix; with no
    /// answer from the computer that keeps the library;
    /// with when it last synced; and synced, in the success tone.
    static let iosSyncStatusScenes: [ShotScene] = [
        component("ios.component.sync-status.status") {
            IosSyncStatus(signedOut, tone: .warning)
        },
        component("ios.component.sync-status.no-tone") {
            IosSyncStatus(signedOut)
        },
        component("ios.component.sync-status.cause") {
            IosSyncStatus(
                signedOut,
                tone: .warning,
                cause: Text(verbatim: "Your changes stay on this device.")
            )
        },
        component("ios.component.sync-status.countdown") {
            IosSyncStatus(
                Text(verbatim: "Waiting to sync"),
                tone: .warning,
                cause: Text(verbatim: "Dropbox asked bae to slow down."),
                countdown: BridgeCountdown(
                    key: "core.sync.cause.provider_wait.countdown",
                    until: BaeShotLook.clock.addingTimeInterval(42)
                )
            )
        },
        component("ios.component.sync-status.fix") {
            IosSyncStatus(
                signedOut,
                tone: .warning,
                fix: IosSyncFix(label: Text(verbatim: "Sign in to S3"), action: {})
            )
        },
        component("ios.component.sync-status.no-answer") {
            IosSyncStatus(
                Text(verbatim: "Waiting for Ana’s Mac"),
                cause: Text(
                    verbatim:
                        "Ana’s Mac has not answered since 2:14 PM. Check that it is awake and that this library is open there in bae. Until it answers, this device plays what it has."
                ),
                fix: IosSyncFix(label: Text(verbatim: "Retry now"), action: {})
            )
        },
        component("ios.component.sync-status.last-synced") {
            IosSyncStatus(signedOut, tone: .warning, lastSynced: Text(verbatim: "3 days ago"))
        },
        component("ios.component.sync-status.tone-success") {
            IosSyncStatus(signedOut, tone: .success)
        },
    ]

    private static var signedOut: Text { Text(verbatim: "Signed out of S3") }
}
