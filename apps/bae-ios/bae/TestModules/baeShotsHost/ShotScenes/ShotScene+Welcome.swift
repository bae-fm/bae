import BaeKit
import FakeCore
import SwiftUI

@testable import IosComponents
@testable import IosServices
@testable import IosWelcome
@testable import ShotsHarness

extension ShotScene {
    /// The welcome (`ios.welcome.<board>`): its first screen over this
    /// iPhone's libraries and the questions and failures over it, the
    /// screens of opening, resetting and removing, and the flows a code
    /// starts. A scene of a board that a tap opens, such as a row's More
    /// menu or the Add library sheet, names the element it taps, and a
    /// scene of a board behind a menu's item, such as a library's details,
    /// names the menu and then the item.
    static let welcomeScenes: [ShotScene] = [
        ShotScene(id: "ios.welcome.libraries") {
            ShotWelcome().firstScreen()
        },
        ShotScene(id: "ios.welcome.add-library", touches: "Add library") {
            ShotWelcome().firstScreen()
        },
        ShotScene(id: "ios.welcome.library-menu", touches: "Options for Home music") {
            ShotWelcome().firstScreen()
        },
        ShotScene(
            id: "ios.welcome.library-details",
            touches: ["Options for Home music", "Details…"]
        ) {
            ShotWelcome().firstScreen()
        },
        ShotScene(
            id: "ios.welcome.library-details.unsent-changes",
            touches: ["Options for Home music", "Details…"]
        ) {
            ShotWelcome(standing: BoardWelcome.standing(unsent: true)).firstScreen()
        },
        ShotScene(
            id: "ios.welcome.library-details.kept-on",
            touches: ["Options for Home music", "Details…"]
        ) {
            ShotWelcome(libraries: [BoardWelcome.keptHomeMusic, BoardWelcome.odilesRecords])
                .firstScreen()
        },
        ShotScene(id: "ios.welcome.libraries.none") {
            ShotWelcome(libraries: []).firstScreen()
        },
        ShotScene(id: "ios.welcome.libraries.damaged-join") {
            ShotWelcome(unreadableInstallation: BoardWelcome.unreadableInstallationId)
                .firstScreen()
        },
        ShotScene(id: "ios.welcome.libraries.discard-join", touches: "Discard…") {
            ShotWelcome(unreadableInstallation: BoardWelcome.unreadableInstallationId)
                .firstScreen()
        },
        ShotScene(id: "ios.welcome.libraries.unreadable") {
            ShotWelcome(libraries: BoardWelcome.libraries + [BoardWelcome.nameUnreadable])
                .firstScreen()
        },
        ShotScene(id: "ios.welcome.libraries.saved-codes") {
            ShotWelcome(savedCodes: BoardWelcome.savedCodes).firstScreen()
        },
        ShotScene(id: "ios.welcome.saved-code.delete", touches: ["Options for Garden", "Delete…"]) {
            ShotWelcome(savedCodes: BoardWelcome.savedCodes).firstScreen()
        },
        ShotScene(id: "ios.welcome.remove") {
            ShotWelcome().firstScreen(removalRequest: BoardWelcome.homeMusic.id)
        },
        ShotScene(id: "ios.welcome.remove.unsent-changes") {
            ShotWelcome(unsent: .success(true))
                .firstScreen(removalRequest: BoardWelcome.homeMusic.id)
        },
        ShotScene(id: "ios.welcome.remove.failed") {
            ShotWelcome(
                unsent: .failure(
                    BridgeError.Diagnostic(
                        category: .network,
                        detail: "connection to the storage endpoint timed out"
                    )
                )
            )
            .firstScreen(removalRequest: BoardWelcome.homeMusic.id)
        },
        ShotScene(id: "ios.welcome.remove.removing") {
            let shot = ShotWelcome()
            shot.startRemoving(
                BoardWelcome.homeMusic,
                at: BridgeClosingProgress(
                    step: .leavingLibrary,
                    key: "core.library.closing_step.leaving_library",
                    fraction: nil
                )
            )
            return shot.firstScreen()
        },
        ShotScene(id: "ios.welcome.opening.finding-libraries") {
            ShotWelcome().stage(LoadingScreen(work: .findingLibraries))
        },
        ShotScene(id: "ios.welcome.opening.steps") {
            ShotWelcome()
                .stage(
                    StepsScreen(
                        steps: BoardWelcome.openSteps(
                            BridgeOpenProgress(
                                step: .rebuilding,
                                key: "core.library.open_step.rebuilding",
                                done: 9,
                                total: 20,
                                fraction: 0.45
                            )
                        ),
                        title: LoadingWork.opening.title
                    )
                )
        },
        // An open whose step has nothing to count: its bar moves without
        // a count.
        ShotScene(id: "ios.welcome.opening.uncounted") {
            ShotWelcome()
                .stage(
                    StepsScreen(
                        steps: BoardWelcome.openSteps(
                            BridgeOpenProgress(
                                step: .migrating,
                                key: "core.library.open_step.migrating",
                                done: 0,
                                total: 0,
                                fraction: nil
                            )
                        ),
                        title: LoadingWork.opening.title
                    )
                )
        },
        ShotScene(id: "ios.welcome.opening.resetting") {
            ShotWelcome()
                .stage(
                    ResettingScreen(
                        from: .cloud,
                        status: .loading,
                        steps: BoardWelcome.loadingSteps(done: 5)
                    )
                )
        },
        ShotScene(id: "ios.welcome.opening.damaged") {
            ShotWelcome()
                .stage(
                    IosWelcomeReset(
                        libraryId: BoardWelcome.homeMusic.id,
                        from: .cloud,
                        failure: ScreenFailure(
                            step: .libraryOpen(libraryId: BoardWelcome.homeMusic.id),
                            error: shown(
                                BridgeError.Diagnostic(
                                    category: .databaseDamaged,
                                    detail: "database disk image is malformed"
                                )
                            )
                        ),
                        prepare: { throw UnpreparedReset() },
                        onReset: { _, _ in },
                        onSignIn: { _, _ in }
                    )
                )
        },
        ShotScene(id: "ios.welcome.opening.damaged-kept-on") {
            ShotWelcome()
                .stage(
                    IosWelcomeReset(
                        libraryId: BoardWelcome.homeMusic.id,
                        from: BoardWelcome.keptOn,
                        failure: ScreenFailure(
                            step: .libraryOpen(libraryId: BoardWelcome.homeMusic.id),
                            error: shown(
                                BridgeError.Diagnostic(
                                    category: .databaseDamaged,
                                    detail: "database disk image is malformed"
                                )
                            )
                        ),
                        prepare: { throw UnpreparedReset() },
                        onReset: { _, _ in },
                        onSignIn: { _, _ in }
                    )
                )
        },
        ShotScene(id: "ios.welcome.opening.failed") {
            ShotWelcome()
                .stage(
                    IosWelcomeOpeningFailed(
                        failure: ScreenFailure(
                            step: .libraryOpen(libraryId: BoardWelcome.homeMusic.id),
                            error: shown(
                                BridgeError.Diagnostic(
                                    category: .network,
                                    detail: "connection to the storage endpoint timed out"
                                )
                            )
                        ),
                        onRetry: {}
                    )
                )
        },
        ShotScene(id: "ios.welcome.opening.start-failed") {
            ShotWelcome()
                .stage(
                    IosWelcomeOpeningFailed(
                        failure: ScreenFailure(
                            step: .startup,
                            error: shown(
                                BridgeError.Diagnostic(
                                    category: .database,
                                    detail: "the application folder could not be opened"
                                )
                            )
                        ),
                        onRetry: {}
                    )
                )
        },
        ShotScene(id: "ios.welcome.reset.offered") {
            ShotWelcome()
                .stage(
                    IosWelcomeReset(
                        libraryId: BoardWelcome.homeMusic.id,
                        from: .cloud,
                        failure: nil,
                        prepare: { throw UnpreparedReset() },
                        onReset: { _, _ in },
                        onSignIn: { _, _ in }
                    )
                )
        },
        ShotScene(id: "ios.welcome.reset.offered-kept-on") {
            ShotWelcome()
                .stage(
                    IosWelcomeReset(
                        libraryId: BoardWelcome.homeMusic.id,
                        from: BoardWelcome.keptOn,
                        failure: nil,
                        prepare: { throw UnpreparedReset() },
                        onReset: { _, _ in },
                        onSignIn: { _, _ in }
                    )
                )
        },
        ShotScene(id: "ios.welcome.reset.confirm", touches: "Reset from cloud…") {
            ShotWelcome()
                .stage(
                    IosWelcomeReset(
                        libraryId: BoardWelcome.resetLibraryId,
                        from: .cloud,
                        failure: nil,
                        prepare: {
                            try FakeBridgeHost()
                                .prepareDeviceReset(
                                    libraryId: BoardWelcome.resetLibraryId,
                                    deviceName: "iPhone"
                                )
                        },
                        onReset: { _, _ in },
                        onSignIn: { _, _ in }
                    )
                )
        },
        ShotScene(id: "ios.welcome.reset.confirm-kept-on", touches: "Reset from Ana’s Mac…") {
            ShotWelcome()
                .stage(
                    IosWelcomeReset(
                        libraryId: BoardWelcome.resetLibraryId,
                        from: BoardWelcome.keptOn,
                        failure: nil,
                        prepare: {
                            try FakeBridgeHost()
                                .prepareDeviceReset(
                                    libraryId: BoardWelcome.resetLibraryId,
                                    deviceName: "iPhone"
                                )
                        },
                        onReset: { _, _ in },
                        onSignIn: { _, _ in }
                    )
                )
        },
        ShotScene(id: "ios.welcome.reset.unfinished") {
            ShotWelcome()
                .stage(
                    IosWelcomeResetUnfinished(
                        from: .cloud,
                        failure: nil,
                        onFinish: {},
                        onSignIn: { _ in }
                    )
                )
        },
        ShotScene(id: "ios.welcome.reset.unfinished-kept-on") {
            ShotWelcome()
                .stage(
                    IosWelcomeResetUnfinished(
                        from: BoardWelcome.keptOn,
                        failure: nil,
                        onFinish: {},
                        onSignIn: { _ in }
                    )
                )
        },
        ShotScene(id: "ios.welcome.reset.sign-in-refused") {
            ShotWelcome()
                .stage(
                    IosWelcomeReset(
                        libraryId: BoardWelcome.homeMusic.id,
                        from: .cloud,
                        failure: refusedReset,
                        prepare: { throw UnpreparedReset() },
                        onReset: { _, _ in },
                        onSignIn: { _, _ in }
                    )
                )
        },
        ShotScene(id: "ios.welcome.reset.unfinished-sign-in-refused") {
            ShotWelcome()
                .stage(
                    IosWelcomeResetUnfinished(
                        from: .cloud,
                        failure: refusedReset,
                        onFinish: {},
                        onSignIn: { _ in }
                    )
                )
        },
        ShotScene(id: "ios.welcome.join.name") {
            ShotWelcome()
                .stage(
                    IosWelcomeJoinName(
                        libraryName: BoardWelcome.invite.libraryName,
                        name: .constant(""),
                        error: nil,
                        canJoin: false,
                        onJoin: {},
                        onBack: {}
                    ),
                    isDrawn: { $0.windowHoldsFocus }
                )
        },
        ShotScene(id: "ios.welcome.join.waiting") {
            ShotWelcome()
                .stage(
                    IosWelcomeJoinWaiting(
                        invite: BoardWelcome.invite,
                        status: .waitingForApproval(confirmation: BoardWelcome.confirmation),
                        steps: nil,
                        error: nil,
                        cancellable: false,
                        onCancel: {},
                        onBack: {}
                    )
                )
        },
        ShotScene(id: "ios.welcome.join.waiting-no-answer") {
            ShotWelcome()
                .stage(
                    IosWelcomeJoinWaiting(
                        invite: BoardWelcome.keptInvite,
                        status: .waitingForApproval(confirmation: BoardWelcome.confirmation),
                        steps: nil,
                        error: nil,
                        unreached: .noAnswer,
                        cancellable: false,
                        onCancel: {},
                        onBack: {}
                    )
                )
        },
        ShotScene(id: "ios.welcome.join.ended") {
            ShotWelcome()
                .stage(
                    IosWelcomeJoinEnded(inviter: BoardWelcome.invite.inviter, onOK: {})
                )
        },
        ShotScene(id: "ios.welcome.add-this-device.waiting") {
            ShotWelcome()
                .stage(
                    IosWelcomeAddThisDeviceWaiting(
                        status: .waitingForApproval(confirmation: BoardWelcome.confirmation),
                        steps: nil,
                        cancellable: false,
                        onCancel: {},
                        onBack: {}
                    )
                )
        },
        ShotScene(id: "ios.welcome.add-this-device.ended") {
            ShotWelcome().stage(IosWelcomeAddThisDeviceEnded(onOK: {}))
        },
        ShotScene(id: "ios.welcome.add-code.adding") {
            ShotWelcome()
                .stage(
                    IosWelcomeAddCodeAdding(
                        status: .loading,
                        openSteps: nil,
                        steps: BoardWelcome.loadingSteps(done: 3),
                        cancellable: true,
                        onCancel: {}
                    )
                )
        },
        ShotScene(id: "ios.welcome.add-code.scanning") {
            let shot = ShotWelcome(libraries: [])
            return shot.codeEntry(shot.codeForm(), scanner: ScannerCamera.none)
        },
        ShotScene(id: "ios.welcome.add-code.entering") {
            let shot = ShotWelcome(libraries: [])
            let form = shot.codeForm()
            form.edit(code: BoardWelcome.restoreCode)
            return shot.codeEntry(form, isDrawn: { $0.windowHoldsFocus })
        },
        ShotScene(id: "ios.welcome.add-code.no-answer") {
            unreachedCode(localNetworkRefused: false)
        },
        ShotScene(id: "ios.welcome.add-code.local-network-off") {
            unreachedCode(localNetworkRefused: true)
        },
        ShotScene(id: "ios.welcome.add-code.s3-key-needed") {
            let shot = ShotWelcome(libraries: [])
            let form = shot.codeForm(reading: BoardWelcome.s3RestoreCode)
            form.acceptCode(BoardWelcome.restoreCode)
            form.accessKey = "AKIA4EXAMPLE"
            return shot.codeEntry(form, isDrawn: { $0.windowHoldsFocus })
        },
    ]

    /// Enter code after a restore that did not reach the computer that keeps
    /// the library, whose code stays in the field.
    private static func unreachedCode(localNetworkRefused: Bool) -> ShotStage {
        let shot = ShotWelcome(libraries: [])
        let form = shot.codeForm(
            reading: .restore(metadata: BoardWelcome.keptMetadata),
            restoringOver: UnreachedHost(libraries: []),
            localNetworkRefused: localNetworkRefused
        )
        form.acceptCode(BoardWelcome.restoreCode)
        return shot.codeEntry(
            form,
            isDrawn: { _ in form.unreached != nil && !form.isRunning }
        )
    }

    /// A reset that failed because Dropbox refused the saved sign-in.
    private static var refusedReset: ScreenFailure? {
        ScreenFailure(
            resetFrom: .cloud,
            failedWith: BridgeError.Diagnostic(
                category: .signedOut(provider: .dropbox),
                detail: "Dropbox refused the saved sign-in"
            ),
            notice: nil
        )
    }

    /// How the app shows `error`, which a scene's failure carries.
    private static func shown(_ error: BridgeError) -> DisplayError {
        guard let shown = DisplayError(error) else {
            preconditionFailure("a scene's failure is no cancellation")
        }
        return shown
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

/// A reset a scene shows offered, which no scene starts.
private struct UnpreparedReset: Error {}
