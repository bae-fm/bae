import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGalleryTestSupport
@testable import baeTestSupport

@MainActor
struct CoverLightboxTests {
    /// The stack the test's window presents its layers on.
    let modals = ModalWindows(bugReporter: BugReports.recording())

    let answers = OwedAnswers()

    enum Opening: CaseIterable {
        case preview, thumbnail, space
    }

    @Test(
        "Browsing artwork does not apply a cover or dismiss its picker",
        AppHost.foreground,
        arguments: Opening.allCases
    )
    func browseWithoutSaving(_ opening: Opening) async throws {
        let front = CoverGalleryFixture.front
        let booklet = CoverGalleryFixture.booklet
        let file = releaseFile(CoverGalleryFixture.localFile)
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
            let panel = try await LayerPanels.top(modals)
            try await show(opened, with: lightbox, in: window)
            let layer = try LayerPanels.content(of: panel)
            try await LayerPanels.focused(panel)
            // Return cannot save through the lightbox into the underlying picker.
            try HostedInput.keyEquivalent(.return, in: layer)
            #expect(selected == nil)
            try HostedInput.keyDown(.rightArrow, in: panel)
            try await show(moved, with: lightbox, in: window)
            try HostedInput.keyDown(.escape, in: panel)
            try await LayerPanels.closed(modals)
            try await Wait.untilSettled(window: window, fake: answers)
            #expect(!dismissed && selected == nil)
            try await rereadShortcuts(window: window)
            try HostedInput.keyEquivalent(.return, in: host)
            try await Wait.untilSettled(window: window, fake: answers)
            #expect(
                selected
                    == (opening == .thumbnail
                        ? file.selection : booklet.selection)
            )
        }
    }

    /// Hand on each image response and check that the lightbox decoded
    /// the selected picture before inspecting its controls or tile requests.
    func show(
        _ picture: GalleryPicture,
        with lightbox: LightboxImageLoad,
        in window: NSWindow
    ) async throws {
        try await Wait.untilSettled(
            "the lightbox to display the picture",
            window: window,
            fake: answers
        ) {
            lightbox.phase(for: picture.image).image != nil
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
    func rereadShortcuts(window: NSWindow) async throws {
        // Front has Booklet to its right and the local file to its left.
        let title = try #require(try focusedTitle(in: window))
        let booklet = title == "Booklet"
        try HostedInput.keyDown(booklet ? .leftArrow : .rightArrow, in: window)
        try await Wait.untilSettled(window: window, fake: answers)
        try #require(try focusedTitle(in: window) == "Front")
        try HostedInput.keyDown(booklet ? .rightArrow : .leftArrow, in: window)
        try await Wait.untilSettled(window: window, fake: answers)
        #expect(try focusedTitle(in: window) == title)
    }

    @Test(
        "Arrow keys browse the grid as soon as the sheet opens on it",
        AppHost.foreground
    )
    func gridTakesKeysOnOpen() async throws {
        var selected: BridgeCoverSelection?
        let gallery = CoverGalleryFixture(onSelect: { selected = $0 })
        try await withGallery(gallery) { window, host in
            // Nothing clicked or opened first: the grid has the keys.
            try HostedInput.keyDown(.rightArrow, in: window)
            try await Wait.untilSettled(window: window, fake: answers)
            try HostedInput.keyEquivalent(.return, in: host)
            try await Wait.untilSettled(window: window, fake: answers)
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
        "Opening the lightbox reads each image's copy and cuts no tiles until a zoom",
        AppHost.foreground
    )
    func originalImageSource() async throws {
        let item = CoverGalleryFixture.booklet
        defer { answers.close() }
        let images = CoverGalleryFixture.imageStore(line: answers)
        let lightbox = LightboxImageLoad()
        let back = CoverGalleryFixture.remote("Back")
        guard case .remote(let booklet) = item.image,
            case .remote(let reverse) = back.image
        else {
            Issue.record("The gallery fixture needs two remote images")
            return
        }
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
                load: lightbox,
                onSelect: { _ in },
                onDismiss: {}
            )
            .lightboxLayerEnvironment(images)
            .modalWindows(modals)
            .frame(width: size.width, height: size.height),
            size: size,
            fake: answers
        ) { window, _ in
            #expect(lightbox.phase(for: item.image).image != nil)
            let calls = answers.calls.all
            let reads = calls.filter { $0.name == "fetchRemoteImageBytes" }
                .map(\.arguments).sorted()
            func request(_ image: BridgeRemoteImageSet, width: CGFloat)
                -> String
            {
                let pixels = ImageStore.pixelWidth(
                    pointSize: width,
                    displayScale: window.backingScaleFactor
                )
                return FakeImport.remoteImageArguments(
                    image: image,
                    pixels: UInt32(clamping: pixels)
                )
            }
            // The selected page needs its full display width as well as
            // the strip's thumbnail. The strip asks for both thumbnails.
            let expected = [
                request(booklet, width: size.width),
                request(booklet, width: 112),
                request(reverse, width: 112),
            ]
            .sorted()
            #expect(reads == expected)
            #expect(!calls.contains { $0.name == "pictureTiles" })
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
