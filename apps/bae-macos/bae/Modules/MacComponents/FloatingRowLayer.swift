import AppKit
import BaeKit
import SwiftUI

/// Places a floating row from the pointer. A reorder drag calls `follow` for
/// each move of the pointer, and the row's AppKit view moves at once: no
/// SwiftUI state carries the pointer's position, so a step of the drag runs no
/// SwiftUI body.
@MainActor
public final class FloatingRowPointer {
    public init() {}

    fileprivate weak var view: FloatingRowNSView?

    /// The row's top is now `top`, in the layer's space.
    public func follow(top: CGFloat) {
        view?.follow(top: top)
    }
}

/// The copy of a dragged row, hosted in an AppKit view over the rows. While
/// the person drags, the row follows the pointer (`FloatingRowPointer`);
/// after the release, it glides into the slot it lands in and tells its owner
/// it has settled.
public struct FloatingRowLayer: NSViewRepresentable {
    /// What floats now.
    public struct Row {
        /// Names the dragged row: another id replaces the copy.
        let id: String
        /// The row as drawn, which the layer hosts.
        let content: AnyView
        /// The row's height.
        let height: CGFloat
        /// The row's top when the copy appears, or when a new drag takes
        /// it, in the layer's space.
        let top: CGFloat
        /// The top the row glides to after its release; nil while the
        /// pointer holds it.
        let settlingTop: CGFloat?

        public init(
            id: String,
            content: AnyView,
            height: CGFloat,
            top: CGFloat,
            settlingTop: CGFloat?
        ) {
            self.id = id
            self.content = content
            self.height = height
            self.top = top
            self.settlingTop = settlingTop
        }
    }

    /// The floating row, or nil while none floats.
    let row: Row?
    let pointer: FloatingRowPointer
    /// The row's glide into its slot has ended.
    let onSettled: @MainActor () -> Void

    public init(
        row: Row?,
        pointer: FloatingRowPointer,
        onSettled: @escaping @MainActor () -> Void
    ) {
        self.row = row
        self.pointer = pointer
        self.onSettled = onSettled
    }

    public func makeNSView(context _: Context) -> FloatingRowNSView {
        let view = FloatingRowNSView()
        pointer.view = view
        return view
    }

    public func updateNSView(_ view: FloatingRowNSView, context: Context) {
        pointer.view = view
        view.onSettled = onSettled
        view.show(
            row,
            content: row.map {
                context.environment.hostedEnvironment.install(on: $0.content)
            }
        )
    }
}

/// The AppKit view of `FloatingRowLayer`: it fills the rows it floats over
/// and takes no event.
public final class FloatingRowNSView: NSView {
    var onSettled: (@MainActor () -> Void)?

    private var hosting: NSHostingView<AnyView>?
    private var shownId: String?
    private var rowHeight: CGFloat = 0
    /// The top the row glides to, while it glides.
    private var settlingTop: CGFloat?
    /// Names the current glide, so the end of a cut-short one tells nothing.
    private var glide = 0

    // The top-left origin of the rows the layer floats over.
    public override var isFlipped: Bool { true }

    public override func hitTest(_: NSPoint) -> NSView? { nil }

    public override func layout() {
        super.layout()
        hosting?.setFrameSize(NSSize(width: bounds.width, height: rowHeight))
    }

    /// Shows `row` with `content`, or removes the copy when `row` is nil.
    @MainActor
    func show(_ row: FloatingRowLayer.Row?, content: AnyView?) {
        guard let row, let content else {
            hosting?.removeFromSuperview()
            hosting = nil
            shownId = nil
            settlingTop = nil
            glide += 1
            return
        }
        rowHeight = row.height
        if hosting == nil || shownId != row.id {
            hosting?.removeFromSuperview()
            let host = NSHostingView(rootView: content)
            host.sizingOptions = []
            host.frame = NSRect(
                x: 0,
                y: row.top,
                width: bounds.width,
                height: row.height
            )
            addSubview(host)
            hosting = host
            shownId = row.id
            settlingTop = nil
        }
        else {
            hosting?.rootView = content
        }
        if let top = row.settlingTop {
            settle(to: top)
        }
        else if settlingTop != nil {
            // A new grab of the row cuts its glide short.
            settlingTop = nil
            glide += 1
            hosting?.layer?.removeAllAnimations()
            hosting?.setFrameOrigin(NSPoint(x: 0, y: row.top))
        }
    }

    /// The pointer moved the row's top to `top`.
    func follow(top: CGFloat) {
        guard settlingTop == nil else { return }
        hosting?.setFrameOrigin(NSPoint(x: 0, y: top))
    }

    /// Glides the row to `top`, under the spring a release rides: the
    /// release's duration of a fifth of a second, with no bounce.
    @MainActor
    private func settle(to top: CGFloat) {
        guard settlingTop != top, let hosting else { return }
        settlingTop = top
        glide += 1
        let current = glide
        let from = hosting.layer?.presentation()?.position.y
        hosting.setFrameOrigin(NSPoint(x: 0, y: top))
        guard let layer = hosting.layer, let from,
            from != layer.position.y
        else {
            Task { @MainActor [weak self] in
                guard self?.glide == current else { return }
                self?.onSettled?()
            }
            return
        }
        // Mass 1 and a stiffness of (2π / 0.2)² make a spring whose period
        // is 0.2 s, and twice the root of the stiffness damps it with no
        // bounce.
        let stiffness = pow(2 * Double.pi / 0.2, 2)
        let spring = CASpringAnimation(keyPath: "position.y")
        spring.mass = 1
        spring.stiffness = stiffness
        spring.damping = 2 * stiffness.squareRoot()
        spring.initialVelocity = 0
        spring.fromValue = from
        spring.toValue = layer.position.y
        spring.duration = spring.settlingDuration
        CATransaction.begin()
        CATransaction.setCompletionBlock { [weak self] in
            MainActor.assumeIsolated {
                guard self?.glide == current else { return }
                self?.onSettled?()
            }
        }
        layer.add(spring, forKey: "glide")
        CATransaction.commit()
    }
}
