import AppKit
import BaeKit
import SwiftUI

/// The shadow of the open album's detail panel (0 18px 28px on the board),
/// drawn under the grid's slots at the detail slot's frame. A slot's hosted
/// view draws nothing outside its frame, so the grid draws the shadow beside
/// the slot, where it follows the row's height on every frame while the
/// slot's content stays clipped to the row.
final class AlbumGridShadowView: NSView {
    /// The panel's shadow, on a sublayer: AppKit manages the shadow of a
    /// layer-backed view's own layer (`NSView.shadow`) and resets what is
    /// set on it. The panel hides what stands inside the shadow's path.
    private let face = CALayer()

    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        face.backgroundColor = NSColor(white: 0, alpha: 0.02).cgColor
        face.shadowColor = NSColor(Theme.shadow).cgColor
        face.shadowOpacity = 1
        // A layer's blur radius is twice the deviation of its Gaussian, as
        // the board's CSS blur is.
        face.shadowRadius = ThemeShadow.panelBlur
        face.shadowOffset = CGSize(width: 0, height: -ThemeShadow.panelOffset)
        layer?.addSublayer(face)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func layout() {
        super.layout()
        // The shadow follows the slot's frame on the frame it changes, not on
        // the layer's own animation.
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        face.frame = bounds
        face.shadowPath = CGPath(
            roundedRect: bounds,
            cornerWidth: ThemeRadius.panel,
            cornerHeight: ThemeRadius.panel,
            transform: nil
        )
        CATransaction.commit()
    }

    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    override func isAccessibilityElement() -> Bool { false }
}

extension AlbumGridDocumentView {
    /// Puts a shadow under the frame of each detail slot, and takes away the
    /// shadow of each detail that has no slot.
    func placeShadow() {
        for (id, shadow) in panelShadows where slots[id] == nil {
            shadow.removeFromSuperview()
            panelShadows[id] = nil
        }
        for (id, detail) in slots where id.isDetail {
            let shadow = panelShadows[id] ?? AlbumGridShadowView()
            if shadow.superview == nil {
                addSubview(shadow, positioned: .below, relativeTo: nil)
            }
            panelShadows[id] = shadow
            shadow.frame = detail.frame
            shadow.alphaValue = detail.alphaValue
        }
    }
}
