import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ReleaseEditorInteractionTests {
    @Test("Done closes Change cover and keeps the editor open")
    func closesChangeCover() async throws {
        try await EditorFixture.open(handle: EditorMedia.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let cover = try await run.layerControl(
                named: "Change cover",
                "the editor's cover"
            )
            try run.press(cover)
            _ = try await run.layerControl(
                named: "Done",
                "the cover picker's Done button"
            )
            let picker = try #require(cover.window.attachedSheet)
            let done = try EditorMedia.control("Done", in: picker, run: run)
            let over = try await run.overBudget(
                .releaseEditor(.closeEditorCoverPicker)
            ) {
                try run.press(done)
            }
            #expect(run.window.attachedSheet === cover.window)
            #expect(cover.window.attachedSheet == nil)
            #expect(
                try run.layerWords(in: cover.window).contains("Edit release")
            )
            #expect(run.calls("changeCover").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Escape closes the lightbox and returns to the cover picker")
    func closesEditorLightbox() async throws {
        try await EditorFixture.open(handle: EditorMedia.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let image = try await run.layerControl(
                named: EditorMedia.back.name,
                "the image in the release editor"
            )
            try run.press(image)
            try await run.settled()
            let picker = try #require(image.window.attachedSheet)
            let viewer = try EditorMedia.lightbox(in: picker)
            let over = try await run.overBudget(
                .releaseEditor(.closeEditorLightbox)
            ) {
                try HostedInput.keyDown(.escape, in: viewer)
            }
            #expect(!viewer.isVisible)
            #expect(image.window.attachedSheet === picker)
            #expect(try run.layerWords(in: picker).contains("Change cover"))
            #expect(run.calls("changeCover").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Done closes the document and returns to Files")
    func closesReleaseDocument() async throws {
        try await GridWindow.openFake(
            .portrait,
            handle: EditorMedia.handle(withImages: false)
        ) { run in
            try await EditorFixture.withEditorOnPage(in: run) {
                let log = try await run.layerControl(
                    named: "rip.log",
                    "the release log in Files"
                )
                try run.press(log)
                try await Wait.until(
                    by: ContinuousClock.now.advanced(by: .seconds(5))
                ) {
                    !run.calls("readReleaseDocument").isEmpty
                }
                let text = try await run.layerElement(EditorMedia.document)
                let done = try EditorMedia.control(
                    "Done",
                    in: text.window,
                    run: run
                )
                let over = try await run.overBudget(
                    .releaseEditor(.closeEditorDocument)
                ) {
                    try run.press(done)
                }
                #expect(!text.window.isVisible)
                #expect(run.window.attachedSheet === log.window)
                #expect(try run.layerWords(in: log.window).contains("Files"))
                #expect(run.calls("readReleaseDocument").count == 1)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The editor's cover opens Change cover")
    func opensChangeCover() async throws {
        try await EditorFixture.open(handle: EditorMedia.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let cover = try await run.layerControl(
                named: "Change cover",
                "the editor's cover"
            )
            let over = try await run.overBudget(
                .releaseEditor(.openEditorCoverPicker)
            ) {
                try run.press(cover)
            }
            _ = try await run.layerControl(
                named: "Done",
                "the cover picker's Done button"
            )
            let picker = try #require(cover.window.attachedSheet)
            let words = try run.layerWords(in: picker)
            #expect(words.contains("Change cover"))
            #expect(words.contains(EditorMedia.front.name))
            // The picker opens on the saved cover, so it offers no change.
            #expect(
                try run.enabledLayerControl(named: "Use as cover", in: picker)
                    == nil
            )
            EditorMedia.expectGallery(nil, in: run)
            #expect(run.calls("changeCover").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Use as cover writes the chosen image before Save")
    func usesImageAsCover() async throws {
        try await EditorFixture.open(handle: EditorMedia.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let cover = try await run.layerControl(
                named: "Change cover",
                "the editor's cover"
            )
            try run.press(cover)
            _ = try await run.layerControl(
                named: "Done",
                "the cover picker's Done button"
            )
            let picker = try #require(cover.window.attachedSheet)
            // The picker opens on the saved cover, so choose the other one.
            try await run.settled()
            try run.press(
                try EditorMedia.control(
                    EditorMedia.back.name,
                    in: picker,
                    run: run
                )
            )
            try await run.settled()
            let use = try EditorMedia.control(
                "Use as cover",
                in: picker,
                run: run
            )
            #expect(try !EditorMedia.drawsNewCover(in: cover.window))
            #expect(EditorMedia.fetched(EditorMedia.openingCover, in: run))
            #expect(!EditorMedia.fetched(EditorMedia.cover, in: run))
            let over = try await run.overBudget(
                .releaseEditor(.changeCoverInEditor)
            ) {
                try run.press(LayerControl(window: picker, node: use.node))
                try await Wait.until(
                    by: ContinuousClock.now.advanced(by: .seconds(5))
                ) {
                    !run.calls("changeCover").isEmpty
                }
            }
            let order = run.calls("changeCover")
            let selection = BridgeCoverSelection.releaseImage(
                fileId: EditorMedia.back.fileId
            )
            #expect(order == ["\(EditorMedia.releaseId), \(selection)"])
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(run.target.uiStore.sheets.count == 1)
            let words = try run.layerWords(in: cover.window)
            #expect(words.contains("Edit release"))
            #expect(EditorMedia.fetched(EditorMedia.cover, in: run))
            try await run.settled("the editor to draw the new cover") {
                try EditorMedia.drawsNewCover(in: cover.window)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Images opens the selected file in the lightbox")
    func opensImageFromEditor() async throws {
        try await EditorFixture.open(handle: EditorMedia.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let image = try await run.layerControl(
                named: EditorMedia.back.name,
                "the back image in Images"
            )
            #expect(try run.layerWords(in: image.window).contains("Images"))
            let over = try await run.overBudget(
                .releaseEditor(.openImageInEditor)
            ) {
                try run.press(image)
            }
            let picker = try #require(image.window.attachedSheet)
            let viewer = try EditorMedia.lightbox(in: picker)
            #expect(
                try run.layerWords(in: viewer).contains(EditorMedia.back.name)
            )
            EditorMedia.expectGallery(EditorMedia.back.key, in: run)
            #expect(run.calls("changeCover").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The lightbox goes to the next picture")
    func advancesEditorLightbox() async throws {
        try await EditorFixture.open(handle: EditorMedia.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let image = try await run.layerControl(
                named: EditorMedia.front.name,
                "the front image in Images"
            )
            try run.press(image)
            try await run.settled()
            let picker = try #require(image.window.attachedSheet)
            let viewer = try EditorMedia.lightbox(in: picker)
            #expect(
                try run.layerWords(in: viewer).contains(EditorMedia.front.name)
            )
            let over = try await run.overBudget(
                .releaseEditor(.advanceEditorLightbox)
            ) {
                try HostedInput.keyDown(.rightArrow, in: viewer)
            }
            EditorMedia.expectGallery(EditorMedia.back.key, in: run)
            #expect(
                try run.layerWords(in: viewer).contains(EditorMedia.back.name)
            )
            #expect(run.calls("changeCover").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Zooming the editor lightbox asks for tiles of its current picture")
    func zoomsEditorLightbox() async throws {
        try await EditorFixture.open(
            handle: EditorMedia.handle(tileLevels: EditorMedia.tiles)
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let image = try await run.layerControl(
                named: EditorMedia.back.name,
                "the image in the release editor"
            )
            try run.press(image)
            try await run.settled()
            let picker = try #require(image.window.attachedSheet)
            let viewer = try EditorMedia.lightbox(in: picker)
            let content = try #require(viewer.contentView)
            let zoom = try #require(
                SnapshotTestSupport.descendants(of: content)
                    .compactMap { $0 as? ZoomScrollView }.first
            )
            let visible = zoom.documentVisibleRect
            try await run.focus(viewer)
            let over = try await run.overBudget(
                .releaseEditor(.zoomEditorLightbox)
            ) {
                let location = zoom.convert(zoom.bounds.center, to: nil)
                let frameView = try #require(content.superview)
                let responder = try #require(frameView.hitTest(location))
                let pinch: [(NSEvent.Phase, CGFloat)] = [
                    (.began, 0), (.changed, 1), (.ended, 0),
                ]
                for (step, (phase, amount)) in pinch.enumerated() {
                    responder.magnify(
                        with: MagnificationEvent(
                            phase: phase,
                            amount: amount,
                            location: location,
                            window: viewer,
                            timestamp: TimeInterval(step + 1)
                        )
                    )
                }
            }
            let picture = BridgeCoverImageSource.releaseImage(
                releaseId: EditorMedia.releaseId,
                source: EditorMedia.back.source
            )
            #expect(run.calls("pictureTiles") == ["\(picture)"])
            #expect(zoom.isZoomed)
            #expect(zoom.documentVisibleRect.width < visible.width)
            #expect(
                run.calls("pictureTile")
                    .contains { $0.hasPrefix("\(picture), ") }
            )
            #expect(
                try run.layerWords(in: viewer).contains(EditorMedia.back.name)
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Files opens a release document")
    func opensReleaseDocument() async throws {
        try await GridWindow.openFake(
            .portrait,
            handle: EditorMedia.handle(withImages: false)
        ) { run in
            try await EditorFixture.withEditorOnPage(in: run) {
                let log = try await run.layerControl(
                    named: "rip.log",
                    "the release log in Files"
                )
                #expect(try run.layerWords(in: log.window).contains("Files"))
                let over = try await run.overBudget(
                    .releaseEditor(.readEditorDocument)
                ) {
                    try run.press(log)
                    try await Wait.until(
                        by: ContinuousClock.now.advanced(by: .seconds(5))
                    ) {
                        !run.calls("readReleaseDocument").isEmpty
                    }
                }
                #expect(run.target.uiStore.document?.name == "rip.log")
                #expect(
                    run.target.uiStore.document?.text == EditorMedia.document
                )
                let document = try await run.layerElement(EditorMedia.document)
                #expect(document.window !== log.window)
                #expect(
                    run.calls("readReleaseDocument") == [
                        "\(EditorMedia.releaseId), release-file-rip.log"
                    ]
                )
                #expect(run.window.attachedSheet === log.window)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

private enum EditorMedia {
    static let releaseId = EditorFixture.album.release.id
    static let front = image("front")
    static let back = image("back-cover")
    static let document = "The audio copy completed."
    static let tiles = BridgePictureTiles(
        tileEdge: 512,
        levels: [
            BridgeTileLevel(width: 4096, height: 4096, columns: 8, rows: 8),
            BridgeTileLevel(width: 2048, height: 2048, columns: 4, rows: 4),
            BridgeTileLevel(width: 1024, height: 1024, columns: 2, rows: 2),
            BridgeTileLevel(width: 512, height: 512, columns: 1, rows: 1),
        ]
    )
    static let openingCover = BridgeImageRef(
        id: releaseId,
        version: "1",
        imageType: .cover
    )
    static let cover = BridgeImageRef(
        id: releaseId,
        version: "2",
        imageType: .cover
    )

    @MainActor
    static func handle(
        withImages: Bool = true,
        tileLevels: BridgePictureTiles? = nil
    ) throws -> FakeAppHandle {
        var opening = EditorFixture.opening
        opening.images = withImages ? [front, back] : nil
        var head = try #require(opening.head)
        head.cover = openingCover
        opening.head = head
        head.cover = cover
        let savedHead = head
        let newCover = try PngFixture.bytes(
            width: 64,
            height: 64,
            color: CGColor(srgbRed: 1, green: 0, blue: 1, alpha: 1)
        )
        return EditorFixture.handle(
            opening: opening,
            gallery: gallery,
            picture: FakeAlbumPage.runCover,
            tileLevels: tileLevels,
            prepare: { handle, albums, editing in
                handle.seedReleaseCoverRefresh(releaseId: releaseId)
                handle.seedCover(newCover, of: cover)
                albums.seedReleaseMedia(
                    releaseId: releaseId,
                    documents: ["release-file-rip.log": document]
                ) { _ in
                    editing.publishHead(savedHead)
                }
            }
        )
    }

    @MainActor
    static func fetched(_ cover: BridgeImageRef, in run: HarnessWindow) -> Bool
    {
        run.calls("fetchLibraryImageBytes")
            .contains {
                $0.hasPrefix("\(cover.id), \(cover.version), ")
            }
    }

    /// Whether `window`'s layers hold the magenta of the new cover.
    @MainActor
    static func drawsNewCover(in window: NSWindow) throws -> Bool {
        let layer = try #require(window.contentView?.layer)
        let width = Int(layer.bounds.width)
        let height = Int(layer.bounds.height)
        let space = try #require(CGColorSpace(name: CGColorSpace.sRGB))
        let context = try #require(
            CGContext(
                data: nil,
                width: width,
                height: height,
                bitsPerComponent: 8,
                bytesPerRow: width * 4,
                space: space,
                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
            )
        )
        layer.render(in: context)
        let drawn = NSBitmapImageRep(
            cgImage: try #require(context.makeImage())
        )
        return (0..<height)
            .contains { y in
                (0..<width)
                    .contains { x in
                        guard let color = drawn.colorAt(x: x, y: y)
                        else { return false }
                        return color.redComponent > 0.9
                            && color.greenComponent < 0.2
                            && color.blueComponent > 0.9
                    }
            }
    }

    @MainActor
    static func lightbox(in picker: NSWindow) throws -> NSWindow {
        try #require(
            picker.childWindows?.first { $0 is NSPanel && $0.isVisible },
            "The selected picture should appear in a visible lightbox."
        )
    }

    @MainActor
    static func expectGallery(_ key: BridgeCoverKey?, in run: HarnessWindow) {
        let request = BridgeReleaseGalleryRequest(
            releaseId: releaseId,
            focus: key
        )
        #expect(run.calls("releaseGallery.setRelease").contains("\(request)"))
    }

    @MainActor
    static func control(_ name: String, in window: NSWindow, run: HarnessWindow)
        throws -> LayerControl
    {
        let node = try #require(
            try run.enabledLayerControl(named: name, in: window)
        )
        return LayerControl(window: window, node: node)
    }

    private static func image(_ stem: String) -> BridgeReleaseImage {
        BridgeReleaseImage(
            fileId: stem,
            name: "\(stem).png",
            source: .releaseFile(fileId: stem),
            key: .file(fileId: stem)
        )
    }

    private static func gallery(_ request: BridgeReleaseGalleryRequest)
        -> BridgeReleaseGallery
    {
        let pictures = [front, back]
            .map { image in
                BridgeReleasePicture(
                    key: image.key,
                    image: .releaseImage(
                        releaseId: releaseId,
                        source: image.source
                    ),
                    name: .file(name: image.name),
                    selection: .releaseImage(fileId: image.fileId),
                    isCover: image.key == front.key
                )
            }
        return BridgeReleaseGallery(
            groups: [
                .init(
                    kind: .releaseFiles,
                    count: 2,
                    waiting: false,
                    pictures: pictures
                )
            ],
            pending: [],
            catalogLinked: false,
            waiting: false,
            cover: front.key,
            showsStrip: true,
            shown: nil
        )
        .shown(focus: request.focus)
    }
}

// AppKit delivers a pinch to the view under the gesture through magnify(with:).
// NSEvent does not expose a factory for a magnification gesture.
private final class MagnificationEvent: NSEvent, @unchecked Sendable {
    private let gesturePhase: Phase
    private let amount: CGFloat
    private let location: NSPoint
    private let target: NSWindow
    private let time: TimeInterval

    init(
        phase: Phase,
        amount: CGFloat,
        location: NSPoint,
        window: NSWindow,
        timestamp: TimeInterval
    ) {
        time = timestamp
        gesturePhase = phase
        self.amount = amount
        self.location = location
        target = window
        super.init()
    }

    required init?(coder: NSCoder) { return nil }

    override var type: EventType { .magnify }
    override var phase: Phase { gesturePhase }
    override var magnification: CGFloat { amount }
    override var locationInWindow: NSPoint { location }
    override var window: NSWindow? { target }
    override var timestamp: TimeInterval { time }
    override var modifierFlags: ModifierFlags { [] }
}
