import AppKit
import BaeKit
import SwiftUI

/// The shadow of the open album's detail panel (0 18px 28px on the board),
/// drawn over the cards and headings and under the detail's slot, around
/// that slot's frame. A slot's hosted view draws nothing outside its frame,
/// so the grid draws the shadow beside the slot. The view's layer shows the
/// panel's stretchable shadow (`StretchableShadow.panel`), so the shadow
/// follows the slot's frame on every frame of the slot's animation.
final class AlbumGridShadowView: NSView {
    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        layerContentsRedrawPolicy = .onSetNeedsDisplay
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override var wantsUpdateLayer: Bool { true }

    override func updateLayer() {
        guard let layer, let scale = window?.backingScaleFactor else { return }
        let color = NSColor(Theme.shadow).cgColor
        let picture = StretchableShadow.panel.picture(
            page: color,
            color: color,
            scale: scale
        )
        layer.contents = picture.image
        layer.contentsScale = scale
        layer.contentsCenter = picture.center
    }

    override func viewDidChangeBackingProperties() {
        super.viewDidChangeBackingProperties()
        needsDisplay = true
    }

    override func viewDidChangeEffectiveAppearance() {
        super.viewDidChangeEffectiveAppearance()
        needsDisplay = true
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
            let shadow = panelShadow(of: id)
            shadow.frame = StretchableShadow.panel.frame(around: detail.frame)
            shadow.alphaValue = detail.alphaValue
            // A detail built again draws no panel until it has read its
            // album, and its shadow comes with the panel.
            shadow.isHidden = detail.reveal?.frame == nil
        }
        stackLayers()
    }

    /// The shadow of the detail slot `id`'s panel, made when the grid had
    /// none.
    func panelShadow(of id: AlbumGridCell.Identity) -> AlbumGridShadowView {
        if let shadow = panelShadows[id] { return shadow }
        let shadow = AlbumGridShadowView()
        addSubview(shadow)
        panelShadows[id] = shadow
        return shadow
    }

    /// Stacks the document's views, from the bottom: the cards and headings,
    /// the pinned strip, the panel shadows, the details. Sorting moves no view out of the
    /// document, and keeps the order within each layer.
    func stackLayers() {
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
    case pinnedStrip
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
        else if (view as? AlbumGridSlotView)?.pinsHeading == true {
            self = .pinnedStrip
        }
        else {
            self = .card
        }
    }

    static func < (lhs: Self, rhs: Self) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
