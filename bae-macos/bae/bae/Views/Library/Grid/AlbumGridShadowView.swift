import AppKit
import BaeKit
import SwiftUI

/// The shadow of the open album's detail panel (0 18px 28px on the board),
/// drawn over the cards and headings and under the detail's slot, at that
/// slot's frame. A slot's hosted
/// view draws nothing outside its frame, so the grid draws the shadow beside
/// the slot, where it follows the row's height on every frame while the
/// slot's content stays clipped to the row.
final class AlbumGridShadowView: NSView {
    /// The panel's shadow, on a sublayer: AppKit manages the shadow of a
    /// layer-backed view's own layer (`NSView.shadow`) and resets what is
    /// set on it. The panel hides what stands inside the shadow's path.
    private let face: CALayer = StillLayer.make()

    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        face.shadowColor = NSColor(Theme.shadow).cgColor
        face.shadowOpacity = 1
        // A CSS blur of B is a Gaussian of deviation B / 2, which is the
        // radius of a layer's shadow (`ShadowedFace` does the same).
        face.shadowRadius = ThemeShadow.panelBlur / 2
        face.shadowOffset = CGSize(width: 0, height: -ThemeShadow.panelOffset)
        layer?.addSublayer(face)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func layout() {
        super.layout()
        // The shadow follows the slot's frame on the frame it changes, not on
        // the layer's own animation.
        face.frame = bounds
        face.shadowPath = CGPath(
            roundedRect: bounds,
            cornerWidth: ThemeRadius.panel,
            cornerHeight: ThemeRadius.panel,
            transform: nil
        )
    }

    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    override func isAccessibilityElement() -> Bool { false }
}

extension AlbumGridDocumentView {
    /// Puts a shadow under the frame of each detail slot, shown once the slot
    /// draws its panel, and takes away the shadow of each detail that has no
    /// slot.
    func placeShadow() {
        for (id, shadow) in panelShadows where slots[id] == nil {
            shadow.removeFromSuperview()
            panelShadows[id] = nil
        }
        for (id, detail) in slots where id.isDetail {
            let shadow = panelShadows[id] ?? AlbumGridShadowView()
            if shadow.superview == nil {
                addSubview(shadow)
            }
            panelShadows[id] = shadow
            shadow.frame = detail.frame
            shadow.alphaValue = detail.alphaValue
            // A detail built again draws no panel until it has read its
            // album, and its shadow comes with the panel.
            shadow.isHidden = detail.reveal?.frame == nil
        }
        stackLayers()
    }

    /// Stacks the document's views, from the bottom: the cards and headings,
    /// the panel shadows, the details. Sorting moves no view out of the
    /// document, and keeps the order within each layer.
    private func stackLayers() {
        let layers = subviews.map(AlbumGridStackLayer.init(of:))
        guard layers != layers.sorted() else { return }
        sortSubviews(
            { first, second, _ in
                MainActor.assumeIsolated {
                    let first = AlbumGridStackLayer(of: first)
                    let second = AlbumGridStackLayer(of: second)
                    if first == second { return .orderedSame }
                    return first < second
                        ? .orderedAscending : .orderedDescending
                }
            },
            context: nil
        )
    }
}

/// The layer of the document's stack a view stands in, from the bottom.
private enum AlbumGridStackLayer: Int, Comparable {
    case card
    case panelShadow
    case detail

    @MainActor
    init(of view: NSView) {
        if view is AlbumGridShadowView {
            self = .panelShadow
        }
        else if (view as? AlbumGridSlotView)?.reveal != nil {
            self = .detail
        }
        else {
            self = .card
        }
    }

    static func < (lhs: Self, rhs: Self) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
