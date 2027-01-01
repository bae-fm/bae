import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// The welcome window's first screen: this Mac's libraries, the restore codes
/// saved for others and the ways to add one, under the error of a listing of
/// what is under way that failed.
struct MacWelcomeLibraries: View {
    @CountsBody(MacWelcomeLibraries.self)
    private var countsBody

    /// Why listing the joins or restores under way failed.
    let resumeError: DisplayError?
    let loadError: LoadError?
    let launchProblems: LaunchProblems
    let canDeleteActiveLibrary: Bool
    let onOpenLibrary: (String) -> Void
    let onFinishReplacement: (String, UnfinishedReplacement) -> Void
    let onOfferReset: (String, BridgeStoredAt) -> Void
    let onRetry: (LoadError) -> Void
    let unreadableInstallation: String?
    let onDiscardInstallation: (String) async -> Void
    /// Go on to the flow the person chose.
    let onChoose: (WelcomeView.Mode) -> Void
    let listings: WelcomeListings

    var body: some View {
        VStack(spacing: 0) {
            if let resumeError {
                MacNotice(error: resumeError)
                    .padding()
            }
            MacWelcomeHome(
                loadError: loadError,
                launchProblems: launchProblems,
                canDeleteActiveLibrary: canDeleteActiveLibrary,
                onOpenLibrary: onOpenLibrary,
                onFinishReplacement: onFinishReplacement,
                onOfferReset: onOfferReset,
                onRetry: onRetry,
                unreadableInstallation: unreadableInstallation,
                onDiscardInstallation: onDiscardInstallation,
                onCreate: { onChoose(.create) },
                restoreCodes: { codes, listing, disabled in
                    KeychainRestoreContainer(
                        codes: codes,
                        listing: listing,
                        disabled: disabled,
                        onRestore: { onChoose(.restoreSaved($0.code)) }
                    )
                    .padding(.top, ThemeSpace.group + ThemeSpace.line)
                },
                onScanCode: { onChoose(.code(scanning: true)) },
                onEnterCode: { onChoose(.code(scanning: false)) },
                listings: listings
            )
        }
        .countsLayout(countsBody)
    }
}
