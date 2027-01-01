import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI

@testable import ComponentShots
@testable import Fixtures
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import WelcomeScreen
@testable import bae

extension ShotScene {
    /// The welcome window of a Mac with a library that a computer keeps: the
    /// code's screens while that computer is not reached, what the Mac that
    /// keeps a library says before it deletes it, and the details of a library
    /// that another Mac keeps.
    static let keptLibraryWelcomeScenes: [ShotScene] = [
        ShotScene(
            id: "mac.welcome.join.waiting-no-answer",
            size: WelcomeWindow.size,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            ShotStage(
                MacWelcomeWindow {
                    MacWelcomeJoinWaiting(
                        invite: BridgeInviteInfo(
                            metadata: keptMetadata,
                            libraryName: "Home music",
                            inviter: "Ana"
                        ),
                        status: .waitingForApproval(confirmation: "412 778"),
                        steps: nil,
                        error: nil,
                        unreached: .noAnswer,
                        cancellable: false,
                        onCancel: {}
                    )
                }
            )
        },
        ShotScene(
            id: "mac.welcome.add-code.no-answer",
            size: WelcomeWindow.size,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            unreachedCodeStage(localNetworkRefused: false)
        },
        ShotScene(
            id: "mac.welcome.add-code.local-network-off",
            size: WelcomeWindow.size,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            unreachedCodeStage(localNetworkRefused: true)
        },
        ShotScene(
            id: "mac.welcome.delete.kept-here",
            size: WelcomeWindow.size,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            removalAlertStage(homeMusic(keptOn: nil))
        },
        ShotScene(
            id: "mac.welcome.library-details.kept-on",
            size: detailsSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            detailsStage(
                PreviewData.standingSynced,
                of: homeMusic(keptOn: "Ana’s Mac")
            )
        },
    ]

    /// Home music, which the computer `computer` keeps, or this Mac.
    private static func homeMusic(keptOn computer: String?) -> BridgeLibrary {
        var library = PreviewData.homeMusic
        library.state = .openable(storage: .ownComputer(computer: computer))
        library.keptHere = computer == nil
        return library
    }

    /// The code of a library that a computer keeps.
    private static let keptMetadata = BridgeCodeMetadata(
        libraryId: "library-preview",
        memberId: "member-preview",
        provider: .ownComputer,
        location: .ownComputer(computer: nil),
        oauthAccess: nil,
        s3Key: .unused
    )

    private static let keptCode =
        "CVR1UJZDEGXDNCF32EPF3DHODZDOCIS2JHTLGMXGEDN73U55XT"

    /// The Enter code sheet once its restore stopped without reaching the
    /// computer that keeps the library.
    private static func unreachedCodeStage(localNetworkRefused: Bool)
        -> ShotStage
    {
        let host = UnreachedHost(libraries: [])
        let form = BootstrapCodeForm(
            entry: .code,
            decodeCode: { _ in .restore(metadata: keptMetadata) },
            makeBootstrap: {
                host.bootstrap(
                    deviceName: "Preview Device",
                    bugReporter: BugReports(CoreBugReporter())
                )
            },
            unfinishedSetup: { _ in nil },
            unfinishedJoinFor: { _ in nil },
            localNetwork: LocalNetworkAccess(refused: localNetworkRefused),
            bugReporter: BugReports(CoreBugReporter()),
            onLibraryReady: { _, _ in }
        )
        form.acceptCode(keptCode)
        return welcomeSheetStage(
            MacWelcomeAddCodeEntering(form: form, leaving: .constant(false)),
            atRest: true,
            isDrawn: { _ in form.unreached != nil && !form.isRunning }
        )
    }
}

/// A host whose restore ends at once without reaching the computer that keeps
/// the library.
private final class UnreachedHost: FakeBridgeHost, @unchecked Sendable {
    override func restoreFromCode(
        code: String,
        credentials: BridgeS3Credentials?,
        deviceName: String,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation
    ) async throws -> BridgeBootstrapResult {
        throw BridgeError.Diagnostic(
            category: .storage(failure: .computerNotReached),
            detail: "no address of the computer answered"
        )
    }
}
