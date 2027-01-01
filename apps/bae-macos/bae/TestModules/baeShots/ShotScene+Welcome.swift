import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import ComponentShots
@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness
@testable import WelcomeScreen
@testable import bae

extension ShotScene {
    /// The welcome window over this Mac's libraries or none, and the
    /// details, alerts, code sheets and steps that appear in it.
    static var welcomeScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.welcome.libraries",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                welcomeStage(libraries: PreviewData.boardLibraries)
            },
            ShotScene(
                id: "mac.welcome.libraries.none",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                welcomeStage(libraries: [])
            },
            ShotScene(
                id: "mac.welcome.libraries.unreadable",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                welcomeStage(
                    libraries: PreviewData.boardLibraries + [
                        unreadableLibrary
                    ]
                )
            },
            ShotScene(
                id: "mac.welcome.libraries.discard-join",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                overWelcomeStage(
                    libraries: PreviewData.boardLibraries,
                    unreadableInstallation: PreviewData.unreadableInstallationId
                ) { window in
                    OverWindow.alert(
                        InstallationDiscardAlert.confirmation,
                        over: window
                    )
                }
                .awaitingAlert()
            },
            ShotScene(
                id: "mac.welcome.add-library",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                overWelcomeStage { window in
                    OverWindow.menu(
                        MacMenuInPlace {
                            MacWelcomeLibraryList.addLibraryEntries(
                                onCreate: {},
                                onScanCode: {},
                                onEnterCode: {}
                            )
                        },
                        topTrailing: CGPoint(x: 135, y: 452),
                        over: window
                    )
                }
            },
            ShotScene(
                id: "mac.welcome.library-menu",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                overWelcomeStage { window in
                    OverWindow.menu(
                        MacMenuInPlace {
                            LibraryRow.menuEntries(
                                of: PreviewData.homeMusic,
                                deleteDisabled: false,
                                actions: LibraryRow.MenuActions(
                                    details: {},
                                    finish: { _, _ in },
                                    finishRemoving: { _ in },
                                    remove: { _ in }
                                )
                            )
                        },
                        topTrailing: CGPoint(x: 135, y: 354),
                        over: window
                    )
                }
            },
            ShotScene(
                id: "mac.welcome.opening.uncounted",
                size: loadingSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow(size: loadingSize) {
                        MacWelcomeOpening<BridgeOpenProgress>(
                            title: AppScreen.LoadingWork.opening.title,
                            leading: nil,
                            opening:
                                LatestStream.openProgress(
                                    holding: BridgeOpenProgress(
                                        step: .migrating,
                                        key: "core.library.open_step.migrating",
                                        done: 0,
                                        total: 0,
                                        fraction: nil
                                    )
                                )
                                .only,
                            reset: nil
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.libraries.damaged-join",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                welcomeStage(
                    libraries: PreviewData.boardLibraries,
                    unreadableInstallation: PreviewData.unreadableInstallationId
                )
            },
            ShotScene(
                id: "mac.welcome.opening.failed",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                welcomeStage(
                    libraries: PreviewData.boardLibraries,
                    loadError: LoadError(
                        .libraryOpen(
                            libraryId: PreviewData.homeMusic.id,
                            resetFrom: .cloud
                        ),
                        PreviewData.displayErrorWithDetail
                    )
                )
            },
            ShotScene(
                id: "mac.welcome.opening.failed-kept-on",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                welcomeStage(
                    libraries: PreviewData.boardLibraries,
                    loadError: LoadError(
                        .libraryOpen(
                            libraryId: PreviewData.homeMusic.id,
                            resetFrom: ShotScenes.anasMac
                        ),
                        PreviewData.displayErrorWithDetail
                    )
                )
            },
            ShotScene(
                id: "mac.welcome.libraries.saved-codes",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                welcomeStage(
                    libraries: PreviewData.boardLibraries,
                    savedCodes: savedCodes
                )
            },
            ShotScene(
                id: "mac.welcome.library-details",
                size: detailsSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                detailsStage(PreviewData.standingSynced)
            },
            ShotScene(
                id: "mac.welcome.library-details.unsent-changes",
                size: detailsSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                detailsStage(PreviewData.standingUnsent)
            },
            ShotScene(
                id: "mac.welcome.delete-never-synced",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                removalAlertStage(PreviewData.odilesRecords)
            },
            ShotScene(
                id: "mac.welcome.remove",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                removalAlertStage(PreviewData.homeMusic)
            },
            ShotScene(
                id: "mac.welcome.remove.unsent-changes",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                removalAlertStage(
                    PreviewData.homeMusic,
                    losing: .counted(holdsUnsent: true)
                )
            },
            ShotScene(
                id: "mac.welcome.remove.removing",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                let reads = WelcomeReads(libraries: PreviewData.boardLibraries)
                let removals = PreviewData.welcomeRemovals(
                    stoppedAt: BridgeClosingProgress(
                        step: .leavingLibrary,
                        key: "core.library.closing_step.leaving_library",
                        fraction: nil
                    )
                )
                removals.remove(
                    closedLibrary: PreviewData.homeMusic,
                    losing: .counted(holdsUnsent: false)
                )
                return ShotStage(
                    ShotScenes.welcome(
                        initialMode: .choose,
                        setup: reads.setup,
                        removals: removals
                    ),
                    drawnAfter: reads.pending
                )
            },
            ShotScene(
                id: "mac.welcome.remove.failed",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                overWelcomeStage { window in
                    OverWindow.alert(
                        LibraryRemovalAlerts.failure(
                            FailedRemoval(
                                library: PreviewData.homeMusic,
                                error: DisplayError(
                                    line:
                                        "Could not connect. Check your network connection."
                                ),
                                retry: .ask
                            )
                        ),
                        over: window
                    )
                }
                .awaitingAlert()
            },
            ShotScene(
                id: "mac.welcome.saved-code.delete",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                overWelcomeStage(savedCodes: savedCodes) { window in
                    OverWindow.alert(
                        SavedCodeDeletion.alert(
                            for: SavedRestoreEntry(savedCodes[0])
                        ) {},
                        over: window
                    )
                }
                .awaitingAlert()
            },
            ShotScene(
                id: "mac.welcome.opening.finding-libraries",
                size: loadingSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow(size: loadingSize) {
                        MacWelcomeOpening<BridgeOpenProgress>(
                            title: AppScreen.LoadingWork.findingLibraries.title,
                            leading: nil,
                            opening: nil,
                            reset: nil
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.opening.steps",
                size: loadingSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow(size: loadingSize) {
                        MacWelcomeOpening<BridgeOpenProgress>(
                            title: AppScreen.LoadingWork.opening.title,
                            leading: nil,
                            opening:
                                LatestStream.openProgress(
                                    holding: BridgeOpenProgress(
                                        step: .rebuilding,
                                        key:
                                            "core.library.open_step.rebuilding",
                                        done: 45,
                                        total: 100,
                                        fraction: 0.45
                                    )
                                )
                                .only,
                            reset: nil
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.opening.library-locked",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeOpeningLibraryLocked(onRetry: {})
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.reset.offered",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                // The reset's own line and why sync stopped, as when Settings
                // offers it: no error from opening the library.
                ShotStage(ShotScenes.deviceReset(error: nil))
            },
            ShotScene(
                id: "mac.welcome.reset.offered-kept-on",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    ShotScenes.deviceReset(
                        from: ShotScenes.anasMac,
                        cause: .syncStopped(.dataDamaged),
                        error: nil
                    )
                )
            },
            ShotScene(
                id: "mac.welcome.reset.offered-kept-here",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    ShotScenes.deviceReset(
                        from: .thisComputer,
                        cause: .syncStopped(.dataDamaged),
                        error: nil
                    )
                )
            },
            ShotScene(
                id: "mac.welcome.reset.open-failed",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    ShotScenes.deviceReset(cause: .openFailed, error: nil)
                )
            },
            ShotScene(
                id: "mac.welcome.opening.resetting",
                size: loadingSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                let progress = BridgeLoadProgress(
                    step: .streamingLibrary,
                    key: "core.library.load_step.streaming_library",
                    done: 5,
                    total: 10,
                    fraction: 0.5
                )
                return ShotStage(
                    MacWelcomeWindow(size: loadingSize) {
                        MacWelcomeOpening<BridgeOpenProgress>(
                            title: bridgeResetWords(from: .cloud).running
                                .localizedLine,
                            leading: nil,
                            opening: nil,
                            reset: MacWelcomeOpeningReset(
                                steps:
                                    LatestStream.bootstrapSteps(
                                        holding: .loading(progress: progress)
                                    )
                                    .only,
                                state: BridgeBootstrapState(
                                    status: .loading,
                                    cancellable: false
                                ),
                                onCancel: {}
                            )
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.opening.signing-in",
                size: loadingSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow(size: loadingSize) {
                        MacWelcomeOpening<BridgeOpenProgress>(
                            title: bridgeResetWords(from: .cloud).running
                                .localizedLine,
                            leading: nil,
                            opening: nil,
                            reset: MacWelcomeOpeningReset(
                                steps: LatestStream.bootstrapSteps().only,
                                state: BridgeBootstrapState(
                                    status: .signingIn(provider: .dropbox),
                                    cancellable: true
                                ),
                                onCancel: {}
                            )
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.reset.failed",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    ShotScenes.deviceReset(
                        error: LoadError(
                            .deviceReset(
                                libraryId: PreviewData.homeMusic.id,
                                from: .cloud,
                                notice: nil,
                                offersSignIn: false
                            ),
                            PreviewData.displayErrorRetryable
                        )
                    )
                )
            },
            ShotScene(
                id: "mac.welcome.reset.failed-kept-on",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    ShotScenes.deviceReset(
                        from: ShotScenes.anasMac,
                        error: LoadError(
                            .deviceReset(
                                libraryId: PreviewData.homeMusic.id,
                                from: ShotScenes.anasMac,
                                notice: nil,
                                offersSignIn: false
                            ),
                            PreviewData.displayErrorRetryable
                        )
                    )
                )
            },
            ShotScene(
                id: "mac.welcome.reset.sign-in-refused",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    ShotScenes.deviceReset(
                        error: LoadError(
                            .deviceReset(
                                libraryId: PreviewData.homeMusic.id,
                                from: .cloud,
                                notice: nil,
                                offersSignIn: true
                            ),
                            DisplayError(
                                line: "Signed out of Dropbox",
                                detail:
                                    "Dropbox refused the sign-in this Mac kept for the library"
                            )
                        )
                    )
                )
            },
            ShotScene(
                id: "mac.welcome.reset.unfinished",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeReset(
                            from: .cloud,
                            prompt: .unfinished(signIn: {}),
                            error: nil,
                            onReset: {},
                            onCancel: {}
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.reset.unfinished-kept-on",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeReset(
                            from: ShotScenes.anasMac,
                            prompt: .unfinished(signIn: {}),
                            error: nil,
                            onReset: {},
                            onCancel: {}
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.reset.unfinished-failed",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeReset(
                            from: .cloud,
                            prompt: .unfinished(signIn: {}),
                            error: LoadError(
                                .deviceReset(
                                    libraryId: PreviewData.homeMusic.id,
                                    from: .cloud,
                                    notice: nil,
                                    offersSignIn: false
                                ),
                                DisplayError(
                                    line:
                                        "Could not connect. Check your network connection.",
                                    detail:
                                        "timed out connecting to the library's storage"
                                )
                            ),
                            onReset: {},
                            onCancel: {}
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.reset.unfinished-sign-in-refused",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeReset(
                            from: .cloud,
                            prompt: .unfinished(signIn: {}),
                            error: LoadError(
                                .deviceReset(
                                    libraryId: PreviewData.homeMusic.id,
                                    from: .cloud,
                                    notice: nil,
                                    offersSignIn: true
                                ),
                                DisplayError(
                                    line: "Signed out of Dropbox",
                                    detail:
                                        "Dropbox refused the sign-in this Mac kept for the library"
                                )
                            ),
                            onReset: {},
                            onCancel: {}
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.create.name",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    ShotScenes.welcome(
                        initialMode: .create,
                        setup: PreviewData.welcomeSetup()
                    )
                )
            },
            ShotScene(
                id: "mac.welcome.join.name",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeJoinName(
                            form: enterCodeForm(),
                            libraryName: "Home music",
                            onCancel: {}
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.join.waiting",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeJoinWaiting(
                            invite: BridgeInviteInfo(
                                metadata: BridgeCodeMetadata(
                                    libraryId: "home",
                                    memberId: "ana",
                                    provider: .s3,
                                    location: .s3(
                                        bucket: "music-library",
                                        region: "us-east-1",
                                        endpoint: nil,
                                        profile: nil
                                    ),
                                    oauthAccess: nil,
                                    s3Key: .typed
                                ),
                                libraryName: "Home music",
                                inviter: "Ana"
                            ),
                            status: .waitingForApproval(
                                confirmation: "412 778"
                            ),
                            steps: nil,
                            error: nil,
                            cancellable: false,
                            onCancel: {}
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.add-this-device.waiting",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeAddThisDeviceWaiting(
                            status: .waitingForApproval(
                                confirmation: "412 778"
                            ),
                            steps: nil,
                            cancellable: false,
                            onCancel: {}
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.add-this-device.ended",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeAddThisDeviceEnded(onOK: {})
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.join.ended",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeJoinEnded(inviter: "Ana", onOK: {})
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.add-code.entering",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                welcomeSheetStage(
                    MacWelcomeAddCodeEntering(
                        form: enterCodeForm(),
                        leaving: .constant(false)
                    )
                )
            },
            ShotScene(
                id: "mac.welcome.add-code.scanning",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                welcomeSheetStage(
                    MacWelcomeAddCodeScanning(
                        camera: { _ in .requesting },
                        onScan: { _ in },
                        onEnterCode: {},
                        onDismiss: {}
                    )
                )
            },
            ShotScene(
                id: "mac.welcome.add-code.half-typed",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                let form = enterCodeForm()
                form.edit(code: String(PreviewData.restoreCode.prefix(25)))
                return welcomeSheetStage(
                    MacWelcomeAddCodeEntering(
                        form: form,
                        leaving: .constant(false)
                    ),
                    isDrawn: { host in
                        ShotStage.caretAfterTypedText(
                            in: host.window?.attachedSheet
                        )
                    }
                )
            },
            ShotScene(
                id: "mac.welcome.add-code.s3-key-needed",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                let form = enterCodeForm(
                    reading: .restore(metadata: s3Metadata)
                )
                form.acceptCode(PreviewData.restoreCode)
                return welcomeSheetStage(MacWelcomeAddCodeS3Key(form: form))
            },
            ShotScene(
                id: "mac.welcome.add-code.adding",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    MacWelcomeWindow {
                        MacWelcomeAddCodeAdding(
                            openSteps: nil,
                            steps:
                                LatestStream.bootstrapSteps(
                                    holding: .loading(
                                        progress: BridgeLoadProgress(
                                            step: .streamingLibrary,
                                            key:
                                                "core.library.load_step.streaming_library",
                                            done: 3,
                                            total: 10,
                                            fraction: 0.3
                                        )
                                    )
                                )
                                .only,
                            status: .loading,
                            cancellable: true,
                            onCancel: {}
                        )
                    }
                )
            },
        ]
    }

    /// The window a library loads in, at the size the boards draw it: the
    /// app opens it at the library window's size fitted to the screen, which
    /// is this or more.
    private static let loadingSize = MainWindow.minSize

    /// A native sheet over the first-run welcome window. macOS dims the
    /// window behind it, including the window buttons.
    static func welcomeSheetStage(
        _ sheet: some View,
        atRest: Bool = false,
        isDrawn: @escaping @MainActor (NSView) -> Bool = { _ in true }
    ) -> ShotStage {
        let welcome = welcomeStage(libraries: [])
        return ShotStage(
            OverWindow.attachedSheet(sheet, over: welcome.view),
            isDrawn: { welcome.isDrawn($0) && isDrawn($0) }
        )
        .awaitingSheet(atRest: atRest)
    }

    /// The library list with the dialog `laid` over it.
    private static func overWelcomeStage<Dialog: View>(
        size: CGSize = WelcomeWindow.size,
        libraries: [BridgeLibrary] = PreviewData.boardLibraries,
        savedCodes: [BridgeSavedRestoreEntry] = [],
        unreadableInstallation: String? = nil,
        laid dialog: @escaping @MainActor (AnyView) -> Dialog
    ) -> ShotStage {
        let reads = WelcomeReads(
            libraries: libraries,
            savedCodes: savedCodes,
            unreadableInstallation: unreadableInstallation
        )
        // `ShotScenes.welcome` at `size`: a board may draw the window
        // taller than the app's, to fit a popover under its rows.
        let window = MacWelcomeWindow(size: size) {
            WelcomeView(
                scannerCamera: { _ in .unavailable },
                onLibraryReady: { _, _ in },
                onOpenLibrary: { _ in },
                onFinishReplacement: { _, _ in },
                onOfferReset: { _, _ in },
                onRetry: { _ in },
                step: WelcomeStep(),
                canDeleteActiveLibrary: true
            )
        }
        .environment(reads.setup)
        .environment(PreviewData.welcomeRemovals())
        .environment(WelcomeListings())
        return ShotStage(dialog(AnyView(window)), drawnAfter: reads.pending)
    }

    /// A restore code for an S3 library whose key the code doesn't hold.
    private static let s3Metadata = BridgeCodeMetadata(
        libraryId: "library-preview",
        memberId: "member-preview",
        provider: .s3,
        location: .s3(
            bucket: "music-library",
            region: "us-east-1",
            endpoint: nil,
            profile: nil
        ),
        oauthAccess: nil,
        s3Key: .typed
    )

    /// The restore codes the saved-codes boards list: a Dropbox library's, and
    /// one saved for a different library, which can't be used.
    private static var savedCodes: [BridgeSavedRestoreEntry] {
        [
            .readable(
                code: PreviewSavedRestoreCode(
                    BridgeSavedRestoreCodeInfo(
                        name: "Garden",
                        libraryId: "saved-garden",
                        location: .dropbox(
                            location: .appFolder,
                            accountLabel: "ana@example.com",
                            folderLabel: nil
                        ),
                        oauthAccess: .dropbox(access: .appFolder),
                        s3Key: .unused
                    )
                )
            ),
            .unreadable(libraryId: "7f3c9a1e", reason: .otherLibrary),
        ]
    }

    /// The confirmation `library` asks before it is removed, counted as
    /// `loss`, over the welcome window.
    static func removalAlertStage(
        _ library: BridgeLibrary,
        losing loss: RemovalLoss = .counted(holdsUnsent: false)
    ) -> ShotStage {
        overWelcomeStage { window in
            OverWindow.alert(
                LibraryRemovalAlerts.confirmation(
                    for: library,
                    losing: loss
                ),
                over: window
            )
        }
        .awaitingAlert()
    }

    static let detailsSize = CGSize(
        width: WelcomeWindow.size.width,
        height: 680
    )

    /// The details popover for `library` over the welcome window, once its
    /// status is in. The popover opens under the first row: the board
    /// puts its right edge 21 points past the list's, which is 420 wide and
    /// centred.
    static func detailsStage(
        _ status: BridgeLibraryStanding,
        of library: BridgeLibrary = PreviewData.homeMusic
    ) -> ShotStage {
        overWelcomeStage(size: detailsSize) { window in
            OverWindow.popover(
                ShotScenes.welcomeLibraryDetails(
                    library,
                    readStanding: { _ in status }
                ),
                top: 402,
                trailing: (WelcomeWindow.size.width - 420) / 2 - 21,
                over: window
            )
        }
    }
}

// Libraries only the boards show.
