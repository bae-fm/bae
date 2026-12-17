import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ReleaseEditorInteractionTests {
    @Test("Done closes Change cover and keeps the editor open")
    func closesChangeCover() async throws {
        try await GridWindow.openFake(.landscape, handle: EditorMedia.handle())
        { run in
            try await EditorFixture.openEditor(in: run)
            let cover = try await run.layerControl(
                named: "Change cover",
                "the editor's cover"
            )
            try run.press(cover)
            _ = try await run.layerControl(
                named: "Use as cover",
                "the cover picker"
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
        try await GridWindow.openFake(.landscape, handle: EditorMedia.handle())
        { run in
            try await EditorFixture.openEditor(in: run)
            let image = try await run.layerControl(
                named: EditorMedia.back.name,
                "the image in the release editor"
            )
            try run.press(image)
            try await run.settled()
            let picker = try #require(image.window.attachedSheet)
            let viewer = try #require(
                picker.childWindows?.first { $0 is NSPanel && $0.isVisible }
            )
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
            try await EditorFixture.openEditor(in: run)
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

    @Test("The editor's cover opens Change cover")
    func opensChangeCover() async throws {
        try await GridWindow.openFake(.landscape, handle: EditorMedia.handle())
        { run in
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
                named: "Use as cover",
                "the cover picker's Use as cover button"
            )
            let picker = try #require(cover.window.attachedSheet)
            let words = try run.layerWords(in: picker)
            #expect(words.contains("Change cover"))
            #expect(words.contains(EditorMedia.front.name))
            EditorMedia.expectGallery(nil, in: run)
            #expect(run.calls("changeCover").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Use as cover writes the chosen image before Save")
    func usesImageAsCover() async throws {
        try await GridWindow.openFake(.landscape, handle: EditorMedia.handle())
        { run in
            try await EditorFixture.openEditor(in: run)
            let cover = try await run.layerControl(
                named: "Change cover",
                "the editor's cover"
            )
            try run.press(cover)
            let use = try await run.layerControl(
                named: "Use as cover",
                "the cover picker's Use as cover button"
            )
            let picker = try #require(cover.window.attachedSheet)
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
                fileId: EditorMedia.front.fileId
            )
            #expect(order == ["\(EditorMedia.releaseId), \(selection)"])
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(run.target.uiStore.sheets.count == 1)
            let words = try run.layerWords(in: cover.window)
            #expect(words.contains("Edit release"))
            #expect(
                run.calls("fetchLibraryImageBytes")
                    .contains {
                        $0.hasPrefix(
                            "\(EditorMedia.cover.id), \(EditorMedia.cover.version), "
                        )
                    }
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Images opens the selected file in the lightbox")
    func opensImageFromEditor() async throws {
        try await GridWindow.openFake(.landscape, handle: EditorMedia.handle())
        { run in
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
            let coverPicker = try #require(image.window.attachedSheet)
            #expect(
                try run.layerWords(in: coverPicker)
                    .contains(EditorMedia.back.name)
            )
            EditorMedia.expectGallery(EditorMedia.back.key, in: run)
            #expect(run.calls("changeCover").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The lightbox goes to the next picture")
    func advancesEditorLightbox() async throws {
        try await GridWindow.openFake(.landscape, handle: EditorMedia.handle())
        { run in
            try await EditorFixture.openEditor(in: run)
            let image = try await run.layerControl(
                named: EditorMedia.front.name,
                "the front image in Images"
            )
            try run.press(image)
            try await run.settled()
            let picker = try #require(image.window.attachedSheet)
            let viewer = try #require(
                picker.childWindows?.first { $0 is NSPanel && $0.isVisible }
            )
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
        try await GridWindow.openFake(
            .landscape,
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
            let viewer = try #require(
                picker.childWindows?.first { $0 is NSPanel && $0.isVisible }
            )
            let content = try #require(viewer.contentView)
            let zoom = try #require(
                SnapshotTestSupport.descendants(of: content)
                    .compactMap { $0 as? ZoomScrollView }.first
            )
            let visible = zoom.documentVisibleRect
            let over = try await run.overBudget(
                .releaseEditor(.zoomEditorLightbox)
            ) {
                let center = NSPoint(x: visible.midX, y: visible.midY)
                zoom.setMagnification(2, centeredAt: center)
                try await Wait.until(
                    by: ContinuousClock.now.advanced(by: .seconds(5))
                ) {
                    !run.calls("pictureTiles").isEmpty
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
            try await EditorFixture.openEditor(in: run)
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
            #expect(run.target.uiStore.document?.text == EditorMedia.document)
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
    static let cover = BridgeImageRef(
        id: "editor-picked-cover",
        version: "1",
        imageType: .cover
    )

    @MainActor
    static func handle(
        withImages: Bool = true,
        tileLevels: BridgePictureTiles? = nil
    ) throws -> FakeAppHandle {
        var opening = EditorFixture.opening()
        opening.images = withImages ? [front, back] : nil
        var changedHead = try #require(opening.head)
        changedHead.cover = cover
        let savedHead = changedHead
        let handle = EditorFixture.handle(
            opening: opening,
            gallery: gallery,
            picture: FakeAlbumPage.runCover,
            tileLevels: tileLevels
        )
        let albums = try #require(handle.albumArea)
        let editing = try #require(handle.editing() as? FakeReleaseEditing)
        handle.seedReleaseCoverRefresh(releaseId: releaseId)
        albums.seedReleaseMedia(
            releaseId: releaseId,
            documents: ["release-file-rip.log": document]
        ) { _ in
            editing.publishHead(savedHead)
        }
        return handle
    }

    @MainActor
    static func expectGallery(_ key: BridgeCoverKey?, in run: GridWindow) {
        let request = BridgeReleaseGalleryRequest(
            releaseId: releaseId,
            focus: key
        )
        #expect(run.calls("releaseGallery.setRelease").contains("\(request)"))
    }

    @MainActor
    static func control(_ name: String, in window: NSWindow, run: GridWindow)
        throws -> LayerControl
    {
        let nodes = try AccessibilityTree.layerNodes(in: window)
        let node = try #require(
            run.enabledControl(of: .button, among: nodes, named: { $0 == name })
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
                    isCover: false
                )
            }
        let focus = request.focus == back.key ? 1 : 0
        let neighbor = pictures[1 - focus].key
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
            cover: nil,
            showsStrip: true,
            shown: BridgeReleaseShown(
                picture: pictures[focus],
                group: .releaseFiles,
                position: UInt32(focus),
                total: 2,
                neighbours: BridgeGalleryNeighbours(
                    previous: neighbor,
                    next: neighbor
                )
            )
        )
    }
}
