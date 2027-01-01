import AVFoundation
import BaeKit
import BaeKitServices
import BaeKitViews
import IosLibrary
import IosServices
import IosSession
import IosWelcome
import SwiftUI

/// The app's one window: a call in flight with its steps, the welcome, the
/// open library, a screen that recovers a library, or what stopped the
/// launch. Every screen but the open library lists what launch found wrong
/// above it; the open library lists it in its Activity sheet.
public struct ContentView: View {
    @CountsBody(ContentView.self)
    private var countsBody

    let holder: AppSessionHolder

    @State
    private var problemDetails: DisplayError?

    public init(holder: AppSessionHolder) {
        self.holder = holder
    }

    public var body: some View {
        services {
            VStack(spacing: 0) {
                if holder.displayedLibrary == nil {
                    let problems = holder.launchProblems.problems
                    if !problems.isEmpty {
                        IosWelcome.LaunchProblemNotices(problems: problems) {
                            problemDetails = $0
                        }
                    }
                }
                screen
            }
            .background(Theme.background)
            .failureAlert($problemDetails)
            .failureAlert(closeFailure)
        }
        .environment(\.launchProblems, holder.launchProblems)
        .task { await holder.start() }
        .countsLayout(countsBody)
    }

    /// Why closing a library failed, over the screen that followed the
    /// close.
    private var closeFailure: Binding<DisplayError?> {
        Binding(
            get: { holder.closeFailure },
            set: { holder.closeFailure = $0 }
        )
    }

    /// `content` with what the welcome and the Libraries screen read, once
    /// launch brought the host up.
    @ViewBuilder
    private func services(@ViewBuilder _ content: () -> some View) -> some View {
        if let ready = holder.ready {
            content()
                .launchEnvironment(.init(ready: ready, bugReports: holder.bugReports))
        }
        else {
            content()
        }
    }

    /// The holder's screen. While no library is open, one
    /// `WelcomeListingsScope` is around the screens, so a welcome that comes
    /// back starts with the lists that the one before it read. A library that
    /// opens ends them.
    @ViewBuilder
    private var screen: some View {
        if holder.displayedLibrary == nil {
            WelcomeListingsScope { currentScreen }
        }
        else {
            currentScreen
        }
    }

    @ViewBuilder
    private var currentScreen: some View {
        switch holder.screen {
        case .loading(let work):
            LoadingScreen(work: work)
        case .opening(let progress):
            StepsScreen(steps: progress.steps, title: LoadingWork.opening.title)
        case .closing(let steps, let work):
            StepsScreen(steps: steps.steps, title: work.title)
        case .finishingRemovals(let steps):
            StepsScreen(steps: steps.steps, title: LoadingWork.removing.title)
        case .resetting(let reset):
            ResettingScreenContainer(reset: reset)
        case .onboarding:
            WelcomeScreen(
                takeRemovalRequest: holder.takeRemovalRequest,
                onLibraryReady: { library, warning in
                    holder.openBootstrapped(library, warning: warning, notice: nil)
                },
                onOpen: { holder.openListed($0) },
                onFilesRemain: { holder.showRemovalIncomplete($0) },
                findCamera: { AVCaptureDevice.default(for: .video) }
            )
        case .libraryOpen(let service):
            LibraryOpenScreen(
                service: service,
                animatesFullPlayer: holder.animatesFullPlayer,
                browse: LibraryBrowse()
            )
            .id(ObjectIdentifier(service))
        case .recovery(let recovery):
            RecoveryScreen(recovery: recovery, holder: holder)
                .id(recovery.libraryId)
        case .removalIncomplete(let error, let canRetry):
            RemovalIncompleteScreen(error: error, canRetry: canRetry) {
                holder.runCommand { await holder.retryRemoval() }
            }
        case .failed(let failure):
            IosWelcomeOpeningFailed(failure: failure) { holder.retry(failure) }
        }
    }
}

/// The screen that recovers a library that didn't open or can't sync, with
/// its one call.
private struct RecoveryScreen: View {
    @CountsBody(RecoveryScreen.self)
    private var countsBody

    let recovery: Recovery
    let holder: AppSessionHolder

    @Environment(LibrarySetup.self)
    private var setup

    var body: some View {
        Group {
            switch recovery {
            case .resetOffered(let libraryId, let failure):
                IosWelcomeReset(
                    libraryId: libraryId,
                    failure: failure,
                    prepare: { try holder.prepareDeviceReset(libraryId) },
                    onReset: { reset, notice in
                        holder.runCommand {
                            await holder.resetDevice(libraryId, reset: reset, notice: notice)
                        }
                    },
                    onSignIn: { reset, failure in
                        holder.runCommand {
                            await holder.resetDeviceSignedIn(
                                libraryId,
                                reset: reset,
                                after: failure
                            )
                        }
                    }
                )
                // The board draws no back button; the edge swipe leaves without
                // resetting, as Back does on Android.
                .iosBack(holder.leaveRecovery)
            case .restoreOffered(let libraryId, let home):
                RestoreOverScreen(
                    form: form(.restoreOver(libraryId: libraryId)),
                    title: String(localized: "Restore this library"),
                    message: home.restoreWarning,
                    // Going back opens the library again as it was.
                    onBack: { holder.openLibrary(libraryId) }
                )
            case .resetUnfinished(let libraryId, let failure):
                IosWelcomeResetUnfinished(
                    failure: failure,
                    onFinish: {
                        holder.runCommand { await holder.finishReset(libraryId) }
                    },
                    onSignIn: { failure in
                        holder.runCommand {
                            await holder.finishResetSignedIn(libraryId, after: failure)
                        }
                    }
                )
                .iosBack(holder.leaveRecovery)
            case .restoreUnfinished(let libraryId):
                RestoreOverScreen(
                    form: form(.finishRestore(libraryId: libraryId)),
                    title: String(localized: "Finish restoring this library"),
                    message: localizedCoreString(bridgeRecoveryLines().restoreUnfinished),
                    // The library opens only once the restore finishes, so going
                    // back leaves it waiting.
                    onBack: holder.leaveRecovery
                )
            case .deletionUnfinished(let libraryId, let failure):
                DeletionUnfinishedScreen(
                    failure: failure,
                    onFinish: {
                        holder.runCommand { await holder.finishDeletion(libraryId) }
                    },
                    onLeave: holder.leaveRecovery
                )
            }
        }
        .countsLayout(countsBody)
    }

    private func form(_ entry: BootstrapCodeForm.Entry) -> BootstrapCodeForm {
        setup.bootstrapForm(entry: entry) { library, warning in
            holder.openBootstrapped(library, warning: warning, notice: nil)
        }
    }
}

extension LibraryHome {
    /// What restoring a library kept here over this iPhone's copy does.
    fileprivate var restoreWarning: String {
        switch self {
        case .computer(let name):
            String(
                localized:
                    "Restoring loads the library from \(name) again with your current restore code, and discards edits on this device that have not synced."
            )
        case .cloud, .thisComputer:
            localizedCoreString("core.sync.restore_device.warning")
        }
    }
}
