import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import Observation
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The lightbox over a fake core, in a window of its own, over a release's
/// pictures, the first of them shown.
@MainActor
struct LightboxStage {
    static let size = NSSize(width: 800, height: 600)
    /// Core's failure of a read while its database is busy, which the person
    /// may try again.
    static let busy = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "busy"
    )

    let component: HostedComponent
    let handle: FakeAppHandle
    let shown: ShownPictures
    /// The addresses the lightbox opened.
    let openedLinks: OpenedLinks

    var window: NSWindow { component.window }
    var line: OwedAnswers { handle.line }

    /// Opens the lightbox on the first of the pictures `names` names, each of
    /// `pixels`, whose tiles come at `levels`, once the screen has settled.
    /// The pictures `discogsPages` names are Discogs', and each has the page
    /// its data notice opens.
    /// A read of a picture throws `pictureFailure`, and a read of a tile
    /// `tileFailure`, when given. With `holdingPictureRead`, a read of a
    /// picture answers once the test hands it on.
    static func open(
        _ names: [String] = ["front.jpg"],
        discogsPages: [String: URL] = [:],
        pixels: CGSize = CGSize(width: 64, height: 64),
        levels: BridgePictureTiles = oneTile(width: 256, height: 256),
        load: LightboxImageLoad = .withoutLiveText(),
        clock: any Clock<Duration> = ContinuousClock(),
        pictureFailure: BridgeError? = nil,
        tileFailure: BridgeError? = nil,
        holdingPictureRead: Bool = false,
        _ body: (LightboxStage) async throws -> Void
    ) async throws {
        let handle = FakeAppHandle(
            line: OwedAnswers(),
            pictureBytes: try PngFixture.bytes(
                width: Int(pixels.width),
                height: Int(pixels.height)
            ),
            tileLevels: levels
        )
        handle.seedReleaseImageFailure(pictureFailure)
        handle.seedPictureTileFailure(tileFailure)
        if holdingPictureRead {
            handle.line.hold(call: "fetchReleaseImageBytes")
        }
        let shown = ShownPictures(names, discogsPages: discogsPages)
        let openedLinks = OpenedLinks()
        try await HostedComponent.hosting(
            ShownLightbox(shown: shown, load: load)
                .environment(
                    ImageStore(
                        handle: handle,
                        unanswered: handle.line.unanswered
                    )
                )
                .environment(\.debounceClock, DebounceClock(clock))
                .recordingOpenedLinks(in: openedLinks),
            size: size,
            answers: handle.line
        ) { component in
            try await body(
                LightboxStage(
                    component: component,
                    handle: handle,
                    shown: shown,
                    openedLinks: openedLinks
                )
            )
        }
    }

    /// The levels of a picture whose tiles one tile holds.
    static func oneTile(width: UInt32, height: UInt32) -> BridgePictureTiles {
        BridgePictureTiles(
            tileEdge: max(width, height),
            levels: [
                BridgeTileLevel(
                    width: width,
                    height: height,
                    columns: 1,
                    rows: 1
                )
            ]
        )
    }

    /// How much of its circle the stage's ring fills, the turning arc's
    /// quarter while it has no share; nil while the stage shows no ring.
    var ringFilled: CGFloat? {
        component.host.firstDescendant(ofType: ProgressRingNSView.self)?
            .layer?
            .sublayers?
            .compactMap { $0 as? CAShapeLayer }
            .last?
            .strokeEnd
    }

    /// The view that zooms the shown picture; nil while the stage shows no
    /// picture.
    var zoomIfShown: ZoomScrollView? {
        component.host.firstDescendant(ofType: ZoomScrollView.self)
    }

    var zoom: ZoomScrollView {
        get throws { try #require(zoomIfShown, "the stage shows no picture") }
    }

    /// The pixels across the fitted copy of the picture that the stage shows.
    var copyPixels: Int {
        get throws {
            let copy = try #require(
                zoom.picture.firstDescendant(ofType: NSImageView.self)
            )
            return try #require(copy.image?.representations.first).pixelsWide
        }
    }

    /// The picture's place in the window.
    var picture: CGRect {
        get throws {
            let picture = try zoom.picture
            return picture.convert(picture.bounds, to: nil)
        }
    }

    /// The middle of the view that zooms the picture, in the window.
    var middle: CGPoint {
        get throws {
            let zoom = try zoom
            let box = zoom.convert(zoom.bounds, to: nil)
            return CGPoint(x: box.midX, y: box.midY)
        }
    }

    /// A point of the stage to the left of the picture.
    var besidePicture: CGPoint {
        get throws {
            let zoom = try zoom
            let box = zoom.convert(zoom.bounds, to: nil)
            let picture = try picture
            let beside = CGPoint(
                x: (box.minX + picture.minX) / 2,
                y: picture.midY
            )
            try #require(beside.x > box.minX && beside.x < picture.minX)
            return beside
        }
    }

    /// The names of the window's buttons, in the order it lists them.
    func buttons() throws -> [String] {
        try component.elements()
            .filter { $0.role == NSAccessibility.Role.button.rawValue }
            .map { $0.controlName ?? "unnamed" }
    }

    /// Whether the window shows `words`, as a control's name or as text.
    func says(_ words: String) throws -> Bool {
        try component.elements()
            .contains { $0.names.contains(words) || $0.textWords == words }
    }

    /// The middles of the lightbox's two arrows, the left one first; empty
    /// for a lightbox with no arrows.
    func arrows() throws -> [CGPoint] {
        try component.elements()
            .filter {
                $0.role == NSAccessibility.Role.button.rawValue
                    && $0.frame.width == 48 && $0.frame.height == 48
            }
            .map { $0.center(in: window) }
            .sorted { $0.x < $1.x }
    }

    func send(_ type: NSEvent.EventType, at point: CGPoint) throws {
        try HostedInput.sendPointer(type, at: point, in: window)
    }

    func click(at point: CGPoint) throws {
        try HostedInput.click(at: point, in: window)
    }

    func doubleClick(at point: CGPoint) throws {
        try HostedInput.doubleClick(at: point, in: window)
    }

    /// A drag of the left button from `start`, moved by `distance`.
    func drag(from start: CGPoint, by distance: CGSize) throws {
        try send(.leftMouseDown, at: start)
        try send(.leftMouseDragged, at: start.moved(by: distance))
        try send(.leftMouseUp, at: start.moved(by: distance))
    }

    func press(_ key: HostedInput.Key) throws {
        try HostedInput.keyDown(key, in: window)
    }

    /// Runs `body` once Tab has given Retry the keyboard, in the key window,
    /// where Tab stops at buttons as with the Mac's Keyboard navigation on.
    func withRetryFocused(_ body: () async throws -> Void) async throws {
        try await SnapshotTestSupport.withKeyboardNavigation(in: window) {
            try await SnapshotTestSupport.withKeyWindow(
                window,
                settle: { try await component.settle() }
            ) {
                try await component.settle()
                var focused: [String] = []
                // More presses than the lightbox has controls.
                for _ in 0..<10 where focused != ["AXButton Retry"] {
                    HostedInput.selectNextKey(in: window)
                    try await component.settle()
                    focused = try AccessibilityTree.focusedControls(
                        in: window,
                        subject: "the lightbox"
                    )
                }
                try #require(focused == ["AXButton Retry"])
                try await body()
            }
        }
    }

    /// Returns once the app has taken what the fake handed on, with what the
    /// fake still owes left in it.
    func taken() async throws {
        try await Wait.untilTaken(window: window, fake: line)
    }
}

/// The pictures of the lightbox's release: the one it shows, and whether the
/// person closed it, as its owner keeps them.
@MainActor
@Observable
final class ShownPictures {
    private let items: [LightboxItem]
    private let discogsPages: [String: URL]
    private(set) var current: String
    /// How many times the lightbox asked to be closed.
    private(set) var dismissals = 0

    init(_ names: [String], discogsPages: [String: URL]) {
        self.discogsPages = discogsPages
        items = names.map { name in
            LightboxItem(
                id: name,
                label: name,
                image: .releaseImage(
                    releaseId: "release",
                    source: .releaseFile(fileId: name)
                )
            )
        }
        current = names[0]
    }

    var place: LightboxPlace<LightboxItem> {
        guard let at = items.firstIndex(where: { $0.id == current }) else {
            preconditionFailure("the lightbox shows a picture it lists")
        }
        let count = items.count
        return LightboxPlace(
            groups: [LightboxGroup(title: "Images", items: items)],
            current: items[at],
            neighbors: count > 1
                ? LightboxNeighbors(
                    previous: items[(at + count - 1) % count].id,
                    next: items[(at + 1) % count].id
                )
                : nil,
            showsStrip: count > 1,
            discogsLine: discogsPages.isEmpty
                ? nil : LightboxDiscogsLine(page: discogsPages[current])
        )
    }

    func show(_ id: String) {
        current = id
    }

    func dismiss() {
        dismissals += 1
    }
}

/// The lightbox until the person closes it.
private struct ShownLightbox: View {
    let shown: ShownPictures
    let load: LightboxImageLoad

    var body: some View {
        // The window takes its content's size, and keeps its own under this
        // once the lightbox closes.
        Color.clear.overlay {
            if shown.dismissals == 0 {
                MacLightbox(
                    place: shown.place,
                    load: load,
                    onSelect: { shown.show($0) },
                    onDismiss: { shown.dismiss() }
                )
            }
        }
    }
}

extension CGPoint {
    func moved(by distance: CGSize) -> CGPoint {
        CGPoint(x: x + distance.width, y: y + distance.height)
    }
}
