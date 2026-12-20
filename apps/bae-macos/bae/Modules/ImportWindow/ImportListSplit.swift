import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

/// The import list beside its pane, with a divider the person drags to
/// resize the list.
///
/// The list opens at its ideal width, 420 points, as the board draws it, with
/// the divider's hairline after it, and the divider moves it between its floor,
/// 410, and its ceiling, 460, never leaving the pane less than its own floor.
///
/// The split is an AppKit view that lays the list's and the pane's hosting
/// views out from its own bounds and the divider's position, in its own
/// layout pass: a step of a resize, a frame of the side pane's motion or a
/// move of the divider reruns no SwiftUI body.
struct ImportListSplit<List: View, Pane: View>: NSViewRepresentable {
    let paneFloor: CGFloat
    @ViewBuilder
    let list: () -> List
    @ViewBuilder
    let pane: () -> Pane

    func makeNSView(context: Context) -> ImportSplitNSView {
        ImportSplitNSView()
    }

    func updateNSView(_ view: ImportSplitNSView, context: Context) {
        view.paneFloor = paneFloor
        let hosted = context.environment.hostedEnvironment
        view.take(
            list: AnyView(SplitRoot(hosted: hosted, content: list)),
            hairline: AnyView(
                SplitRoot(hosted: hosted) { MacHairline(axis: .vertical) }
            ),
            pane: AnyView(SplitRoot(hosted: hosted, content: pane))
        )
    }
}

/// The root of one of the split's hosting views: its content, drawn with the
/// values the window hosts it with. The split hands each hosting view a new
/// root at each of its updates, and SwiftUI compares the new root with the
/// old one, so an update for a change of the window's environment that
/// changes neither the hosted values nor the content, such as the window
/// becoming key, runs no body here or in the content.
private struct SplitRoot<Content: View>: View {
    @CountsBody(SplitRoot.self)
    private var countsBody

    let hosted: HostedEnvironment
    let content: () -> Content

    var body: some View {
        // The root of a hosting view counts its body runs alone.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        hosted.install(on: AnyView(SplitPart(content: content)))
    }
}

/// A part of the split, which draws its content in its own body, so that
/// what the content reads of observed state reruns this body and no other.
private struct SplitPart<Content: View>: View {
    @CountsBody(SplitPart.self)
    private var countsBody

    let content: () -> Content

    var body: some View {
        content()
            .countsLayout(countsBody)
    }
}

/// The split's AppKit view (`ImportListSplit`).
final class ImportSplitNSView: NSView {
    static var floorWidth: CGFloat { 410 }
    static var idealWidth: CGFloat { 420 }
    static var ceilingWidth: CGFloat { 460 }

    override var isFlipped: Bool { true }

    var paneFloor: CGFloat = 0 {
        didSet { needsLayout = true }
    }

    private let list = NSHostingView<AnyView>.fixed()
    private let hairline = NSHostingView<AnyView>.fixed()
    private let pane = NSHostingView<AnyView>.fixed()
    private let grip = ImportSplitGrip()
    /// The list's width the divider gave it, before the bounds clamp it.
    private var listWidth = ImportSplitNSView.idealWidth

    override init(frame: NSRect) {
        super.init(frame: frame)
        // The accessibility tree reads the list, then the pane.
        for part in [list, hairline, pane, grip] {
            addSubview(part)
        }
        grip.split = self
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// Takes the roots that the two sides and the hairline draw next.
    func take(list: AnyView, hairline: AnyView, pane: AnyView) {
        self.list.rootView = list
        self.hairline.rootView = hairline
        self.pane.rootView = pane
        needsLayout = true
    }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        needsLayout = true
    }

    /// `width` between the floor and the ceiling that `total` leaves.
    private func clamped(_ width: CGFloat, in total: CGFloat) -> CGFloat {
        let ceiling = max(
            Self.floorWidth,
            min(Self.ceilingWidth, total - ThemeSpace.hairline - paneFloor)
        )
        return min(max(width, Self.floorWidth), ceiling)
    }

    override func layout() {
        super.layout()
        let width = clamped(listWidth, in: bounds.width)
        let height = bounds.height
        let line = ThemeSpace.hairline
        list.frame = CGRect(x: 0, y: 0, width: width, height: height)
        // The hairline stands after the list, outside its width as the
        // board's border is, and the grip's wider strip takes the drag.
        hairline.frame = CGRect(x: width, y: 0, width: line, height: height)
        let grabWidth = ThemeSpace.inline * 2
        grip.frame = CGRect(
            x: width + (line - grabWidth) / 2,
            y: 0,
            width: grabWidth,
            height: height
        )
        pane.frame = CGRect(
            x: width + line,
            y: 0,
            width: max(0, bounds.width - width - line),
            height: height
        )
        for part in [list, hairline, pane] {
            part.layoutSubtreeIfNeeded()
        }
    }

    // MARK: The divider's drag

    /// The list's width as the divider's drag began.
    fileprivate func beginDrag() -> CGFloat {
        clamped(listWidth, in: bounds.width)
    }

    /// Moves the divider to `width`.
    fileprivate func drag(to width: CGFloat) {
        listWidth = clamped(width, in: bounds.width)
        needsLayout = true
        layoutSubtreeIfNeeded()
    }
}

/// The strip over the divider that takes the drag and shows the resize
/// cursor.
final class ImportSplitGrip: NSView {
    /// The split that owns this strip. A drag can outlast the split when
    /// SwiftUI removes it mid-drag, and the drag then has nothing to move.
    weak var split: ImportSplitNSView?
    private var widthAtStart: CGFloat = 0
    private var pointerAtStart: CGFloat = 0

    override func resetCursorRects() {
        addCursorRect(bounds, cursor: .resizeLeftRight)
    }

    override func mouseDown(with event: NSEvent) {
        // The grip is the split's subview while it takes a press.
        guard let split else {
            preconditionFailure("a press reached a grip with no split")
        }
        widthAtStart = split.beginDrag()
        pointerAtStart = event.locationInWindow.x
    }

    override func mouseDragged(with event: NSEvent) {
        guard let split else { return }
        split.drag(
            to: widthAtStart + event.locationInWindow.x - pointerAtStart
        )
    }

    override func accessibilityRole() -> NSAccessibility.Role? { nil }
    override func isAccessibilityElement() -> Bool { false }
}
