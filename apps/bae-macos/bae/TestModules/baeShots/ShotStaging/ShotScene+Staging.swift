import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A dialog over the window it opens on, as the boards draw it: the window as
/// it stands, and the alert, sheet, menu or popover on top.
enum OverWindow {
    /// A sheet presented as the app presents one: a real sheet attached to
    /// the window, over the dimming macOS draws behind it. The scene is shot
    /// in its window, and its stage waits for the sheet (`awaitingSheet`).
    @MainActor
    static func attachedSheet(
        _ dialog: some View,
        over window: some View
    ) -> some View {
        window.sheet(isPresented: .constant(true)) {
            dialog.background { DisableSheetAnimation() }
        }
    }

    /// An alert, raised over `window` as the app raises it: macOS's own
    /// alert, a sheet on the window that shows `window`, which is a layer's
    /// panel when `window` is a layer's content. The shot captures the window
    /// and its sheets from the window server, and the scene's stage waits for
    /// the alert (`awaitingAlert`).
    @MainActor
    static func alert(
        _ alert: (MacAlertWords, [MacAlertButton]),
        over window: some View
    ) -> some View {
        window.macAlert(isPresented: .constant(true)) { alert }
    }

    /// An open menu over the window that shows `content`, as the app shows
    /// one: a window of its own over that window, which a board reads after
    /// everything under it (`ShotMenuWindows`). Its top-left is `origin`
    /// points from the window's top-left.
    @MainActor
    static func menu(
        _ menu: some View,
        at origin: CGPoint,
        over content: some View
    ) -> some View {
        content.macLayers([
            MacLayer(id: "open menu") {
                menu
                    .padding(.leading, origin.x)
                    .padding(.top, origin.y)
                    .frame(
                        maxWidth: .infinity,
                        maxHeight: .infinity,
                        alignment: .topLeading
                    )
                    .background(MenuWindowMark())
            }
        ])
    }

    /// An open menu over the window that shows `content`, as `menu(_:at:over:)`
    /// shows one, with its top-right corner `corner.x` points in from the
    /// window's right and `corner.y` points below its top: a menu that
    /// opens under a field, its right edge on the field's.
    @MainActor
    static func menu(
        _ menu: some View,
        topTrailing corner: CGPoint,
        over content: some View
    ) -> some View {
        content.macLayers([
            MacLayer(id: "open menu") {
                menu
                    .padding(.trailing, corner.x)
                    .padding(.top, corner.y)
                    .frame(
                        maxWidth: .infinity,
                        maxHeight: .infinity,
                        alignment: .topTrailing
                    )
                    .background(MenuWindowMark())
            }
        ])
    }

    /// An open menu over `sheet`, a sheet's content, as the app shows one:
    /// a window of its own over the sheet's window, which can reach past the
    /// sheet's edges. The menu's top-left is `origin` points from the
    /// content's top-left, and takes no room in the content. The window is a
    /// layer over an area that reaches `shadowRoom` past each side of
    /// `size`, the menu's own size. A board reads a dropdown of a field inside
    /// the sheet where the field is, so `readBefore` names the sheet's element
    /// the menu's elements are read before.
    @MainActor
    static func menu(
        _ menu: some View,
        at origin: CGPoint,
        size: CGSize,
        overSheet sheet: some View,
        readBefore: String? = nil
    ) -> some View {
        let shadowRoom: CGFloat = 40
        return sheet.overlay(alignment: .topLeading) {
            Color.clear
                .frame(
                    width: size.width + 2 * shadowRoom,
                    height: size.height + 2 * shadowRoom
                )
                .allowsHitTesting(false)
                .accessibilityHidden(true)
                .macLayers([
                    MacLayer(id: "open menu", cover: .presentingView) {
                        menu
                            .padding([.leading, .top], shadowRoom)
                            .frame(
                                maxWidth: .infinity,
                                maxHeight: .infinity,
                                alignment: .topLeading
                            )
                            .background(
                                MenuWindowMark(readBefore: readBefore)
                            )
                    }
                ])
                .offset(x: origin.x - shadowRoom, y: origin.y - shadowRoom)
        }
    }

    /// A popover, its top edge `top` points below the window's top and its
    /// right edge `trailing` points in from the window's right, with the
    /// arrow on its top edge pointing at what opened it, its middle
    /// `arrowFromTrailing` points in from the popover's right edge. The
    /// boards' usual arrow is 14 points wide, 40 from that edge, so its
    /// middle is 47 in.
    @MainActor
    static func popover(
        _ content: some View,
        top: CGFloat,
        trailing: CGFloat,
        arrowFromTrailing: CGFloat = 47,
        over window: some View
    ) -> some View {
        placedFromTop(
            content,
            distance: top,
            trailing: trailing,
            arrowFromTrailing: arrowFromTrailing,
            over: window
        )
    }

    /// A popover that opens upward from a control at the window's bottom,
    /// drawn as the app draws one (`MacPopoverInPlace`): its body's bottom
    /// edge `bottom` points above the window's bottom, its right edge
    /// `trailing` points in from the window's right, and its arrow, which
    /// points down at the control, `arrowFromTrailing` points in from the
    /// body's right edge, as the boards place it. The popover is a layer, a
    /// window of its own as the app's popover is, so the element list reads it
    /// before the player bar, where the boards read it.
    @MainActor
    static func popover(
        _ content: some View,
        bottom: CGFloat,
        trailing: CGFloat,
        arrowFromTrailing: CGFloat,
        over window: some View
    ) -> some View {
        window.macLayers([
            MacLayer(id: "popover") {
                PlacedPopover(
                    content: content,
                    arrowSide: .bottom,
                    arrowFromTrailing: arrowFromTrailing
                )
                // The face holds its arrow under the body and a room for its
                // shadow around it.
                .padding(
                    .bottom,
                    bottom - popoverArrowLength - popoverShadowRoom
                )
                .padding(.trailing, trailing - popoverShadowRoom)
                .frame(
                    maxWidth: .infinity,
                    maxHeight: .infinity,
                    alignment: .bottomTrailing
                )
            }
        ])
    }

    /// `content` drawn as a popover over `window`, `distance` points from
    /// the window's top and `trailing` points in from its right, with the
    /// arrow on its top edge.
    @MainActor
    private static func placedFromTop(
        _ content: some View,
        distance: CGFloat,
        trailing: CGFloat,
        arrowFromTrailing: CGFloat,
        over window: some View
    ) -> some View {
        // An overlay, so the popover's face and the room round it for its
        // shadow never change the window's own size.
        window.overlay(alignment: .topTrailing) {
            PlacedPopover(
                content: content,
                arrowSide: .top,
                arrowFromTrailing: arrowFromTrailing
            )
            // The face holds its arrow over the body and a room for its
            // shadow around it.
            .padding(.top, distance - popoverArrowLength - popoverShadowRoom)
            .padding(.trailing, trailing - popoverShadowRoom)
            // The app's popover is a window of its own. The boards read
            // one hung from the top after the window it opens from, not
            // among the rows it covers.
            .accessibilitySortPriority(-1)
        }
    }
}

extension ShotStage {
    /// This stage, drawn once the window holds its attached sheet.
    ///
    /// A sheet that becomes key gives its first text field the keyboard,
    /// which draws that field focused. With `atRest`, the stage takes the
    /// keyboard from the sheet's field, for a board that draws every field
    /// at rest.
    func awaitingSheet(atRest: Bool = false) -> ShotStage {
        ShotStage(view, isReady: isReady) { host in
            let sheet = host.window?.attachedSheet
            if atRest { sheet?.makeFirstResponder(nil) }
            return isDrawn(host) && sheet != nil
        }
    }

    /// This stage, drawn once the window's attached sheet holds a sheet of
    /// its own.
    func awaitingSheetOnSheet() -> ShotStage {
        ShotStage(view, isReady: isReady) { host in
            isDrawn(host) && host.window?.attachedSheet?.attachedSheet != nil
        }
    }
}

extension ShotStage {
    /// Leaves the window's field at rest for a board that shows it unfocused.
    @MainActor
    static func leaveField(in host: NSView) -> Bool {
        guard let window = host.window else { return false }
        return window.makeFirstResponder(nil)
    }

    /// Whether a field of `window` has the keyboard, with the caret after its
    /// text. A field that takes the keyboard selects its text, where a person
    /// who just typed it has the caret after it, so this moves the caret
    /// there.
    @MainActor
    static func caretAfterTypedText(in window: NSWindow?) -> Bool {
        guard let editor = typedFieldEditor(in: window) else { return false }
        editor.selectedRange = NSRange(
            location: editor.string.utf16.count,
            length: 0
        )
        return true
    }

    /// Whether a field of `window` has the keyboard with all its text
    /// selected, as AppKit leaves a field that takes the keyboard.
    @MainActor
    static func selectsFieldText(in window: NSWindow?) -> Bool {
        guard let editor = typedFieldEditor(in: window) else { return false }
        return editor.selectedRange
            == NSRange(location: 0, length: editor.string.utf16.count)
    }

    /// The editor of the field of `window` that has the keyboard, once it has
    /// text and shows that text's whole line. AppKit can lay the editor out
    /// shorter than its line for a moment, which cuts the letters off. The
    /// line's height comes from the font: reading the editor's own
    /// `layoutManager` would move it to TextKit 1, which draws the selection
    /// another way.
    @MainActor
    private static func typedFieldEditor(in window: NSWindow?) -> NSTextView? {
        guard let editor = window?.firstResponder as? NSTextView,
            !editor.string.isEmpty,
            let font = editor.font
        else { return nil }
        let line = NSLayoutManager().defaultLineHeight(for: font)
        return editor.visibleRect.height >= line ? editor : nil
    }

    /// This stage, drawn once its sheet's focused field holds the caret after
    /// the text the board has the person type there.
    func awaitingTypedText() -> ShotStage {
        ShotStage(view, isReady: isReady) { host in
            isDrawn(host)
                && Self.caretAfterTypedText(in: host.window?.attachedSheet)
        }
    }
}

extension ShotStage {
    /// This stage, drawn once an alert is up on the window or on a layer's
    /// panel over it.
    func awaitingAlert() -> ShotStage {
        ShotStage(view, isReady: isReady) { host in
            isDrawn(host) && host.window.map(holdsSheet) == true
        }
    }
}

/// Whether `window`, or a window over it such as a layer's panel, holds an
/// attached sheet.
@MainActor
private func holdsSheet(_ window: NSWindow) -> Bool {
    window.attachedSheet != nil
        || (window.childWindows ?? []).contains(where: holdsSheet)
}

/// The length of a popover's arrow and the room around its face for the
/// shadow, which BaeKit's `MacPopoverFace` draws.
let popoverArrowLength = MacPopoverMetrics.arrowLength
let popoverShadowRoom = MacPopoverMetrics.shadowRoom

/// `content` in the popover face the app draws, its arrow on the `arrowSide`
/// edge `arrowFromTrailing` points in from the right edge.
private struct PlacedPopover<Content: View>: View {
    let content: Content
    let arrowSide: Edge
    let arrowFromTrailing: CGFloat

    @State
    private var width: CGFloat = 0

    var body: some View {
        MacPopoverInPlace(
            arrowSide: arrowSide,
            arrowShift: width / 2 - arrowFromTrailing
        ) {
            content
                .fixedSize(horizontal: false, vertical: true)
                .onGeometryChange(for: CGFloat.self, of: { $0.size.width }) {
                    width = $0
                }
        }
    }
}

/// The Settings window as the app draws it, `SettingsWindowLayout`, on the
/// page `chosen`, with `page` as that page's view, and the sync, Subsonic and paused
/// upload states the sidebar's badges read.
struct SettingsWindowShot<Page: View>: View {
    let shown: BridgeSyncShown
    let undoneSetup: BridgeUndoneStorageSetup?
    let subsonic: SubsonicStore
    let uploadsPaused: Bool
    let page: Page

    /// The pane the window is on, as the person left it.
    @State
    private var navigation: SettingsNavigation

    init(
        on chosen: SettingsPage = .library,
        shown: BridgeSyncShown = .fixtureSynced,
        undoneSetup: BridgeUndoneStorageSetup? = nil,
        subsonic: SubsonicStore = SubsonicStore(),
        uploadsPaused: Bool = false,
        page: Page
    ) {
        self.shown = shown
        self.undoneSetup = undoneSetup
        self.subsonic = subsonic
        self.uploadsPaused = uploadsPaused
        self.page = page
        let navigation = SettingsNavigation()
        navigation.selectedPage = chosen
        _navigation = State(initialValue: navigation)
    }

    var body: some View {
        SettingsWindowLayout(navigation: navigation) { page }
            .environment(navigation)
            .environment(BugReports.recording())
            .environment(UiStore())
            .environment(DownloadStore())
            .environment(OutboxStore(uploadsPaused: uploadsPaused))
            .environment(subsonic)
            .environment(
                SyncStatusStore(
                    snapshot: BridgeSyncStatusSnapshot(
                        shown: shown,
                        setupRunning: false,
                        hasCloudHome: true,
                        undoneSetup: undoneSetup
                    )
                )
            )
    }
}

/// The windows of the open menus a scene shows (`OverWindow.menu`), which the
/// element list reads after everything under them, as a board lists an open
/// menu, or before the element a menu names (`readBefore`).
@MainActor
enum ShotMenuWindows {
    private static let windows = NSHashTable<NSWindow>.weakObjects()
    private static let names =
        NSMapTable<NSWindow, NSString>.weakToStrongObjects()

    static func holds(_ window: NSWindow) -> Bool {
        windows.contains(window)
    }

    /// The name of the element that `window`'s menu is read before, or nil
    /// for a menu read after everything.
    static func readBefore(_ window: NSWindow) -> String? {
        names.object(forKey: window) as String?
    }

    static func add(_ window: NSWindow, readBefore: String?) {
        windows.add(window)
        if let readBefore {
            names.setObject(readBefore as NSString, forKey: window)
        }
    }
}

/// Marks the window it is in as an open menu's.
private struct MenuWindowMark: NSViewRepresentable {
    var readBefore: String?

    final class Mark: NSView {
        var readBefore: String?

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            guard let window else { return }
            MainActor.assumeIsolated {
                ShotMenuWindows.add(window, readBefore: readBefore)
            }
        }
    }

    func makeNSView(context: Context) -> NSView {
        let mark = Mark()
        mark.readBefore = readBefore
        return mark
    }

    func updateNSView(_ view: NSView, context: Context) {}
}

extension ShotScene {
    /// The labels of the elements the component under `host` shows, in a
    /// scene `size` points big: none before the view is in its window. A
    /// scene whose view reads before it draws waits on them.
    static func elementLabels(in host: NSView, size: CGSize) -> [String] {
        guard let window = host.window,
            let list = try? ShotElementList.read(
                board: "the component's reads",
                window: window,
                overlays: [],
                size: size,
                scale: ShotRenderer.scale
            )
        else { return [] }
        return list.elements.compactMap(\.label)
    }
}
