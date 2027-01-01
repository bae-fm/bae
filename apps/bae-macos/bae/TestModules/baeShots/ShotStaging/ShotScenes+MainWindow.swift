import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import bae

extension ShotScenes {
    /// Builds the full main window against stub services over `backing`'s
    /// library, with idle sync queues unless `syncActivity` states them. The point of top padding keeps
    /// `ignoresSafeArea` from sliding the bar under the canvas's fake chrome.
    ///
    /// The Import section reads `importScene`'s store and lists, with
    /// `importSelection` as the selected rows (unless `importListSlot`
    /// stands in, with its own), what each candidate has in flight from
    /// `candidateRuntimes`, and its covers from `images`; `configStore`, `releaseEditor`, `outbox`
    /// and `importPercents` stand in for the ones a shot of the Import
    /// section states. `window` is the view the environment surrounds: the
    /// app's main window unless a shot lays out its own.
    static func libraryWindow(
        uiStore: UiStore,
        backing: LibraryBacking,
        playbackStore: PlaybackStore = PlaybackStore(),
        castStore: CastStore = CastStore(),
        importListSlot: ImportListSlot? = nil,
        importScene: ImportPreviewFixture = PreviewData.importTabScene(),
        importSelection: ImportSelection = ImportSelection(),
        candidateRuntimes: [Data: CandidateIdentifyRead] = [:],
        images: ImageStore? = nil,
        configStore: ConfigStore? = nil,
        releaseEditor: ReleaseEditor? = nil,
        outbox: OutboxStore? = nil,
        importPercents: LatestStream<UInt32>? = nil,
        projections: LibraryProjectionStore? = nil,
        history: HistoryStore? = nil,
        syncActivity: SyncActivityStore = SyncActivityStore(),
        syncStatus: SyncStatusStore = PreviewData.syncStatus(
            hasCloudHome: true
        ),
        subsonic: SubsonicStore = SubsonicStore(),
        size: CGSize = CGSize(width: 1280, height: 800),
        window: AnyView = AnyView(MacMainWindowContainer())
    ) -> some View {
        let slot =
            importListSlot
            ?? importScene.slot(uiStore: uiStore, selection: importSelection)
        // The window's layers draw with the same stores, which are made here
        // once: SwiftUI runs the closure below each time it installs the
        // environment, and a store made there would be a new one each time,
        // without the reads its views opened.
        let projections = projections ?? backing.projectionStore()
        let history =
            history ?? HistoryStore(library: backing.library, onError: { _ in })
        let settingsNavigation = SettingsNavigation()
        let audio = PreviewAudio.stub()
        let cast = Cast.stub()
        let castStart = CastStart.stub()
        // The boards draw the Cast button, which the app shows once casting
        // is on.
        let config =
            configStore
            ?? PreviewData.makeConfigStore(
                libraryFullWidth: false,
                castEnabled: true
            )
        // Ana, an admin, whose picture ends the title bar.
        let membership = MembershipStore.stub(
            people: PreviewData.members(
                reaching: PreviewData.previewDropboxStorage
            ),
            selfIsAdmin: true
        )
        return
            window
            .layerEnvironment { content in
                content
                    .libraryEnvironment(backing)
                    .environment(projections)
                    .environment(uiStore)
                    .importSectionEnvironment(
                        store: importScene.store,
                        slot: slot,
                        runtimes: candidateRuntimes
                    )
                    .environment(settingsNavigation)
                    .environment(audio)
                    .environment(cast)
                    .environment(castStart)
                    .environment(castStore)
                    .environment(syncActivity)
                    .environment(subsonic)
                    .environment(\.libraryLoadError, nil)
                    .environment(playbackStore)
                    // Set before the album preview's own default, since the
                    // environment nearest the content wins.
                    .environment(config)
                    .libraryHome(of: config)
                    .environment(history)
                    .environment(membership)
                    .environment(syncStatus)
                    .environmentIfGiven(images)
                    .environmentIfGiven(releaseEditor)
                    .environmentIfGiven(outbox)
                    .environment(\.importPercents, importPercents)
                    .albumDetailPreviewEnvironment()
                    .mainWindowPreviewEnvironment()
            }
            .frame(width: size.width, height: size.height)
            .windowBackground()
    }
}

extension View {
    /// What the Import section reads: its store, the list's slot and the
    /// selection in it, and what each candidate has in flight.
    public func importSectionEnvironment(
        store: ImportStore,
        slot: ImportListSlot,
        runtimes: [Data: CandidateIdentifyRead]
    ) -> some View {
        self
            .environment(store)
            .environment(slot)
            .environment(slot.selection)
            .environment(\.heldCandidateIdentify, runtimes)
    }

    /// `object` in the environment when a shot gives one; otherwise nothing
    /// is set here, so the values an enclosing view or the preview
    /// environment sets stay.
    @ViewBuilder
    fileprivate func environmentIfGiven<Object: AnyObject & Observable>(
        _ object: Object?
    ) -> some View {
        if let object {
            environment(object)
        }
        else {
            self
        }
    }
}
