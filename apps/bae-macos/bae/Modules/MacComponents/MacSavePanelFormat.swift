import AppKit

/// The Save as panel's format line: the "Format:" label beside the format
/// pop-up. The panel shows it as its accessory view.
public final class MacSavePanelFormat: NSView {
    /// The pop-up's frame in this view.
    public static let popupFrame = NSRect(x: 54, y: 5, width: 190, height: 24)

    public init(popup: NSPopUpButton) {
        super.init(frame: NSRect(x: 0, y: 0, width: 250, height: 34))
        let label = NSTextField(labelWithString: String(localized: "Format:"))
        label.frame = NSRect(x: 0, y: 10, width: 50, height: 14)
        addSubview(label)
        addSubview(popup)
        // VoiceOver reads a control by the label beside it only when the
        // control names that label.
        popup.setAccessibilityTitleUIElement(label)
    }

    @available(*, unavailable)
    public required init?(coder _: NSCoder) {
        preconditionFailure("MacSavePanelFormat is made in code")
    }
}
