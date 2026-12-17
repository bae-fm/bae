import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeGalleryTestSupport
@testable import baeTestSupport

@MainActor
struct CoverLightboxTests {
    /// The stack the test's window presents its layers on.
    let modals = ModalWindows(bugReporter: BugReports.recording())

    enum Opening: CaseIterable {
        case preview, thumbnail, space
    }

    @Test(
        "Browsing artwork does not apply a cover or dismiss its picker",
        arguments: Opening.allCases
    )
    func browseWithoutSaving(_ opening: Opening) async throws {
        let front = CoverGalleryFixture.front
        let booklet = CoverGalleryFixture.booklet
        let file = releaseFile(PreviewData.previewArtFile("Lightbox fixture"))
        var selected: BridgeCoverSelection?
        var dismissed = false
        let lightbox = LightboxImageLoad()
        // The lightbox opens on the cover selected, or on the booklet's
        // thumbnail clicked; the right arrow moves it to the image after.
        let opened = opening == .thumbnail ? booklet : front
        let moved = opening == .thumbnail ? file : booklet
        let gallery = CoverGalleryFixture(
            files: [file],
            lightbox: lightbox,
            onSelect: { selected = $0 },
            onDone: { dismissed = true }
        )
        try await withGallery(gallery) { window, host in
            try open(opening, window: window, host: host)
            // The keys below are for the lightbox, so they wait until it has
            // its image and is laid out.
            try await Wait.until { lightbox.ended(loading: opened.image) }
            try await SnapshotTestSupport.settle(host)
            // The lightbox is a window of its own, which takes the keys.
            let panel = try await LayerPanels.top(modals)
            let layer = try LayerPanels.content(of: panel)
            try await LayerPanels.focused(panel)
            // Return cannot save through the lightbox into the underlying picker.
            try HostedInput.keyEquivalent(.return, in: layer)
            #expect(selected == nil)
            try HostedInput.keyDown(.rightArrow, in: panel)
            try await Wait.until { lightbox.ended(loading: moved.image) }
            try HostedInput.keyDown(.escape, in: panel)
            try await LayerPanels.closed(modals)
            try await SnapshotTestSupport.settle(host)
            #expect(!dismissed && selected == nil)
            try await rereadShortcuts(window: window, host: host)
            try HostedInput.keyEquivalent(.return, in: host)
            try await SnapshotTestSupport.settle(host)
            #expect(
                selected
                    == (opening == .thumbnail
                        ? file.selection : booklet.selection)
            )
        }
    }

    /// The title of the cover the gallery's grid focuses.
    private func focusedTitle(in window: NSWindow) throws -> String? {
        try AccessibilityTree.read(of: window, subject: "the gallery").nodes
            .first { $0.selected == true }?
            .controlName
    }

    /// Returns the grid to the cover it focuses, by way of the first cover,
    /// which the picker already holds and so disables its button for. The
    /// hosted window is never key, so SwiftUI reads the shortcut's action
    /// again only when its button turns on, which in the app the window
    /// becoming key when the lightbox closes also does.
    func rereadShortcuts(window: NSWindow, host: NSView) async throws {
        let covers = ["Front", "Booklet"]
        let title = try focusedTitle(in: window)
        while try focusedTitle(in: window) != covers[0] {
            try HostedInput.keyDown(.rightArrow, in: window)
            try await SnapshotTestSupport.settle(host)
        }
        let back: HostedInput.Key =
            title == covers[1] ? .rightArrow : .leftArrow
        try HostedInput.keyDown(back, in: window)
        try await SnapshotTestSupport.settle(host)
    }

    @Test("Arrow keys browse the grid as soon as the sheet opens on it")
    func gridTakesKeysOnOpen() async throws {
        var selected: BridgeCoverSelection?
        let gallery = CoverGalleryFixture(onSelect: { selected = $0 })
        try await withGallery(gallery) { window, host in
            // Nothing clicked or opened first: the grid has the keys.
            try HostedInput.keyDown(.rightArrow, in: window)
            try await SnapshotTestSupport.settle(host)
            try HostedInput.keyEquivalent(.return, in: host)
            try await SnapshotTestSupport.settle(host)
            #expect(selected == CoverGalleryFixture.booklet.selection)
        }
    }

    /// Open the lightbox the way `opening` names: a click on the preview's
    /// picture, a double click on the Booklet tile, or the space bar.
    @MainActor
    func open(
        _ opening: Opening,
        window: NSWindow,
        host: NSView
    ) throws {
        switch opening {
        case .preview:
            try click(named: "View in lightbox", in: window, count: 1)
        case .thumbnail:
            try click(named: "Booklet", in: window, count: 1)
            try click(named: "Booklet", in: window, count: 2)
        case .space:
            try HostedInput.keyEquivalent(.space, in: host)
        }
    }

    /// Click the centre of the element the accessibility tree names `name`.
    @MainActor
    func click(named name: String, in window: NSWindow, count: Int) throws {
        let node = try #require(
            try AccessibilityTree.read(of: window, subject: "the gallery")
                .nodes.first { $0.controlName == name },
            "no element named \(name)"
        )
        try HostedInput.click(
            at: node.center(in: window),
            in: window,
            count: count
        )
    }

    @Test(
        "Opening the lightbox reads each image's copy and cuts no tiles until a zoom"
    )
    func originalImageSource() async throws {
        let item = CoverGalleryFixture.booklet
        let bytes = BoardArtwork.gradient(named: "Booklet")
        let reads = CallLog<String>()
        let cuts = CallLog<BridgeCoverImageSource>()
        let images = ImageStore(
            fetchRemoteImage: { image, _ in
                reads.record(image.url)
                return bytes
            },
            fetchPictureTiles: { source in
                cuts.record(source)
                throw ImageStoreUnavailable()
            }
        )
        let back = CoverGalleryFixture.remote("Back")
        let size = NSSize(width: 800, height: 600)
        try await SnapshotTestSupport.withHostedWindow(
            MacLightbox(
                place: LightboxPlace(
                    items: [item, back],
                    current: item,
                    neighbors: LightboxNeighbors(
                        previous: back.id,
                        next: back.id
                    )
                ),
                load: LightboxImageLoad(),
                onSelect: { _ in },
                onDismiss: {}
            )
            .lightboxLayerEnvironment(images)
            .modalWindows(modals)
            .frame(width: size.width, height: size.height),
            size: size
        ) { _, _ in
            try await Wait.until { reads.all.count >= 3 }
            let booklet = "https://images.example/Booklet-original.png"
            let back = "https://images.example/Back-original.png"
            // The stage decodes the current image to fit the screen, through
            // the image store, and core cuts tiles only for a zoom. Each
            // slot names its pixel size and core picks the copy.
            #expect(reads.all.contains(booklet))
            #expect(reads.all.contains(back))
            #expect(cuts.all.isEmpty)
        }
    }

    func releaseFile(_ file: BridgeFileVersion) -> GalleryPicture {
        GalleryPicture(
            id: .file(fileId: "scan-file"),
            image: .localFile(file),
            label: "scans/booklet.png",
            countLine: nil,
            selection: .releaseImage(fileId: "scan-file"),
            isCover: false,
            sourceLabel: "Your files"
        )
    }
}
