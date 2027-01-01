import BaeKit
import BaeKitServices
import Foundation
import SettingsWindow
import SwiftUI

@testable import MacServices
@testable import WelcomeScreen
@testable import bae

/// The named UI scenes captured for the cross-platform screenshot gallery.
/// Each builder composes production views over `PreviewData` fixtures.
@MainActor
enum ShotScenes {
    /// The welcome window entered at `initialMode`, in its fixed 690x600
    /// chrome, over `setup` and the `LibraryRemovals` fixtures. Every flow
    /// can go back to the chooser, which reads both lists from `setup`.
    static func welcome(
        initialMode: WelcomeView.Mode,
        setup: LibrarySetup,
        removals: LibraryRemovals = PreviewData.welcomeRemovals(),
        loadError: LoadError? = nil
    ) -> some View {
        let step = WelcomeStep(mode: initialMode)
        return MacWelcomeWindow {
            WelcomeView(
                scannerCamera: { _ in .unavailable },
                onLibraryReady: { _, _ in },
                onOpenLibrary: { _ in },
                onFinishReplacement: { _, _ in },
                onOfferReset: { _, _ in },
                onRetry: { _ in },
                loadError: loadError,
                step: step,
                canDeleteActiveLibrary: true
            )
        }
        .environment(setup)
        .environment(removals)
        .environment(WelcomeListings())
    }

    /// The welcome window's content alone, with `restoreCodes` after the
    /// libraries in place of the saved codes it reads.
    static func welcomeHome(
        setup: LibrarySetup,
        removals: LibraryRemovals = PreviewData.welcomeRemovals(),
        @ViewBuilder restoreCodes:
            @escaping (SavedRestoreCodes, SavedRestoreListing, Bool) ->
            some View
    ) -> some View {
        MacWelcomeWindow {
            MacWelcomeHome(
                loadError: nil,
                canDeleteActiveLibrary: true,
                onOpenLibrary: { _ in },
                onFinishReplacement: { _, _ in },
                onOfferReset: { _, _ in },
                onRetry: { _ in },
                unreadableInstallation: nil,
                onDiscardInstallation: { _ in },
                onCreate: {},
                restoreCodes: restoreCodes,
                onScanCode: {},
                onEnterCode: {},
                listings: WelcomeListings()
            )
        }
        .environment(setup)
        .environment(removals)
    }

    /// What the details popover of `library` holds, its status read
    /// through `readStanding`.
    static func welcomeLibraryDetails(
        _ library: BridgeLibrary,
        readStanding:
            @escaping @Sendable (String) async throws
            -> BridgeLibraryStanding
    ) -> some View {
        MacWelcomeLibraryDetails(
            library: library,
            readStanding: readStanding
        )
        .windowBackground()
    }

    /// Where a library that Ana's Mac keeps is stored.
    static let anasMac = BridgeStoredAt.computer(name: "Ana’s Mac")

    /// The screen that offers resetting this device, in the welcome
    /// window's chrome, saying `error`, or with none, what is wrong by
    /// `cause`. The reset loads the library `from` where it is stored.
    static func deviceReset(
        from: BridgeStoredAt = .cloud,
        cause: MacWelcomeReset.Cause = .syncStopped(.replaced),
        error: LoadError?
    ) -> some View {
        MacWelcomeWindow {
            MacWelcomeReset(
                from: from,
                prompt: .offered(cause: cause, retry: { _ in }),
                error: error,
                onReset: {},
                onCancel: {}
            )
        }
    }
}
