import AppKit
import BaeKit
import ScreenCaptureKit
import SwiftUI
import Testing

@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

/// How the renderer draws a scene shown in its window, whatever displays the
/// Mac has.
@MainActor
struct ShotRendererTests {
    private let display: ShotDisplay

    init() throws {
        display = try ShotDisplay.leased()
    }

    /// A scene shown in a window 100 points wider than the shot display.
    private static func tooWide(
        _ view: some View = Color.clear
    ) -> ShotScene {
        ShotScene(
            id: "a window too wide for the shot display",
            size: CGSize(width: ShotDisplay.size.width + 100, height: 300),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            ShotStage(view)
        }
    }

    /// A scene shown in a window at its full size: the library window with
    /// an alert over it, 1200 by 1020 points, taller than the free area of a
    /// 1728 by 1117 laptop display and wider than a small display's.
    @Test
    func aWindowLargerThanTheMacsDisplayRendersWhole() async throws {
        let scene = try #require(
            ShotScene.all.first { $0.id == "mac.album.delete-album" }
        )
        let capture = try await ShotRenderer.renderInBaeLook(scene, on: display)
        let image = try #require(NSBitmapImageRep(data: capture.png))
        #expect(image.pixelsWide == 2_400)
        #expect(image.pixelsHigh == 2_040)
        #expect(capture.elements.size.width == 1_200)
        #expect(capture.elements.size.height == 1_020)
        #expect(
            capture.elements.elements.contains { $0.label == "Delete album" }
        )
    }

    @Test
    func menuLeavesKeyboardFocusAlone() async throws {
        let scene = try #require(
            ShotScene.all.first { $0.id == "mac.library.view-menu" }
        )
        let foreground = ShotsHostRegistered.foreground
        // Reserve the turn in case a window becomes key.
        let capture = try await foreground.inTurn {
            let center = NotificationCenter.default
            let observer = center.addObserver(
                forName: NSWindow.didBecomeKeyNotification,
                object: nil,
                queue: nil
            ) { notice in
                if let window = notice.object as? NSWindow {
                    Issue.record(
                        "The screenshot host made \(type(of: window)) key."
                    )
                }
            }
            defer { center.removeObserver(observer) }
            return try await ShotRenderer.render(
                scene,
                in: BaeShotLook(),
                boardSizes: ShotBoardSizes(""),
                on: display,
                foreground: BackgroundCapture(
                    testHostBundleIdentifiers: foreground
                        .testHostBundleIdentifiers
                )
            )
        }
        #expect(capture.elements.elements.contains { $0.label == "Artists" })
    }

    private enum ForegroundError: Error {
        case unexpectedTurn
    }

    private struct BackgroundCapture: ShotForeground {
        let testHostBundleIdentifiers: Set<String>

        func inTurn<Result>(
            _ body: @MainActor () async throws -> Result
        ) async throws -> Result {
            throw ForegroundError.unexpectedTurn
        }
    }

    /// The window moves past the right edge of every display, where it
    /// shows on none, so that no test window shows on a display other than
    /// the one builds leases to the run.
    @Test
    func aWindowMovedDuringStagingRendersWhole() async throws {
        let right = NSScreen.screens.map(\.frame.maxX).max() ?? 0
        let destination = NSPoint(x: right + 1_000, y: 0)
        let id = "a window moved during staging"
        var moved = false
        let scene = ShotScene(
            id: id,
            size: CGSize(width: 400, height: 300),
            frame: .window(title: "Window placement", titleBar: .hidden)
        ) {
            ShotStage(
                Button("Window control") {}
                    .padding(40)
                    .frame(
                        maxWidth: .infinity,
                        maxHeight: .infinity,
                        alignment: .topLeading
                    )
                    .background(Color.white),
                isDrawn: { host in
                    guard let window = host.window else { return false }
                    if !moved {
                        window.setFrameOrigin(destination)
                        #expect(window.screen == nil)
                        moved = true
                    }
                    return true
                }
            )
        }

        let capture = try await ShotRenderer.renderInBaeLook(scene, on: display)
        #expect(moved)
        let image = try #require(NSBitmapImageRep(data: capture.png))
        #expect(image.pixelsWide == 800)
        #expect(image.pixelsHigh == 600)
        let center = try #require(
            image.colorAt(x: 400, y: 300)?.usingColorSpace(.sRGB)
        )
        #expect(center.alphaComponent == 1)
        #expect(center.redComponent > 0.95)
        #expect(center.greenComponent > 0.95)
        #expect(center.blueComponent > 0.95)
        #expect(
            capture.elements.elements.contains { $0.label == "Window control" }
        )
    }

    @Test
    func aWindowShortenedDuringLayoutRendersWhole() async throws {
        var shortened = false
        let scene = ShotScene(
            id: "a window shortened during layout",
            size: CGSize(width: 400, height: 300),
            frame: .window(title: "Window size", titleBar: .hidden)
        ) {
            ShotStage(
                Button("Bottom control") {}
                    .padding(30)
                    .frame(
                        maxWidth: .infinity,
                        maxHeight: .infinity,
                        alignment: .bottomLeading
                    )
                    .background(Color.white),
                isDrawn: { host in
                    guard let window = host.window else { return false }
                    if !shortened {
                        var frame = window.frame
                        frame.size.height = 200
                        window.setFrame(frame, display: true)
                        shortened = true
                        #expect(window.contentView?.frame.height == 200)
                    }
                    return true
                }
            )
        }

        let capture = try await ShotRenderer.renderInBaeLook(scene, on: display)
        #expect(shortened)
        let image = try #require(NSBitmapImageRep(data: capture.png))
        #expect(image.pixelsWide == 800)
        #expect(image.pixelsHigh == 600)
        let bottom = try #require(
            image.colorAt(x: 400, y: 100)?.usingColorSpace(.sRGB)
        )
        #expect(bottom.alphaComponent == 1)
        #expect(bottom.redComponent > 0.95)
        let control = try #require(
            capture.elements.elements.first { $0.label == "Bottom control" }
        )
        #expect(control.bounds.y > 200)
        #expect(capture.elements.size.height == 300)
    }

    /// A scene that fails to place its window takes down the window and the
    /// alert its view raised: the next scene lists only its own alert.
    @Test
    func aWindowThatFailsToPlaceLeavesNoAlertUp() async throws {
        let tooWide = Self.tooWide(
            OverWindow.alert(
                DeleteFormatConfirmation.alert(named: "MP3") {},
                over: Color.clear
            )
        )
        await #expect(throws: ShotError.self) {
            try await ShotRenderer.renderInBaeLook(tooWide, on: display)
        }

        let next = try #require(
            ShotScene.all.first { $0.id == "mac.welcome.remove.failed" }
        )
        let list = try await ShotRenderer.renderInBaeLook(next, on: display)
            .elements
        let json = try #require(String(bytes: try list.json(), encoding: .utf8))
        #expect(
            !list.elements.contains { $0.label == "Delete the MP3 format?" },
            "\(json)"
        )
    }

    #if BAE_OAUTH_PROVIDERS
        /// A step with more folders than the window is tall scrolls its
        /// folders inside the sheet, which stays within the window with its
        /// buttons under the folders.
        @Test
        func aSetupSheetTallerThanItsWindowScrollsItsForm() async throws {
            let scene = ShotScene(
                id: "a folder list taller than its window",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotScene.syncSetupLongFolderList()
            }
            let capture = try await ShotRenderer.renderInBaeLook(
                scene,
                on: display
            )
            let list = capture.elements
            let height = list.size.height
            let cancel = try #require(
                list.elements.first {
                    $0.role == "button" && $0.label == "Cancel"
                }
            )
            let setUp = try #require(
                list.elements.first {
                    $0.role == "button" && $0.label == "Set up"
                }
            )
            #expect(cancel.bounds.y + cancel.bounds.height <= height)
            #expect(setUp.bounds.y + setUp.bounds.height <= height)
            #expect(setUp.bounds.y > height / 2)
        }
    #endif
}

/// Changes to the window while the renderer waits for a picture.
extension ShotRendererTests {
    private func placedWindow() throws -> (NSWindow, ShotScene) {
        let scene = ShotScene(
            id: "window leaving the display",
            size: CGSize(width: 400, height: 300),
            frame: .window(title: "Moving", titleBar: .hidden)
        ) {
            ShotStage(Color.white)
        }
        let window = ShotPanel(
            contentRect: NSRect(origin: .zero, size: scene.size),
            style: .borderless
        )
        window.animationBehavior = .none
        window.isReleasedWhenClosed = false
        try ShotRenderer.place(window, on: display, scene: scene)
        window.orderFront(nil)
        return (window, scene)
    }

    @Test
    func aMoveInterruptsTheWaitForDisplayFrames() async throws {
        let (window, scene) = try placedWindow()
        defer { window.close() }
        let host = try #require(window.contentView)
        let placement = ShotRenderer.placementRequirement(
            of: window,
            on: display,
            scene: scene
        )
        try placement.check()
        let right = try #require(NSScreen.screens.map(\.frame.maxX).max())
        let move = Task { @MainActor in
            window.setFrameOrigin(NSPoint(x: right + 1_000, y: 0))
        }
        await #expect(throws: WindowCapturePlacementChanged.self) {
            try await Wait.frames(2, of: host, requiring: placement)
        }
        await move.value
    }

    @Test
    func aWindowThatReturnsBeforeCaptureEndsInvalidatesThePicture() async throws
    {
        let (window, scene) = try placedWindow()
        defer { window.close() }
        let origin = window.frame.origin
        await #expect(throws: WindowCapturePlacementChanged.self) {
            try await ShotRenderer.captureWhilePlaced(
                window,
                on: display,
                scene: scene
            ) { _ in
                window.setFrameOrigin(NSPoint(x: origin.x + 20, y: origin.y))
                #expect(window.frame.origin != origin)
                window.setFrameOrigin(origin)
                #expect(window.frame.origin == origin)
                return Data()
            }
        }
    }

    @Test
    func aLostWindowOrInvalidCropRestagesAfterAMove() async throws {
        let (window, scene) = try placedWindow()
        defer { window.close() }
        let origin = window.frame.origin
        func check<Failure: Error>(_ failure: Failure) async {
            await #expect(throws: Failure.self) {
                try await ShotRenderer.captureWhilePlaced(
                    window,
                    on: display,
                    scene: scene
                ) { _ in throw failure }
            }
            await #expect(throws: WindowCapturePlacementChanged.self) {
                try await ShotRenderer.captureWhilePlaced(
                    window,
                    on: display,
                    scene: scene
                ) { _ in
                    window.setFrameOrigin(
                        NSPoint(x: origin.x + 20, y: origin.y)
                    )
                    window.setFrameOrigin(origin)
                    throw failure
                }
            }
        }
        await check(ShotError.windowNotListed(scene.id))
        await check(ShotError.windowNotShared(scene.id))
        await check(SCStreamError(.invalidParameter))
    }

    @Test
    func aMissingWindowRestagesWhenItMoved() async throws {
        let (window, scene) = try placedWindow()
        defer { window.close() }
        let right = try #require(NSScreen.screens.map(\.frame.maxX).max())
        let missing = WindowNotDrawn(sceneId: scene.id, frame: nil)
        await #expect(throws: WindowNotDrawn.self) {
            try await ShotRenderer.captureWhilePlaced(
                window,
                on: display,
                scene: scene
            ) { _ in throw missing }
        }
        await #expect(throws: WindowCapturePlacementChanged.self) {
            try await ShotRenderer.captureWhilePlaced(
                window,
                on: display,
                scene: scene
            ) { _ in
                window.setFrameOrigin(NSPoint(x: right + 1_000, y: 0))
                throw missing
            }
        }
    }

    @Test
    func aStalledCaptureEndsAtTheSceneDeadline() async {
        let (images, writer) = AsyncStream<Data>.makeStream()
        defer { writer.finish() }
        await #expect(throws: Wait.TimedOut.self) {
            try await Wait.result(by: ContinuousClock.now) {
                var iterator = images.makeAsyncIterator()
                return await iterator.next()
            }
        }
    }
}
