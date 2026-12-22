import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import WelcomeScreen

extension ShotScene {
    /// `MacWelcomeLibraryList`, the list of this Mac's libraries with Add
    /// library… under it, across the board's wide column.
    public static let macWelcomeLibraryListScenes: [ShotScene] = [
        welcomeLibraryList(
            "mac.component.welcome-library-list.open",
            height: 190
        ),
        welcomeLibraryList(
            "mac.component.welcome-library-list.removing",
            height: 190,
            removing: true
        ),
        welcomeLibraryList(
            "mac.component.welcome-library-list.open-failed",
            height: 340,
            openFailure: homeMusicOpenFailure
        ),
        welcomeLibraryList(
            "mac.component.welcome-library-list.unreadable",
            height: 260,
            extra: [unreadableLibrary]
        ),
        welcomeLibraryList(
            "mac.component.welcome-library-list.damaged-join",
            height: 260,
            unreadableInstallation: PreviewData.unreadableInstallationId
        ),
    ]

    private static func welcomeLibraryList(
        _ id: String,
        height: CGFloat,
        extra: [BridgeLibrary] = [],
        removing: Bool = false,
        openFailure: LoadError? = nil,
        unreadableInstallation: String? = nil
    ) -> ShotScene {
        component(id, width: wideColumn, height: height) {
            let standing = PreviewData.standingSynced
            let progress =
                removing
                ? LibraryClosingSteps(
                    host: BaeHost.inTemporaryFolder(),
                    at: leavingLibrary
                )
                .steps
                : nil
            MacWelcomeLibraryList(
                libraries: PreviewData.boardLibraries + extra,
                disabled: removing,
                canDeleteActiveLibrary: true,
                progress: { libraryId in
                    guard libraryId == PreviewData.homeMusic.id, let progress
                    else { return nil }
                    return .removing(
                        LibraryRemovalSources(closing: progress, opening: nil)
                    )
                },
                openFailure: openFailure,
                unreadableInstallation: unreadableInstallation,
                onDiscardInstallation: { _ in },
                onResetFromCloud: { _ in },
                onOpen: { _ in },
                onFinish: { _, _ in },
                onFinishRemoving: { _ in },
                onRemove: { _ in },
                readStanding: { _ in standing },
                onCreate: {},
                onScanCode: {},
                onEnterCode: {}
            )
            // The board draws the section with the gap a form puts above
            // each section after the first.
            .padding(.top, RowMetrics.sectionGap)
            // The welcome window gives the list its 420 pt, centred in the
            // column.
            .frame(width: 420)
            .frame(width: wideColumn)
        }
    }
}
