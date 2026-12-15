import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import Fixtures
@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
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
        let front = remote("Front")
        let booklet = remote("Booklet")
        let path = PreviewData.previewArtPath("Lightbox fixture")
        let file = releaseFile(
            PreviewData.previewArtFile("Lightbox fixture")
        )
        let bytes = try Data(contentsOf: URL(fileURLWithPath: path))
        let recorder = Reads()
        let images = imageStore(serving: bytes, recording: recorder)
        var selected: BridgeCoverSelection?
        var dismissed = false
        let lightbox = LightboxImageLoad()
        // The lightbox opens on the cover selected, or on the booklet's
        // thumbnail clicked; the right arrow moves it to the image after.
        let opened = opening == .thumbnail ? booklet : front
        let moved = opening == .thumbnail ? file : booklet
        let size = NSSize(width: 960, height: 700)
        try await SnapshotTestSupport.withHostedWindow(
            FocusedGallery(
                content: gallery(remote: [front, booklet], files: [file])
            ) { content, onFocus in
                MacCoverGallery(
                    content: content,
                    onFocus: onFocus,
                    selectedCover: front.selection,
                    lightboxLoad: lightbox,
                    onSelect: { selected = $0 },
                    onDone: { dismissed = true }
                )
            }
            .lightboxLayerEnvironment(images)
            .modalWindows(modals)
            .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            // The covers load after the first layout; the click is aimed at
            // them, so it waits until both remote ones are read and laid out.
            try await Wait.until {
                Set(recorder.reads.map(\.url)).count >= 2
            }
            try await SnapshotTestSupport.settle(host)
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
        let front = remote("Front")
        let booklet = remote("Booklet")
        let bytes = try Data(
            contentsOf: URL(
                fileURLWithPath: PreviewData.previewArtPath("Booklet")
            )
        )
        let recorder = Reads()
        let images = ImageStore(fetchRemoteImage: { image, _ in
            recorder.read(Read(url: image.url))
            return bytes
        })
        var selected: BridgeCoverSelection?
        let size = NSSize(width: 960, height: 700)
        try await SnapshotTestSupport.withHostedWindow(
            FocusedGallery(
                content: gallery(remote: [front, booklet], files: [])
            ) { content, onFocus in
                MacCoverGallery(
                    content: content,
                    onFocus: onFocus,
                    selectedCover: front.selection,
                    lightboxLoad: LightboxImageLoad(),
                    onSelect: { selected = $0 },
                    onDone: {}
                )
            }
            .lightboxLayerEnvironment(images)
            .modalWindows(modals)
            .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            try await Wait.until {
                Set(recorder.reads.map(\.url)).count >= 2
            }
            try await SnapshotTestSupport.settle(host)
            // Nothing clicked or opened first: the grid has the keys.
            try HostedInput.keyDown(.rightArrow, in: window)
            try await SnapshotTestSupport.settle(host)
            try HostedInput.keyEquivalent(.return, in: host)
            try await SnapshotTestSupport.settle(host)
            #expect(selected == booklet.selection)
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
        let item = remote("Booklet")
        let bytes = try Data(
            contentsOf: URL(
                fileURLWithPath: PreviewData.previewArtPath("Booklet")
            )
        )
        let recorder = Reads()
        let images = ImageStore(
            fetchRemoteImage: { image, _ in
                recorder.read(Read(url: image.url))
                return bytes
            },
            fetchPictureTiles: { source in
                recorder.cut(source)
                throw ImageStoreUnavailable()
            }
        )
        let back = remote("Back")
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
            try await Wait.until { recorder.reads.count >= 3 }
            let reads = recorder.reads
            let booklet = "https://images.example/Booklet-original.png"
            let back = "https://images.example/Back-original.png"
            // The stage decodes the current image to fit the screen, through
            // the image store, and core cuts tiles only for a zoom. Each
            // slot names its pixel size and core picks the copy.
            #expect(reads.contains { $0.url == booklet })
            #expect(reads.contains { $0.url == back })
            #expect(recorder.cuts.isEmpty)
        }
    }

    struct Read: Equatable {
        let url: String
    }

    /// What an image store asked for: each provider image read, and each
    /// image it asked to be cut into tiles.
    final class Reads: Sendable {
        private let readLog = CallLog<Read>()
        private let cutLog = CallLog<BridgeCoverImageSource>()

        var reads: [Read] { readLog.all }
        var cuts: [BridgeCoverImageSource] { cutLog.all }

        func read(_ read: Read) { readLog.record(read) }

        func cut(_ source: BridgeCoverImageSource) { cutLog.record(source) }
    }
}

extension CoverLightboxTests {
    /// An image store that serves `bytes` for every picture, and records each
    /// provider image it is asked for.
    func imageStore(serving bytes: Data, recording recorder: Reads)
        -> ImageStore
    {
        ImageStore(
            fetchRemoteImage: { image, _ in
                recorder.read(Read(url: image.url))
                return bytes
            },
            fetchPicture: { _, _, _ in bytes }
        )
    }

    /// The gallery that core returns for each focus: a Discogs section
    /// holding `remote` and a release files section holding `files`, shown on
    /// the focused picture, else the first.
    func gallery(
        remote: [GalleryPicture],
        files: [GalleryPicture]
    ) -> (BridgeCoverKey?) -> GalleryContent {
        let groups = [
            GallerySection(
                title: "Discogs",
                items: remote,
                count: remote.count
            ),
            GallerySection(
                title: "Your files",
                items: files,
                count: files.count
            ),
        ]
        .filter { !$0.items.isEmpty }
        let pictures = groups.flatMap(\.items)
        return { focus in
            GalleryContent(
                groups: groups,
                catalogLinked: true,
                isWaiting: false,
                showsStrip: true,
                shown:
                    FocusedPicture.of(
                        pictures,
                        key: \.id,
                        focus: focus,
                        initial: nil
                    )
                    .map {
                        GalleryShown(
                            picture: $0.picture,
                            position: Int($0.position),
                            total: Int($0.total),
                            neighbors: $0.neighbours.map {
                                LightboxNeighbors(
                                    previous: $0.previous,
                                    next: $0.next
                                )
                            }
                        )
                    }
            )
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

    func remote(_ name: String) -> GalleryPicture {
        let image = BridgeRemoteImageSet(
            url: "https://images.example/\(name)-original.png",
            downscaled: [
                BridgeDownscaledCopy(
                    url: "https://images.example/\(name)-thumb.png",
                    maxEdge: 150
                )
            ]
        )
        let choice = PreviewData.catalogCoverChoice(image, source: .discogs)
        return GalleryPicture(
            id: .remote(url: image.url),
            image: ImageContent(bridge: choice.image),
            label: name,
            countLine: nil,
            selection: choice.selection,
            isCover: false,
            sourceLabel: "Discogs"
        )
    }
}

/// A gallery view that keeps the picture the person focuses, as the sheet's
/// state does, and answers each focus with `content`: the view `gallery`
/// builds over the content and the call that focuses a picture.
struct FocusedGallery: View {
    let content: (BridgeCoverKey?) -> GalleryContent
    let gallery:
        (GalleryContent, @escaping (BridgeCoverKey) -> Void) ->
            MacCoverGallery

    @State
    private var focused: BridgeCoverKey?

    var body: some View {
        gallery(content(focused)) { focused = $0 }
    }
}
