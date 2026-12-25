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
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ReleaseEditorPressingInteractionTests {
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
            let done = try run.listedControl(named: "Done", in: picker)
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
        try await Self.closesTheDocument { run, viewer in
            let done = try run.listedControl(named: "Done", in: viewer)
            return { try run.press(done) }
        }
    }

    @Test("Escape closes the open document")
    func escapeClosesReleaseDocument() async throws {
        try await Self.closesTheDocument { _, viewer in
            { try HostedInput.keyDown(.escape, in: viewer) }
        }
    }

    /// Opens the release's log in the document viewer over the editor,
    /// performs what `closing` returns for the viewer's window, and expects
    /// the editor's Files back.
    private static func closesTheDocument(
        closing:
            @MainActor (HarnessWindow, NSWindow) throws ->
            @MainActor () throws -> Void
    ) async throws {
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
                let close = try closing(run, text.window)
                let over = try await run.overBudget(
                    .releaseEditor(.closeEditorDocument)
                ) {
                    try close()
                }
                #expect(!text.window.isVisible)
                #expect(run.target.uiStore.document == nil)
                #expect(run.window.attachedSheet === log.window)
                #expect(try run.layerWords(in: log.window).contains("Files"))
                #expect(run.calls("readReleaseDocument").count == 1)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A document that cannot be read says why")
    func aFailedDocumentReadSaysWhy() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "busy"
        )
        let handle = try EditorMedia.handle(withImages: false)
        try #require(handle.albumArea).readReleaseDocumentError
            .change { $0 = refusal }
        try await GridWindow.openFake(.portrait, handle: handle) { run in
            try await EditorFixture.withEditorOnPage(in: run) {
                let log = try await run.layerControl(
                    named: "rip.log",
                    "the release log in Files"
                )
                let over = try await run.overBudget(
                    .releaseEditor(.refuseEditorDocument),
                    settling: "the failed read to show",
                    until: { log.window.attachedSheet != nil }
                ) {
                    try run.press(log)
                }
                let alert = try #require(log.window.attachedSheet)
                let line = try #require(DisplayError(refusal)).line
                let words = try run.alertWords(in: alert)
                #expect(
                    words.contains {
                        $0.contains("Could not read rip.log: \(line)")
                    },
                    "the alert says \(words)"
                )
                #expect(run.target.uiStore.document == nil)
                HostedInput.press(try run.button("OK", of: alert))
                try await run.settled("the alert to close") {
                    log.window.attachedSheet == nil
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Closing the editor stops the pressing it applies")
    func closingTheEditorStopsAnApply() async throws {
        try await EditorFixture.open(
            handle: EditorMedia.searchingHandle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            try await Self.pickAPressingThatKeepsApplying(in: run)
            let close = try await run.layerControl(
                named: "Close",
                "the editor's Close button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.closeReleaseEditorWhileApplying),
                settling: "the editor to close and its apply to stop",
                until: {
                    run.window.attachedSheet == nil
                        && !run.app.line.waitingCalls.contains {
                            $0.name == "applyReleaseEditCatalog"
                        }
                }
            ) {
                try run.press(close)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Find release in Change cover keeps the search that is open")
    func findingAReleaseFromTheCoverKeepsAnOpenSearch() async throws {
        try await EditorFixture.open(
            handle: EditorMedia.searchingHandle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let editor = try await Self.searchedPressing(in: run).window
            let picker = try await EditorMedia.pickerFromImage(in: run)
            let find = try run.listedControl(
                named: "Find release…",
                in: picker
            )
            let over = try await run.overBudget(
                .releaseEditor(.findReleaseFromCover),
                settling: "the cover picker to close",
                until: { editor.attachedSheet == nil }
            ) {
                try run.press(find)
            }
            let words = try run.layerWords(in: editor)
            #expect(words.contains("Back"))
            #expect(words.contains { $0.contains("6006-2") })
            #expect(run.calls("import.startCandidateSearch").count == 1)
            #expect(run.calls("import.endReleaseIdentification").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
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
                try run.listedControl(named: EditorMedia.back.name, in: picker)
            )
            try await run.settled()
            let use = try run.listedControl(named: "Use as cover", in: picker)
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
            let (viewer, zoom) = try await EditorMedia.openZoomableLightbox(
                in: run
            )
            let visible = zoom.documentVisibleRect
            try await run.focus(viewer)
            let over = try await run.overBudget(
                .releaseEditor(.zoomEditorLightbox)
            ) {
                try HostedInput.pinch(
                    by: 1,
                    at: zoom.convert(zoom.bounds.center, to: nil),
                    in: viewer
                )
            }
            let picture = EditorMedia.backPicture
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

    @Test(
        "A double-click zooms the editor lightbox's picture to its own pixels about the point clicked"
    )
    func doubleClickZoomsEditorLightbox() async throws {
        try await EditorFixture.open(
            handle: EditorMedia.handle(tileLevels: EditorMedia.largeTiles)
        ) { run in
            let (viewer, zoom) = try await EditorMedia.openZoomableLightbox(
                in: run
            )
            let picture = zoom.picture
            let clicked = EditorMedia.pointToClick(on: picture)
            let pointer = picture.convert(clicked, to: nil)
            try await run.focus(viewer)
            let over = try await run.overBudget(
                .releaseEditor(.doubleClickEditorLightbox)
            ) {
                try HostedInput.doubleClick(at: pointer, in: viewer)
                try await run.settled(
                    "the double-click to zoom to the picture's pixels"
                ) { EditorMedia.showsOwnPixels(zoom) }
            }
            EditorMedia.expect(clicked, of: picture, isAt: pointer)
            #expect(
                run.calls("pictureTiles") == ["\(EditorMedia.backPicture)"]
            )
            #expect(
                run.calls("pictureTile")
                    .contains {
                        $0.hasPrefix("\(EditorMedia.backPicture), ")
                    }
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A double-click on the editor lightbox's zoomed picture fits it again"
    )
    func doubleClickFitsZoomedEditorLightbox() async throws {
        try await EditorFixture.open(
            handle: EditorMedia.handle(tileLevels: EditorMedia.largeTiles)
        ) { run in
            let (viewer, zoom) = try await EditorMedia.openZoomableLightbox(
                in: run
            )
            let pointer = zoom.picture.convert(
                EditorMedia.pointToClick(on: zoom.picture),
                to: nil
            )
            try await run.focus(viewer)
            try HostedInput.doubleClick(at: pointer, in: viewer)
            try await run.settled(
                "the double-click to zoom to the picture's pixels"
            ) { EditorMedia.showsOwnPixels(zoom) }

            let over = try await run.overBudget(
                .releaseEditor(.doubleClickZoomedEditorLightbox)
            ) {
                try HostedInput.doubleClick(at: pointer, in: viewer)
                try await run.settled(
                    "the double-click on the zoomed picture to fit it"
                ) { zoom.magnification == 1 }
            }
            #expect(
                run.calls("pictureTiles") == ["\(EditorMedia.backPicture)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A double-click before the picture's size arrives zooms to twice the fitted size, then to the picture's pixels"
    )
    func doubleClickBeforeTheSizeZoomsEditorLightbox() async throws {
        try await EditorFixture.open(
            handle: EditorMedia.handle(tileLevels: EditorMedia.largeTiles)
        ) { run in
            let (viewer, zoom) = try await EditorMedia.openZoomableLightbox(
                in: run
            )
            let picture = zoom.picture
            let clicked = EditorMedia.pointToClick(on: picture)
            let pointer = picture.convert(clicked, to: nil)
            try await run.focus(viewer)

            try HostedInput.doubleClick(at: pointer, in: viewer)
            // The wait hands on no answer, so the levels stay in the fake.
            try await Wait.until(
                "the double-click to zoom to twice the fit",
                notices: [
                    Wait.Notice(
                        NSView.boundsDidChangeNotification,
                        of: zoom.contentView
                    )
                ]
            ) { zoom.magnification == 2 }

            try await run.settled("the picture to grow to its own pixels") {
                EditorMedia.showsOwnPixels(zoom)
            }
            EditorMedia.expect(clicked, of: picture, isAt: pointer)
        }
    }

    @Test("Find release is off while the editor applies a pressing")
    func aRunningApplyTurnsFindReleaseOff() async throws {
        try await EditorFixture.open(
            handle: EditorMedia.searchingHandle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            try await Self.pickAPressingThatKeepsApplying(in: run)
            let picker = try await EditorMedia.pickerFromImage(in: run)
            let find = try #require(
                try AccessibilityTree.layerNodes(in: picker)
                    .first { run.names($0).contains("Find release…") },
                "Change cover offers no Find release…"
            )
            #expect(!find.enabled)

            #expect(
                run.app.line.handOnHeld(call: "applyReleaseEditCatalog")
            )
            try await run.settled("Find release… to turn on") {
                try run.enabledLayerControl(
                    named: "Find release…",
                    in: picker
                ) != nil
            }
        }
    }

    /// Searches the catalog and picks a pressing, whose apply waits until the
    /// test hands on `applyReleaseEditCatalog`.
    static func pickAPressingThatKeepsApplying(in run: HarnessWindow)
        async throws
    {
        let pressing = try await searchedPressing(in: run)
        run.app.line.hold(call: "applyReleaseEditCatalog")
        try run.press(pressing)
        try await run.settled("the pressing to be applied") {
            !run.calls("applyReleaseEditCatalog").isEmpty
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

enum EditorMedia {
    static let releaseId = EditorFixture.album.release.id
    static let front = image("front")
    static let back = image("back-cover")
    static let document = "The audio copy completed."
    static let tiles = BridgePictureTiles(
        tileEdge: 512,
        levels: [
            BridgeTileLevel(width: 2048, height: 2048, columns: 4, rows: 4),
            BridgeTileLevel(width: 1024, height: 1024, columns: 2, rows: 2),
            BridgeTileLevel(width: 512, height: 512, columns: 1, rows: 1),
        ]
    )
    /// A picture whose own pixels reach past twice its fitted size in the
    /// test's window.
    static let largeTiles = BridgePictureTiles(
        tileEdge: 512,
        levels: [
            BridgeTileLevel(width: 4096, height: 4096, columns: 8, rows: 8),
            BridgeTileLevel(width: 2048, height: 2048, columns: 4, rows: 4),
            BridgeTileLevel(width: 1024, height: 1024, columns: 2, rows: 2),
            BridgeTileLevel(width: 512, height: 512, columns: 1, rows: 1),
        ]
    )
    static let backPicture = BridgeCoverImageSource.releaseImage(
        releaseId: releaseId,
        source: back.source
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

    /// `handle`, whose catalog search answers with
    /// `ReleaseEditorPressingInteractionTests.settledSearch`.
    @MainActor
    static func searchingHandle() throws -> FakeAppHandle {
        let handle = try handle()
        handle.fakeImport.candidateSearch.answer.change {
            $0 = ReleaseEditorPressingInteractionTests.settledSearch
        }
        return handle
    }

    /// Opens Change cover from the back image of the release editor, closes
    /// the lightbox it opens on, and returns the sheet's window.
    @MainActor
    static func pickerFromImage(in run: HarnessWindow) async throws
        -> NSWindow
    {
        let image = try await run.layerControl(
            named: back.name,
            "the image in the release editor"
        )
        try run.press(image)
        try await run.settled()
        let picker = try #require(image.window.attachedSheet)
        try HostedInput.keyDown(.escape, in: try lightbox(in: picker))
        try await run.settled()
        return picker
    }

    /// Opens the back image of the release editor in the lightbox, and returns
    /// the lightbox's window and the view that zooms its picture.
    @MainActor
    static func openZoomableLightbox(in run: HarnessWindow) async throws
        -> (NSWindow, ZoomScrollView)
    {
        try await EditorFixture.openEditor(in: run)
        let image = try await run.layerControl(
            named: back.name,
            "the image in the release editor"
        )
        try run.press(image)
        try await run.settled()
        let picker = try #require(image.window.attachedSheet)
        let viewer = try lightbox(in: picker)
        let content = try #require(viewer.contentView)
        let zoom = try #require(
            SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? ZoomScrollView }.first
        )
        return (viewer, zoom)
    }

    /// The point of `picture` that a test double-clicks: off its centre, so
    /// that a zoom about the centre would move it.
    @MainActor
    static func pointToClick(on picture: ZoomedPictureView) -> CGPoint {
        CGPoint(
            x: picture.bounds.width * 0.4,
            y: picture.bounds.height * 0.4
        )
    }

    /// Whether `zoom` shows one pixel of `largeTiles`' picture on each screen
    /// pixel.
    @MainActor
    static func showsOwnPixels(_ zoom: ZoomScrollView) -> Bool {
        guard let window = zoom.window else { return false }
        let shown = zoom.picture.convert(zoom.picture.bounds, to: nil).width
        let pixels = CGFloat(largeTiles.levels[0].width)
        return abs(shown * window.backingScaleFactor - pixels) < 1
    }

    /// Expects `point` of `picture` under `pointer`, a point of its window.
    @MainActor
    static func expect(
        _ point: CGPoint,
        of picture: ZoomedPictureView,
        isAt pointer: NSPoint
    ) {
        let shown = picture.convert(point, to: nil)
        #expect(
            abs(shown.x - pointer.x) < 1 && abs(shown.y - pointer.y) < 1,
            "the point clicked at \(pointer) moved to \(shown)"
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
                    choice: image.key == front.key
                        ? .cover
                        : .offered(
                            selection: .releaseImage(fileId: image.fileId)
                        )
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
