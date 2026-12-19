import AppKit

/// A text field's pending request to take the keyboard: served at once when
/// the field is in a window, else as soon as it is put in one, by the
/// `FocusingTextField` it is attached to.
@MainActor
public final class FieldFocus {
    public init() {}

    private weak var field: NSTextField?
    private var pending = false
    /// Whether the field was on when its view last said so.
    private var wasOn = false

    /// Take the keyboard now, or once the field is in a window.
    public func request() {
        pending = true
        serve()
    }

    /// Note whether the field is on, and take the keyboard each time it
    /// turns on: as it appears on, and again when it turns back on, since
    /// turning a field off takes the keyboard from it and AppKit gives it
    /// back to no field. A field's view calls this as it makes the field and
    /// each time it updates it.
    public func takeWhenTurnedOn(_ on: Bool) {
        defer { wasOn = on }
        if on, !wasOn { request() }
    }

    fileprivate func attach(_ field: NSTextField) {
        self.field = field
        serve()
    }

    /// Take the keyboard if a request is pending and the field can.
    fileprivate func serve() {
        guard pending, let field, let window = field.window else {
            return
        }
        pending = false
        window.makeFirstResponder(field)
    }
}

/// A text field that serves its focus's request as soon as it is put in a
/// window: SwiftUI installs a representable's field before the field has
/// one.
public class FocusingTextField: NSTextField {
    public var focus: FieldFocus? {
        didSet { focus?.attach(self) }
    }

    public override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        focus?.serve()
    }
}
