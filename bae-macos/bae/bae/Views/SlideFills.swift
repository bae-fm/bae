import AppKit
import BaeKit
import SwiftUI

/// The fills that the main window draws as plain layers behind a section
/// that SwiftUI draws, so that a fill moves and resizes on the compositor
/// while the side pane slides, on the pane's spring and begin time. A view
/// asks for a fill with `slideFill`, which places an anchor view where the
/// fill stands; the window draws the fill's layer at the anchor's frame.
///
/// While the pane slides, the section's text lays out on the main thread at
/// the pane's place on each frame, and the fills' layers move from where they
/// stood to where the section puts them once the pane has stopped: the window
/// lays the section out at that final width once, before the slide, and reads
/// each anchor's frame there.
@MainActor
final class SlideFills {
    /// The window's view, whose coordinates the layers use.
    weak var host: NSView?

    private final class Fill {
        weak var anchor: SlideFillAnchorView?
        let layer = CALayer()
        /// Whether the compositor moves the layer until the slide ends, so
        /// that the anchor's frames on each frame of the slide leave it be.
        var driven = false
    }

    private var fills: [ObjectIdentifier: Fill] = [:]
    /// Where each anchor stands at the width the section has once the pane
    /// stops, while the window measures it.
    private var measured: [ObjectIdentifier: CGRect]?

    #if DEBUG
        /// The recorder of a test, which counts how far the end of a slide
        /// moves each fill.
        var recorder: MotionRecorderHandle?
    #endif

    /// An anchor stands at `frame` in the host's coordinates now.
    func report(_ anchor: SlideFillAnchorView, at frame: CGRect) {
        #if DEBUG
            recorder?.fillReported()
        #endif
        let id = ObjectIdentifier(anchor)
        if measured != nil {
            measured?[id] = frame
            return
        }
        let fill = fills[id] ?? make(for: anchor, id: id)
        fill.layer.cornerRadius = anchor.radius
        fill.layer.backgroundColor = anchor.color
        guard !fill.driven else { return }
        place(fill.layer, at: frame)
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
        let layer = fill.layer
        layer.anchorPoint = .zero
        // A fill moves only on the springs of a slide.
        layer.actions = ["position": NSNull(), "bounds": NSNull()]
        // Behind every view of the window, so the sections draw over it.
        host?.layer?.insertSublayer(layer, at: 0)
        fills[id] = fill
        return fill
    }

    private func place(_ layer: CALayer, at frame: CGRect) {
        layer.bounds = CGRect(origin: .zero, size: frame.size)
        layer.position = frame.origin
    }

    // MARK: A slide

    /// The window starts to measure where the anchors stand once the
    /// section has the width the pane leaves it.
    func beginMeasuring() {
        measured = [:]
    }

    /// The window has laid the section out at its final width.
    func endMeasuring() -> [ObjectIdentifier: CGRect] {
        defer { measured = nil }
        return measured ?? [:]
    }

    /// Moves each fill that `final` places from where its layer stands to
    /// there, on `spring` beginning at `begin`.
    func slide(
        to final: [ObjectIdentifier: CGRect],
        spring: Spring,
        begin: CFTimeInterval,
        key: String
    ) {
        #if DEBUG
            recorder?.fillsSlid(count: final.count, begin: begin)
        #endif
        for (id, frame) in final {
            guard let fill = fills[id] else { continue }
            let layer = fill.layer
            let was = CGRect(
                origin: layer.position,
                size: layer.bounds.size
            )
            place(layer, at: frame)
            fill.driven = true
            layer.addSpring(
                spring,
                of: "position",
                by: .point(
                    CGPoint(
                        x: was.minX - frame.minX,
                        y: was.minY - frame.minY
                    )
                ),
                begin: begin,
                key: "\(key) position"
            )
            layer.addSpring(
                spring,
                of: "bounds.size",
                by: .size(
                    CGSize(
                        width: was.width - frame.width,
                        height: was.height - frame.height
                    )
                ),
                begin: begin,
                key: "\(key) size"
            )
        }
    }

    /// The pane has stopped: each fill stands where its anchor does.
    func settle() {
        for fill in fills.values {
            fill.driven = false
            guard let anchor = fill.anchor, let frame = anchor.frameInHost
            else { continue }
            #if DEBUG
                let was = CGRect(
                    origin: fill.layer.position,
                    size: fill.layer.bounds.size
                )
                recorder?
                    .fillSettled(
                        moved: abs(was.minX - frame.minX)
                            + abs(was.minY - frame.minY)
                            + abs(was.width - frame.width)
                            + abs(was.height - frame.height)
                    )
            #endif
            place(fill.layer, at: frame)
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

    private func report() {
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
    var slideFills: SlideFills?
}

/// A fill in the shape of a rounded rectangle, which the main window draws as
/// a layer that moves on the pane's spring, and any other host draws itself.
struct SlideFillBackground: View {
    @CountsBody(SlideFillBackground.self)
    private var countsBody

    let fill: ThemeSurface
    let radius: CGFloat
    @Environment(\.slideFills)
    private var fills
    @Environment(\.self)
    private var environment

    var body: some View {
        Group {
            if let fills {
                SlideFillAnchor(
                    fills: fills,
                    color: fill.resolve(in: environment)
                        .resolve(in: environment).cgColor,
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
    let color: CGColor
    let radius: CGFloat

    func makeNSView(context: Context) -> SlideFillAnchorView {
        SlideFillAnchorView(fills: fills, color: color, radius: radius)
    }

    func updateNSView(_ view: SlideFillAnchorView, context: Context) {
        view.color = color
        view.radius = radius
        view.needsLayout = true
    }
}

/// The page's background, which the main window draws behind its sections
/// and any other host draws itself.
struct PageBackground: View {
    @CountsBody(PageBackground.self)
    private var countsBody

    @Environment(\.slideFills)
    private var fills

    var body: some View {
        Group {
            if fills == nil {
                Rectangle().fill(Theme.background).ignoresSafeArea()
            }
        }
        .countsLayout(countsBody)
    }
}
