import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI
import Testing

@testable import DocumentViewer
@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditingAppTests
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// While a sheet, the document viewer or a lightbox is open, Tab and
/// VoiceOver reach only what it holds, as they do for an alert. Each test
/// puts two named buttons in the window under the layer.
@MainActor
@Suite("Modal focus", .serialized)
struct ModalFocusTests {
    /// The stack the test's window presents on.
    let modals = ModalWindows()

    private static let underneath: Set<String> = ["Under one", "Under two"]

    /// What the host window shows over its two buttons.
    @MainActor
    @Observable
    final class Presented {
        var layers: [MacLayer] = []
        var systemSheet = false
        /// The Change cover sheet, a system sheet on the window, while it is
        /// open.
        var changeCover: AnyView?
        var alert = false
    }

    struct Host: View {
        @Bindable
        var presented: Presented
        let images: ImageStore
        let modals: ModalWindows

        var body: some View {
            VStack {
                Button("Under one") {}
                Button("Under two") {}
            }
            .frame(width: 600, height: 400)
            .macLayers(presented.layers)
            .sheet(isPresented: $presented.systemSheet) {
                MacSheet(
                    "System sheet",
                    width: 300,
                    content: { Button("Inside") {} },
                    footer: { EmptyView() }
                )
            }
            .sheet(
                isPresented: Binding(
                    get: { presented.changeCover != nil },
                    set: { if !$0 { presented.changeCover = nil } }
                )
            ) {
                presented.changeCover
            }
            .macAlert(isPresented: $presented.alert) {
                (
                    MacAlertWords(Text(verbatim: "Alert")),
                    [MacAlertButton(Text(verbatim: "OK"))]
                )
            }
            .lightboxLayerEnvironment(images)
            .modalWindows(modals)
        }
    }

    private func images() throws -> ImageStore {
        let bytes = try Data(
            contentsOf: URL(
                fileURLWithPath: PreviewData.previewArtPath("Lightbox fixture")
            )
        )
        return CoverLightboxTests()
            .imageStore(
                serving: bytes,
                recording: CoverLightboxTests.Reads()
            )
    }

    /// Hosts the two buttons and runs `body` with the window and what it
    /// shows.
    func withHost(
        _ body: (NSWindow, NSView, Presented) async throws -> Void
    ) async throws {
        let presented = Presented()
        let size = NSSize(width: 600, height: 400)
        try await SnapshotTestSupport.withHostedWindow(
            Host(presented: presented, images: try images(), modals: modals),
            size: size
        ) { window, host in
            // A failed test closes what it opened too, since the next test
            // reads the stack that every window shares.
            var failure: (any Error)?
            do {
                try await SnapshotTestSupport.settle(host)
                try await body(window, host, presented)
            }
            catch { failure = error }
            presented.layers = []
            presented.systemSheet = false
            presented.changeCover = nil
            try await SnapshotTestSupport.untilSheet(
                on: window,
                attached: false
            )
            presented.alert = false
            try await LayerPanels.closed(modals)
            if let failure { throw failure }
        }
    }

    /// The window that holds the keyboard: the top panel, or the sheet
    /// attached to `window`.
    private func keyed(_ window: NSWindow) -> NSWindow {
        modals.panels.last ?? window.attachedSheet ?? window
    }

    /// Whether `window` holds a focused element named one of `names`.
    private func focused(in window: NSWindow) throws -> Set<String> {
        let tree = try AccessibilityTree.read(of: window, subject: "a window")
        return Set(
            tree.nodes.filter { $0.focused == true }.compactMap(\.controlName)
        )
    }

    /// Checks what Tab and VoiceOver reach with the layer open.
    private func checkFocusInside(
        _ window: NSWindow,
        host: NSView,
        layer: String
    ) async throws {
        let top = keyed(window)
        #expect(top !== window, "\(layer): something is over the window")
        #expect(
            autoreleasepool { top.isAccessibilityModal() },
            "\(layer): the key window is accessibility-modal"
        )
        let tree = try AccessibilityTree.read(of: top, subject: layer)
        #expect(
            tree.nodes.contains { $0.controlName != nil },
            "\(layer): the key window holds its own controls"
        )
        #expect(
            Set(tree.nodes.compactMap(\.controlName))
                .isDisjoint(with: Self.underneath),
            "\(layer): VoiceOver's tree holds a control of the window under it"
        )
        let content = top.contentView ?? host
        for _ in 0..<12 {
            HostedInput.selectNextKey(in: top)
            try await SnapshotTestSupport.settle(content)
            #expect(
                try focused(in: top).isDisjoint(with: Self.underneath),
                "\(layer): Tab reached a control of the window under it"
            )
            #expect(
                try focused(in: window).isDisjoint(with: Self.underneath),
                "\(layer): the window under it holds the focus"
            )
        }
    }

    func modalLayer() -> MacLayer {
        MacLayer(id: "modal") {
            MacModal(onDismiss: {}) {
                VStack {
                    Text(verbatim: "Modal")
                    Button("Inside") {}
                }
                .frame(width: 300, height: 200)
            }
        }
    }

    func documentLayer() -> MacLayer {
        MacLayer(id: "document") {
            MacModal(onDismiss: {}) {
                DocumentViewerView(name: "rip.log", text: "Log", onClose: {})
            }
        }
    }

    private func folderLightboxLayer() -> MacLayer {
        let tests = CoverLightboxTests()
        let front = tests.remote("Front")
        let back = tests.remote("Back")
        return MacLayer(id: "lightbox", fades: true) {
            MacLightbox(
                place: LightboxPlace(
                    items: [front, back],
                    current: front,
                    neighbors: LightboxNeighbors(
                        previous: back.id,
                        next: back.id
                    )
                ),
                load: LightboxImageLoad(),
                onSelect: { _ in },
                onDismiss: {}
            )
        }
    }

    /// The Change cover sheet, open on its lightbox.
    private func changeCoverOnLightbox() -> AnyView {
        let tests = CoverLightboxTests()
        let front = tests.remote("Front")
        let booklet = tests.remote("Booklet")
        return AnyView(
            FocusedGallery(
                content: tests.gallery(
                    remote: [front, booklet],
                    files: []
                )
            ) { content, onFocus in
                MacCoverGallery(
                    content: content,
                    onFocus: onFocus,
                    selectedCover: front.selection,
                    lightboxLoad: LightboxImageLoad(),
                    opensOnLightbox: true,
                    onSelect: { _ in },
                    onDone: {}
                )
            }
            .frame(width: 960, height: 600)
        )
    }

    @Test("The document viewer keeps Tab and VoiceOver inside")
    func document() async throws {
        try await withHost { window, host, presented in
            presented.layers = [documentLayer()]
            _ = try await LayerPanels.top(modals)
            try await checkFocusInside(window, host: host, layer: "document")
        }
    }

    @Test("The folder lightbox keeps Tab and VoiceOver inside")
    func folderLightbox() async throws {
        try await withHost { window, host, presented in
            presented.layers = [folderLightboxLayer()]
            _ = try await LayerPanels.top(modals)
            try await checkFocusInside(window, host: host, layer: "lightbox")
        }
    }

    @Test("The Change cover sheet's lightbox keeps Tab and VoiceOver inside")
    func changeCoverLightbox() async throws {
        try await withHost { window, host, presented in
            presented.changeCover = changeCoverOnLightbox()
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            _ = try await LayerPanels.top(modals)
            try await checkFocusInside(
                window,
                host: host,
                layer: "cover lightbox"
            )
            let sheet = window.attachedSheet
            presented.changeCover = nil
            try await SnapshotTestSupport.untilSheet(
                on: window,
                attached: false
            )
            #expect(
                await holds { modals.layerPanels.isEmpty },
                "the lightbox outlived its sheet: \(left(over: sheet))"
            )
        }
    }

    /// Whether `condition` holds within the hang guard.
    func holds(
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () -> Bool
    ) async -> Bool {
        do {
            try await SnapshotTestSupport.untilWindows(
                file: file,
                line: line,
                condition
            )
            return true
        }
        catch { return false }
    }
}

extension ModalFocusTests {
    /// What each layer still up sits over, after `sheet` closed.
    fileprivate func left(over sheet: NSWindow?) -> [String] {
        modals.layerPanels.map { panel in
            let parent = modals.parent(of: panel)
            return
                "over the sheet: \(parent === sheet), hung from: \(String(describing: parent?.sheetParent)), visible: \(parent?.isVisible ?? false)"
        }
    }
}
