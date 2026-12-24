import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct LibraryArtworkBrowserTests {
    /// The stack the test's window presents its layers on.
    let modals = ModalWindows(bugReporter: BugReports.recording())

    /// Space opens the image the grid focuses, the release's cover, in the
    /// lightbox, and Escape brings the grid back with the keyboard on it,
    /// without looking the covers up again; Return then saves the image the
    /// right arrow focused.
    @Test(
        "Library artwork saves the image picked in the grid",
        AppHost.foreground
    )
    func gridSavesThePick() async throws {
        let art = remote("Booklet", source: .discogs)
        let lookups = Counter()
        var saved: BridgeCoverSelection?
        let dismissed = Recorded(false)
        try await withLibraryBrowser(
            gallery: gallery(remote: [art]),
            calls: SheetCalls(
                lookup: { lookups.increment() },
                onSelect: { saved = $0 },
                onDone: { dismissed.change { $0 = true } }
            ),
            body: { window, host, lightbox in
                // Space needs the preview, which shows once the first read
                // arrives; the lookup can end before that read. The tree is
                // not observable, so it is read again at each idle of the
                // run loop.
                try await Wait.until { lookups.count > 0 }
                try await Wait.untilLaidOut(host) {
                    try AccessibilityTree.read(
                        of: window,
                        subject: "the gallery"
                    )
                    .nodes.contains { $0.controlName == "View in lightbox" }
                }
                try await SnapshotTestSupport.settle(host)
                try HostedInput.keyEquivalent(.space, in: host)
                try await Wait.until { lightbox.ended() }
                let panel = try await LayerPanels.top(modals)
                try await LayerPanels.focused(panel)
                try await SnapshotTestSupport.settle(
                    try LayerPanels.content(of: panel)
                )
                try HostedInput.keyDown(.escape, in: panel)
                try await LayerPanels.closed(modals)
                try await SnapshotTestSupport.settle(host)
                #expect(!dismissed.value)
                try HostedInput.keyDown(.rightArrow, in: window)
                // The preview shows the next picture once core answers for
                // the focus the arrow moved, and Use as cover, which Return
                // presses, is enabled only for a picture that isn't the
                // cover.
                try await Wait.untilLaidOut(host) {
                    try AccessibilityTree.read(
                        of: window,
                        subject: "the gallery"
                    )
                    .nodes
                    .contains {
                        $0.controlName == "Use as cover" && $0.enabled
                    }
                }
                try await SnapshotTestSupport.settle(host)
                try HostedInput.keyEquivalent(.return, in: host)
                try await Wait.until { dismissed.value }
                #expect(saved == art.coverChoice.selection)
                #expect(lookups.count == 1, "looked up \(lookups.count) times")
            }
        )
    }

    @Test(
        "A failed cover lookup names the catalog that did not answer",
        AppHost.foreground
    )
    func failedLookupNamesTheCatalog() async throws {
        let unreached = BridgeError.Diagnostic(
            category: .catalogLookupFailed(
                catalog: "Discogs",
                failure: .network
            ),
            detail: "offline"
        )
        try await withLibraryBrowser(
            gallery: gallery(remote: []),
            calls: SheetCalls(
                lookup: { throw unreached },
                onSelect: { _ in },
                onDone: {}
            ),
            body: { window, host, _ in
                try await Wait.untilLaidOut(host) {
                    try AccessibilityTree.read(
                        of: window,
                        subject: "the gallery"
                    )
                    .nodes
                    .contains {
                        $0.textWords
                            == "Failed to load covers: Could not reach Discogs."
                    }
                }
            }
        )
    }

    @Test(
        "An updated library cover reloads in the open lightbox",
        AppHost.foreground
    )
    func updatedCover() async throws {
        let bytes = try Data(
            contentsOf: URL(
                fileURLWithPath: PreviewData.previewArtPath("Cover")
            )
        )
        let reads = CallLog<String>()
        let images = ImageStore(fetchReleaseImageBytes: { _, source, _ in
            if case .cover(let image) = source {
                reads.record(image.version)
            }
            return bytes
        })
        let size = NSSize(width: 800, height: 600)
        let lightbox = LightboxImageLoad()
        func view(_ version: String) throws -> some View {
            let cover = savedCover(version: version)
            return MacLightbox(
                place: LightboxPlace(
                    items: [cover],
                    current: cover,
                    neighbors: nil
                ),
                load: lightbox,
                onSelect: { _ in },
                onDismiss: {}
            )
            .environment(images)
            .environment(BugReports.recording())
            .frame(width: size.width, height: size.height)
        }
        try await SnapshotTestSupport.withHostedWindow(
            try view("v1"),
            size: size
        ) { _, host in
            try await Wait.until { reads.all == ["v1"] }
            host.rootView.content = try view("v2")
            try await Wait.until { reads.all == ["v1", "v2"] }
        }
    }
}

extension LibraryArtworkBrowserTests {
    private func withLibraryBrowser<Value>(
        gallery: BridgeReleaseGallery,
        calls: SheetCalls,
        body:
            (NSWindow, HostedView<AnyView>, LightboxImageLoad) async throws
            -> Value
    ) async throws -> Value {
        let size = NSSize(width: 960, height: 700)
        let releaseId = "release"
        let bytes = try Data(
            contentsOf: URL(
                fileURLWithPath: PreviewData.previewArtPath("Booklet")
            )
        )
        let images = ImageStore(
            fetchReleaseImageBytes: { _, _, _ in bytes },
            fetchRemoteImage: { _, _ in bytes }
        )
        let lightbox = LightboxImageLoad()
        return try await SnapshotTestSupport.withHostedWindow(
            AnyView(
                MacAlbumChangeCover(
                    owner: .release(
                        id: releaseId,
                        open: { .fixedGallery(gallery) }
                    ),
                    lightboxLoad: lightbox,
                    counting: nil,
                    refreshCovers: calls.lookup,
                    onSelect: calls.onSelect,
                    onDone: calls.onDone
                )
                .environment(UiStore())
                .lightboxLayerEnvironment(images)
                .modalWindows(modals)
                .frame(width: size.width, height: size.height)
            ),
            size: size
        ) {
            try await body($0, $1, lightbox)
        }
    }

    /// What the sheet calls: the lookup of the catalogs' covers, saving the
    /// cover picked, and leaving.
    struct SheetCalls {
        var lookup: () async throws -> Void
        var onSelect: (BridgeCoverSelection) async throws -> Void
        var onDone: () -> Void
    }

    private func remote(_ name: String, source: BridgeCatalog)
        -> BridgeRemoteCover
    {
        let image = BridgeRemoteImageSet(
            url: "https://images.example/\(name).png",
            downscaled: []
        )
        return BridgeRemoteCover(
            coverChoice: PreviewData.catalogCoverChoice(image, source: source),
            sourceName: source == .discogs ? "Discogs" : "Cover Art Archive",
            label: .lead(releaseGroup: false, pictureType: .front)
        )
    }
}

extension LibraryArtworkBrowserTests {
    /// The release's saved cover, at `version`.
    private func savedCover(version: String = "v1") -> GalleryPicture {
        GalleryContent(
            BridgeReleaseGallery(
                groups: [
                    BridgeReleasePictureGroup(
                        kind: .cover,
                        count: 1,
                        waiting: false,
                        pictures: [savedPicture(version: version)]
                    )
                ],
                pending: [],
                catalogLinked: true,
                waiting: false,
                cover: .saved,
                showsStrip: false,
                shown: nil
            )
        )
        .groups[0].items[0]
    }

    private func savedPicture(version: String = "v1") -> BridgeReleasePicture {
        BridgeReleasePicture(
            key: .saved,
            image: .releaseImage(
                releaseId: "release",
                source: .cover(
                    image: BridgeImageRef(
                        id: "release",
                        version: version,
                        imageType: .cover
                    )
                )
            ),
            name: .cover,
            selection: nil,
            isCover: true
        )
    }

    private func picture(_ cover: BridgeRemoteCover) -> BridgeReleasePicture {
        let url =
            switch cover.coverChoice.image {
            case .remote(let image): image.url
            default: preconditionFailure("a catalog's cover has a remote image")
            }
        return BridgeReleasePicture(
            key: .remote(url: url),
            image: cover.coverChoice.image,
            name: .catalog(label: cover.label),
            selection: cover.coverChoice.selection,
            isCover: false
        )
    }

    /// What core reads for the release: its saved cover and the Discogs
    /// pictures given.
    private func gallery(remote covers: [BridgeRemoteCover])
        -> BridgeReleaseGallery
    {
        BridgeReleaseGallery(
            groups: [
                BridgeReleasePictureGroup(
                    kind: .cover,
                    count: 1,
                    waiting: false,
                    pictures: [savedPicture()]
                ),
                BridgeReleasePictureGroup(
                    kind: .catalog(sourceName: "Discogs"),
                    count: UInt32(covers.count),
                    waiting: false,
                    pictures: covers.map(picture)
                ),
            ],
            pending: [],
            catalogLinked: true,
            waiting: false,
            cover: .saved,
            showsStrip: true,
            shown: nil
        )
    }
}
