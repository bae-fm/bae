import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

extension ModalFocusTests {
    @Test(
        "A layer's panel covers the window, follows it and holds the key"
    )
    func panelFollowsAndKeepsKey() async throws {
        try await withHost { window, _, presented in
            autoreleasepool { NSApp.activate(ignoringOtherApps: true) }
            #expect(
                await SnapshotTestSupport.windowsHold { NSApp.isActive },
                "the app is active"
            )
            presented.layers = [modalLayer()]
            let panel = try await LayerPanels.top(modals)
            #expect(modals.parent(of: panel) === window)
            #expect(panel.frame == window.frame)
            #expect(!panel.hidesOnDeactivate)
            #expect(
                await SnapshotTestSupport.windowsHold { panel.isKeyWindow },
                "the layer is key"
            )

            autoreleasepool {
                window.setFrame(
                    window.frame.offsetBy(dx: 30, dy: -20),
                    display: true
                )
            }
            #expect(
                await SnapshotTestSupport.windowsHold {
                    panel.frame == window.frame
                }
            )
            autoreleasepool {
                window.setContentSize(NSSize(width: 500, height: 350))
            }
            #expect(
                await SnapshotTestSupport.windowsHold {
                    panel.frame == window.frame
                }
            )

            autoreleasepool { window.makeKey() }
            #expect(
                await SnapshotTestSupport.windowsHold { panel.isKeyWindow },
                "the key came back to the layer"
            )
        }
    }

    @Test("A layer covers the frame of the view that presents it")
    func panelCoversThePresentingView() async throws {
        try await withHost { window, _, presented in
            presented.layers = [
                MacLayer(id: "sheet", cover: .presentingView) {
                    Color.red
                }
            ]
            let panel = try await LayerPanels.top(modals)
            let view = try #require(window.contentView)
            let frame = window.convertToScreen(
                view.convert(view.bounds, to: nil)
            )
            #expect(panel.frame == frame)
        }
    }

    @Test(
        "An alert over a layer is a sheet on its panel, and closing the layers withdraws them top-down"
    )
    func stackWithdrawsTopDown() async throws {
        try await withHost { window, _, presented in
            autoreleasepool { NSApp.activate(ignoringOtherApps: true) }
            presented.layers = [modalLayer(), documentLayer()]
            try await SnapshotTestSupport.untilWindows {
                modals.panels.count == 2
            }
            let panels = modals.panels
            #expect(modals.parent(of: panels[0]) === window)
            #expect(modals.parent(of: panels[1]) === panels[0])

            presented.alert = true
            try await SnapshotTestSupport.untilWindows {
                panels[1].attachedSheet != nil
            }
            let alert = try #require(
                autoreleasepool { panels[1].attachedSheet }
            )
            #expect(await SnapshotTestSupport.windowsHold { alert.isKeyWindow })

            presented.layers = [modalLayer()]
            #expect(
                await SnapshotTestSupport.windowsHold {
                    modals.panels == [panels[0]] && !presented.alert
                },
                "the alert and the layer it is on are withdrawn"
            )
            #expect(
                await SnapshotTestSupport.windowsHold { panels[0].isKeyWindow },
                "the key went back to the window under them"
            )
            presented.layers = []
            try await LayerPanels.closed(modals)
        }
    }

    @Test(
        "A window that closes while layers and an alert are up takes their entries from the stack"
    )
    func closingTheWindowWithdrawsItsEntries() async throws {
        try await withHost { window, _, presented in
            presented.layers = [modalLayer(), documentLayer()]
            _ = try await LayerPanels.top(modals, count: 2)
            presented.alert = true
            try await SnapshotTestSupport.untilWindows {
                modals.panels.last?.attachedSheet != nil
            }
            autoreleasepool { window.close() }
            #expect(
                await SnapshotTestSupport.windowsHold { modals.panels.isEmpty },
                "the stack still holds \(modals.panels.count) entries of the closed window"
            )
        }
    }

    // MARK: - Environment

    private struct EnvironmentProbe: View {
        @Environment(UiStore.self)
        private var uiStore
        @Environment(\.colorScheme)
        private var scheme

        var body: some View {
            Text(
                verbatim:
                    "\(uiStore.document?.name ?? "no document") \(scheme == .dark ? "dark" : "light")"
            )
        }
    }

    private struct EnvironmentHost: View {
        let uiStore: UiStore
        let presented: Presented
        let modals: ModalWindows

        var body: some View {
            Color.clear
                .frame(width: 400, height: 300)
                .macLayers(presented.layers)
                .layerEnvironment { $0.environment(uiStore) }
                .modalWindows(modals)
                .environment(\.colorScheme, .dark)
        }
    }

    @Test(
        "A layer reads the stores its window's host installs and the window's scheme",
        AppHost.foreground
    )
    func layerReadsTheEnvironment() async throws {
        let uiStore = UiStore()
        let presented = Presented()
        presented.layers = [
            MacLayer(id: "probe") { EnvironmentProbe() }
        ]
        try await SnapshotTestSupport.withHostedWindow(
            EnvironmentHost(
                uiStore: uiStore,
                presented: presented,
                modals: modals
            ),
            size: NSSize(width: 400, height: 300)
        ) { _, _ in
            uiStore.presentDocument(name: "rip.log", text: "Log")
            defer { uiStore.dismissDocument() }
            let panel = try await LayerPanels.top(modals)
            try await SnapshotTestSupport.settle(
                try LayerPanels.content(of: panel)
            )
            let tree = try AccessibilityTree.read(of: panel, subject: "probe")
            #expect(
                tree.nodes.contains {
                    $0.namesAndValueWords.contains("rip.log dark")
                },
                "the layer reads the store its host installs and the window's scheme: \(tree.nodes.map { $0.namesAndValueWords })"
            )
            presented.layers = []
            try await LayerPanels.closed(modals)
        }
    }

    /// The store a host installs, which a test replaces, as a library that
    /// replaces the open one replaces the app's stores.
    @MainActor
    @Observable
    final class HostedStore {
        var uiStore = UiStore()
    }

    private struct ReplaceableStoreHost: View {
        let hosted: HostedStore
        let presented: Presented
        let modals: ModalWindows

        var body: some View {
            EnvironmentHost(
                uiStore: hosted.uiStore,
                presented: presented,
                modals: modals
            )
        }
    }

    @Test(
        "An open layer reads the store its host installs in place of the first",
        AppHost.foreground
    )
    func openLayerReadsTheStoreThatReplacesTheFirst() async throws {
        let hosted = HostedStore()
        let presented = Presented()
        presented.layers = [
            MacLayer(id: "probe") { EnvironmentProbe() }
        ]
        try await SnapshotTestSupport.withHostedWindow(
            ReplaceableStoreHost(
                hosted: hosted,
                presented: presented,
                modals: modals
            ),
            size: NSSize(width: 400, height: 300)
        ) { _, _ in
            hosted.uiStore.presentDocument(name: "first.log", text: "Log")
            let panel = try await LayerPanels.top(modals)
            @MainActor
            func shows(_ words: String) throws -> Bool {
                try AccessibilityTree.read(of: panel, subject: "probe").nodes
                    .contains { $0.namesAndValueWords.contains(words) }
            }
            try await SnapshotTestSupport.untilWindows {
                try shows("first.log dark")
            }
            let replacement = UiStore()
            replacement.presentDocument(name: "second.log", text: "Log")
            hosted.uiStore = replacement
            try await SnapshotTestSupport.untilWindows {
                try shows("second.log dark")
            }
            presented.layers = []
            try await LayerPanels.closed(modals)
        }
    }

    /// A text in a font of its own and a button turned off.
    private struct StyledLayer: View {
        var body: some View {
            VStack {
                Text(verbatim: "Styled words")
                    .font(.system(size: 20, weight: .bold))
                Button("Turned off") {}.disabled(true)
            }
            .frame(width: 300, height: 200)
        }
    }

    @Test("A layer's tree gives each element the font and state its view sets")
    func layerTreeHoldsWhatTheViewSets() async throws {
        try await withHost { _, _, presented in
            presented.layers = [MacLayer(id: "styled") { StyledLayer() }]
            let panel = try await LayerPanels.top(modals)
            try await SnapshotTestSupport.settle(
                try LayerPanels.content(of: panel)
            )
            let tree = try AccessibilityTree.read(of: panel, subject: "styled")
            let words = tree.nodes.first {
                $0.namesAndValueWords.contains("Styled words")
            }
            #expect(words?.style?.size == 20, "the words keep their font")
            let button = tree.nodes.first { $0.controlName == "Turned off" }
            #expect(button?.enabled == false, "the button reads as off")
        }
    }

    // MARK: - Paste

    private struct PasteLayer: View {
        @State
        private var text = ""
        @FocusState
        private var focused: Bool

        var body: some View {
            TextField("Name", text: $text)
                .focused($focused)
                .onAppear { focused = true }
                .frame(width: 200)
        }
    }

    @Test(
        "A paste through the main menu lands in a text field of a layer"
    )
    func pasteReachesTheLayer() async throws {
        try await withHost { _, _, presented in
            autoreleasepool { NSApp.activate(ignoringOtherApps: true) }
            presented.layers = [
                MacLayer(id: "field") {
                    MacModal(onDismiss: {}) { PasteLayer() }
                }
            ]
            let panel = try await LayerPanels.top(modals)
            #expect(
                await SnapshotTestSupport.windowsHold { panel.isKeyWindow },
                "the layer is key"
            )
            let pasteboard = NSPasteboard.general
            let saved = pasteboard.string(forType: .string)
            defer {
                pasteboard.clearContents()
                if let saved { pasteboard.setString(saved, forType: .string) }
            }
            pasteboard.clearContents()
            pasteboard.setString("pasted words", forType: .string)

            // The Edit menu's Paste sends `paste:` down the key window's
            // responder chain. SwiftUI builds the field after the panel
            // shows.
            let content = try LayerPanels.content(of: panel)
            var found: NSTextField?
            try await SnapshotTestSupport.untilWindows {
                found =
                    SnapshotTestSupport.descendants(of: content)
                    .compactMap { $0 as? NSTextField }.first
                return found != nil
            }
            let field = try #require(found)
            HostedInput.focus(field, in: panel)
            let sent = autoreleasepool {
                NSApp.sendAction(
                    #selector(NSText.paste(_:)),
                    to: nil,
                    from: nil
                )
            }
            #expect(sent)
            try await SnapshotTestSupport.settle(
                try LayerPanels.content(of: panel)
            )
            let tree = try AccessibilityTree.read(of: panel, subject: "field")
            #expect(
                tree.nodes.contains {
                    $0.namesAndValueWords.contains("pasted words")
                },
                "the layer's text field holds the pasted words: \(tree.nodes.map { $0.namesAndValueWords })"
            )
        }
    }

    @Test("Tab in a system sheet never reaches the window under it")
    func systemSheet() async throws {
        try await withHost { window, host, presented in
            presented.systemSheet = true
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let sheet = try #require(window.attachedSheet)
            let content = try #require(sheet.contentView)
            for _ in 0..<8 {
                HostedInput.selectNextKey(in: sheet)
                try await SnapshotTestSupport.settle(content)
                let responder = autoreleasepool {
                    sheet.firstResponder as? NSView
                }
                #expect(responder.map { $0.isDescendant(of: content) } ?? true)
                #expect(
                    autoreleasepool {
                        (window.firstResponder as? NSView)
                            .map { !$0.isDescendant(of: host) || $0 === host }
                            ?? true
                    }
                )
            }
        }
    }
}
