import AppKit
import BaeKit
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

    init() async throws {
        display = try await ShotDisplay.forTests()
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
    func aWindowMovedDuringStagingRendersWhole() async throws {
        let other = try #require(
            NSScreen.screens.first { $0.shotDisplayNumber != display.id }
        )
        let destination = other.visibleFrame.origin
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
                        #expect(window.screen == other)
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
