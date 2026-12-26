import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// The status banners above the confirm form: already in the library, the
/// import's failure, and the pane's failed command, each only when it applies.
/// Two are equal when they show the same; the retry and the way to the
/// library name the candidate alone, so they stay out of the comparison.
public struct ImportConfirmationBanners: View, @MainActor Equatable {
    @CountsBody(ImportConfirmationBanners.self)
    private var countsBody

    let libraryStatus: BridgeLibraryStatus?
    let importStatus: BridgeCandidateImportStatus?
    /// The pane's failed command, while the draft states it.
    let error: DisplayError?
    /// The last failed import of this candidate, kept across relaunches.
    let failure: BridgeError?
    /// Whether Retry is on. The failed import's notice reads it, so a change
    /// runs no body of the banners.
    let canEdit: Reading<Bool>
    /// Try the failed import again.
    let onRetry: () -> Void
    let onViewInLibrary: (String) -> Void

    public init(
        libraryStatus: BridgeLibraryStatus?,
        importStatus: BridgeCandidateImportStatus?,
        error: DisplayError?,
        failure: BridgeError?,
        canEdit: Reading<Bool>,
        onRetry: @escaping () -> Void,
        onViewInLibrary: @escaping (String) -> Void
    ) {
        self.libraryStatus = libraryStatus
        self.importStatus = importStatus
        self.error = error
        self.failure = failure
        self.canEdit = canEdit
        self.onRetry = onRetry
        self.onViewInLibrary = onViewInLibrary
    }

    public static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.libraryStatus == rhs.libraryStatus
            && lhs.importStatus == rhs.importStatus && lhs.error == rhs.error
            && lhs.failure == rhs.failure && lhs.canEdit == rhs.canEdit
    }

    public var body: some View {
        Group {
            switch libraryStatus {
            case .releaseHeld(let albums):
                MacNotice(
                    title: String(
                        localized: "This release is already in your library"
                    ),
                    advice: nil,
                    error: nil,
                    tone: .warning,
                    action: viewInLibrary(albums)
                )
            case .albumHeld(let albums):
                MacNotice(
                    title: String(
                        localized:
                            "Another release of this album is in your library"
                    ),
                    advice: nil,
                    error: nil,
                    tone: .info,
                    action: viewInLibrary(albums)
                )
            case .notHeld, nil:
                EmptyView()
            }

            importFailureBanner

            if let error {
                MacNotice(error: error)
            }
        }
        .countsLayout(countsBody)
    }

    /// The way to the library albums the status links: a button for one
    /// album, a menu naming each for several.
    private func viewInLibrary(_ links: BridgeLibraryAlbumLinks)
        -> ErrorAction
    {
        switch links {
        case .one(let album):
            ErrorAction("View in library") {
                onViewInLibrary(album.albumId)
            }
        case .several(let albums):
            ErrorAction(
                "View in library",
                choices: albums.map { album in
                    ErrorAction.Choice(verbatim: album.albumTitle) {
                        onViewInLibrary(album.albumId)
                    }
                }
            )
        }
    }

    @ViewBuilder
    private var importFailureBanner: some View {
        if let failure {
            if let displayed = DisplayError(failure) {
                persistedFailure(displayed)
            }
        }
        else {
            importStatusFailure
        }
    }

    /// The running import's failure, when no stored failure speaks for it.
    @ViewBuilder
    private var importStatusFailure: some View {
        if case .error(let bridgeError) = importStatus,
            let displayed = DisplayError(bridgeError)
        {
            MacNotice(error: displayed)
        }
    }

    private func persistedFailure(_ error: DisplayError) -> some View {
        PersistedFailureNotice(
            error: error,
            canEdit: canEdit,
            onRetry: onRetry
        )
    }
}

/// A failed import's notice, whose Retry is off while `canEdit` answers false.
/// Turning off the whole notice would turn off its Details button too, so the
/// notice reads `canEdit` itself and gives it to Retry.
private struct PersistedFailureNotice: View {
    @CountsBody(PersistedFailureNotice.self)
    private var countsBody

    let error: DisplayError
    let canEdit: Reading<Bool>
    let onRetry: () -> Void

    var body: some View {
        MacNotice(
            error: error,
            action: error.retryAction(isDisabled: !canEdit(), perform: onRetry)
        )
        .countsLayout(countsBody)
    }
}
