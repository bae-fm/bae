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
    /// set on it.
    private let face: CALayer = StillLayer.make()
    /// Holds `face` and masks away the part of its shadow under the panel. A
    /// detail that leaves fades its slot and this view each on its own, and
    /// a shadow under the panel would show through the fading panel.
    private let outside: CALayer = StillLayer.make()
    private let cutout: CAShapeLayer = StillLayer.make()

    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        face.shadowColor = NSColor(Theme.shadow).cgColor
        face.shadowOpacity = 1
        // A CSS blur of B is a Gaussian of deviation B / 2, which is the
        // radius of a layer's shadow (`ShadowedFace` does the same).
        face.shadowRadius = ThemeShadow.panelBlur / 2
        face.shadowOffset = CGSize(width: 0, height: -ThemeShadow.panelOffset)
        cutout.fillRule = .evenOdd
        outside.mask = cutout
        outside.addSublayer(face)
        layer?.addSublayer(outside)
    }

    /// How far the shadow reaches past the panel: its offset, and three
    /// deviations of its blur, past which a Gaussian draws nothing a pixel
    /// shows.
    private static let reach =
        ThemeShadow.panelOffset + 3 * ThemeShadow.panelBlur / 2

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func layout() {
        super.layout()
        // The shadow follows the slot's frame on the frame it changes, not on
        // the layer's own animation.
        let panel = CGPath(
            roundedRect: bounds,
            cornerWidth: ThemeRadius.panel,
            cornerHeight: ThemeRadius.panel,
            transform: nil
        )
        outside.frame = bounds.insetBy(dx: -Self.reach, dy: -Self.reach)
        face.frame = outside.bounds
        var toPanel = CGAffineTransform(translationX: Self.reach, y: Self.reach)
        face.shadowPath = panel.copy(using: &toPanel)
        let area = CGMutablePath()
        area.addRect(outside.bounds)
        area.addPath(panel, transform: toPanel)
        cutout.frame = outside.bounds
        cutout.path = area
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
        for (id, detail) in slots.compactMapValues(\.hosted) where id.isDetail {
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
    /// the ⋯ button, the panel shadows, the details. Sorting moves no view out of the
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
    /// The ⋯ button of the card under the pointer.
    case moreButton
    case panelShadow
    case detail

    @MainActor
    init(of view: NSView) {
        if view is AlbumCardMoreButton {
            self = .moreButton
        }
        else if view is AlbumGridShadowView {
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
