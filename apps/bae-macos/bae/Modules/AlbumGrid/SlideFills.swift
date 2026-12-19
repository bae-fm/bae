import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI
import os.log

private let slideFillsLogger = Logger.bae("SlideFills")

/// The delegate of a layer that refuses every implicit animation, so that no
/// change to the layer needs a transaction around it.
private final class RefusesActions: NSObject, CALayerDelegate {
    func action(for layer: CALayer, forKey event: String) -> CAAction? {
        NSNull()
    }
}

/// The fills that the main window draws as plain layers behind a section
/// that SwiftUI draws, so that a fill moves and resizes on the compositor
/// while the side pane slides, on the pane's spring and begin time. A view
/// asks for a fill with `SlideFillBackground`, which places an anchor view where the
/// fill stands; the window draws the fill's layer at the anchor's frame.
///
/// While the pane slides, the section's text lays out on the main thread at
/// the pane's place on each frame, and the fills' layers move from where they
/// stood to where the section puts them once the pane has stopped: the window
/// lays the section out at that final width once, before the slide, and reads
/// each anchor's frame there.
@MainActor
public final class SlideFills {
    public init() {}

    /// The window's view, whose coordinates the layers use.
    public weak var host: NSView?

    private final class Fill {
        weak var anchor: SlideFillAnchorView?
        let layer = CALayer()
        /// Whether the compositor moves the layer until the slide ends, so
        /// that the anchor's frames on each frame of the slide leave it be.
        var driven = false
        /// Whether the window made the layer while it measured a slide: the
        /// fill is new, with no place to move from, and follows its anchor.
        var isNew = false
    }

    /// Where the fills report a bug in their own bookkeeping.
    public var bugReporter: (any BridgeBugReporter)?
    private let refusesActions = RefusesActions()
    private var fills: [ObjectIdentifier: Fill] = [:]
    /// Where each anchor stands at the width the section has once the pane
    /// stops, while the window measures it.
    private var measured: [ObjectIdentifier: CGRect]?

    #if DEBUG
        /// The recorder of a test, which counts how far the end of a slide
        /// moves each fill.
        public var recorder: MotionRecorderHandle?
    #endif

    /// An anchor stands at `frame` in the host's coordinates now.
    func report(_ anchor: SlideFillAnchorView, at frame: CGRect) {
        #if DEBUG
            recorder?.fillReported()
        #endif
        let id = ObjectIdentifier(anchor)
        let fill = fills[id] ?? make(for: anchor, id: id)
        if fill.layer.cornerRadius != anchor.radius {
            fill.layer.cornerRadius = anchor.radius
        }
        if fill.layer.backgroundColor != anchor.color {
            fill.layer.backgroundColor = anchor.color
        }
        if measured != nil {
            measured?[id] = frame
            // A fill the measuring made stands where the section puts it.
            if fill.isNew { place(fill, at: frame) }
            return
        }
        guard !fill.driven else { return }
        place(fill, at: frame)
    }

    /// Tells each anchor to report where it stands, for a frame that moved
    /// it with no layout of its own: a section centred in the window moves
    /// its card when the width changes and the card keeps its size.
    public func resync() {
        for fill in fills.values {
            fill.anchor?.report()
        }
    }

    /// An anchor left the window.
    func remove(_ anchor: SlideFillAnchorView) {
        let id = ObjectIdentifier(anchor)
        fills[id]?.layer.removeFromSuperlayer()
        fills[id] = nil
    }

    private func make(for anchor: SlideFillAnchorView, id: ObjectIdentifier)
        -> Fill
    {
        let fill = Fill()
        fill.anchor = anchor
        fill.isNew = measured != nil
        let layer = fill.layer
        layer.anchorPoint = .zero
        // A fill changes at once, and moves only on the springs of a slide.
        layer.delegate = refusesActions
        // Behind every view of the window, so the sections draw over it.
        host?.layer?.insertSublayer(layer, at: 0)
        fills[id] = fill
        return fill
    }

    private func place(_ fill: Fill, at frame: CGRect) {
        fill.layer.bounds = CGRect(origin: .zero, size: frame.size)
        fill.layer.position = frame.origin
    }

    // MARK: A slide

    /// Runs `layout`, which lays the section out at the width the pane leaves
    /// it, and returns where each anchor stands there.
    public func measure(_ layout: () -> Void) -> [ObjectIdentifier: CGRect] {
        measured = [:]
        layout()
        resync()
        guard let found = measured else {
            preconditionFailure("a layout ended the measuring of the fills")
        }
        measured = nil
        return found
    }

    /// Logs and reports a bug in the fills' own bookkeeping, and goes on.
    private func reportBug(operation: String, detail: String) {
        slideFillsLogger.reportBug(
            operation: operation,
            detail: detail,
            to: bugReporter
        )
    }

    /// Moves each fill that `final` places from where its layer stands to
    /// there, on `spring` beginning at `begin`.
    public func slide(
        to final: [ObjectIdentifier: CGRect],
        spring: Spring,
        begin: CFTimeInterval,
        key: String
    ) {
        #if DEBUG
            recorder?.fillsSlid(count: final.count, begin: begin)
        #endif
        for (id, frame) in final {
            guard let fill = fills[id] else {
                reportBug(
                    operation: "slide a fill with the side pane",
                    detail: "a fill was measured and then lost its layer"
                )
                continue
            }
            let was = AlbumGridLayerPlace(fill.layer)
            place(fill, at: frame)
            // A new fill follows its anchor on each frame of the slide.
            if fill.isNew {
                fill.isNew = false
                continue
            }
            fill.driven = true
            for move in was.moves(to: AlbumGridLayerPlace(fill.layer)) {
                move.layer.addSpring(
                    spring,
                    of: move.keyPath,
                    by: move.offset,
                    begin: begin,
                    key: "\(key) \(move.keyPath)"
                )
            }
        }
    }

    /// The pane has stopped: each fill stands where its anchor does, and a
    /// fill whose anchor has left the window goes.
    public func settle() {
        for (id, fill) in Array(fills) {
            fill.driven = false
            guard let anchor = fill.anchor, let frame = anchor.frameInHost
            else {
                reportBug(
                    operation: "settle a fill where the side pane stopped",
                    detail:
                        "a fill's anchor left the window without telling the fills"
                )
                fill.layer.removeFromSuperlayer()
                fills[id] = nil
                continue
            }
            #if DEBUG
                let was = AlbumGridLayerPlace(fill.layer)
                recorder?
                    .fillSettled(
                        moved: abs(was.position.x - frame.minX)
                            + abs(was.position.y - frame.minY)
                            + abs(was.size.width - frame.width)
                            + abs(was.size.height - frame.height)
                    )
            #endif
            place(fill, at: frame)
        }
    }
}

/// The view that marks where a fill stands: it draws nothing, and reports its
/// frame to the window's fills whenever it lays out.
final class SlideFillAnchorView: NSView {
    private weak var fills: SlideFills?
    var color: CGColor
    var radius: CGFloat

    init(fills: SlideFills, color: CGColor, radius: CGFloat) {
        self.fills = fills
        self.color = color
        self.radius = radius
        super.init(frame: .zero)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    /// Where the anchor stands in the window's view.
    var frameInHost: CGRect? {
        guard let host = fills?.host, window != nil else { return nil }
        return convert(bounds, to: host)
    }

    func report() {
        guard let frame = frameInHost else { return }
        fills?.report(self, at: frame)
    }

    override func layout() {
        super.layout()
        report()
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        if window == nil {
            fills?.remove(self)
        }
        else {
            report()
        }
    }

    /// The anchor takes no click: the section under the fill does.
    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    override func isAccessibilityElement() -> Bool { false }
}

extension EnvironmentValues {
    /// The window's fills, nil outside the main window, where a fill draws
    /// itself.
    @Entry
    public var slideFills: SlideFills?
}

/// A fill in the shape of a rounded rectangle, which the main window draws as
/// a layer that moves on the pane's spring, and any other host draws itself.
public struct SlideFillBackground: View {
    @CountsBody(SlideFillBackground.self)
    private var countsBody

    let fill: ThemeSurface
    let radius: CGFloat

    public init(
        fill: ThemeSurface,
        radius: CGFloat
    ) {
        self.fill = fill
        self.radius = radius
    }
    @Environment(\.slideFills)
    private var fills

    public var body: some View {
        Group {
            if let fills {
                SlideFillAnchor(
                    fills: fills,
                    fill: fill,
                    radius: radius
                )
            }
            else {
                RoundedRectangle(cornerRadius: radius).fill(fill)
            }
        }
        .countsLayout(countsBody)
    }
}

private struct SlideFillAnchor: NSViewRepresentable {
    let fills: SlideFills
    let fill: ThemeSurface
    let radius: CGFloat

    func makeNSView(context: Context) -> SlideFillAnchorView {
        SlideFillAnchorView(
            fills: fills,
            color: color(in: context.environment),
            radius: radius
        )
    }

    func updateNSView(_ view: SlideFillAnchorView, context: Context) {
        let color = color(in: context.environment)
        guard view.color != color || view.radius != radius else { return }
        view.color = color
        view.radius = radius
        view.needsLayout = true
    }

    private func color(in environment: EnvironmentValues) -> CGColor {
        fill.resolve(in: environment).resolve(in: environment).cgColor
    }
}

/// The page's background in a host that supplies no slide fills.
public struct PageBackground: View {

    public init() {}
    @CountsBody(PageBackground.self)
    private var countsBody

    public var body: some View {
        Rectangle()
            .fill(Theme.background)
            .ignoresSafeArea()
            .countsLayout(countsBody)
    }
}

extension View {
    /// Draws the page's background behind the view in a host that supplies no
    /// slide fills.
    public func pageBackground(unless fills: SlideFills?) -> some View {
        background {
            if fills == nil { PageBackground() }
        }
    }
}
