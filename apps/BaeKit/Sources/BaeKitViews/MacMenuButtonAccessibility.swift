import BaeKit

#if canImport(AppKit)
    import AppKit
    import SwiftUI

    /// What a button that opens bae's menu keeps between bodies: where it is
    /// on screen, and its menu while that is open.
    @MainActor
    final class MacMenuPresentation {
        let anchor = WindowAnchor()
        var session: MacMenuSession?
    }

    /// A button that opens bae's menu as assistive technology reads it, in
    /// place of the button's own views: a pop-up button that says whether its
    /// menu is open, which neither SwiftUI's `Menu` nor a modifier says. It
    /// takes no clicks, so the button keeps them. Its caller gives it the
    /// button's name.
    struct MacMenuButtonAccessibility: NSViewRepresentable {
        let presentation: MacMenuPresentation
        /// Opens the menu.
        let press: () -> Void

        func makeNSView(context: Context) -> ButtonView {
            ButtonView(presentation: presentation)
        }

        func updateNSView(_ view: ButtonView, context: Context) {
            view.presentation = presentation
            view.press = press
            view.isEnabled = context.environment.isEnabled
        }

        final class ButtonView: NSView {
            fileprivate var presentation: MacMenuPresentation
            fileprivate var press: () -> Void = {}
            fileprivate var isEnabled = true

            fileprivate init(presentation: MacMenuPresentation) {
                self.presentation = presentation
                super.init(frame: .zero)
            }

            required init?(coder: NSCoder) { nil }

            override func hitTest(_ point: NSPoint) -> NSView? { nil }

            override func isAccessibilityElement() -> Bool { true }

            override func accessibilityRole() -> NSAccessibility.Role? {
                .popUpButton
            }

            override func isAccessibilityExpanded() -> Bool {
                presentation.session?.isOpen ?? false
            }

            override func isAccessibilityEnabled() -> Bool { isEnabled }

            override func accessibilityPerformPress() -> Bool {
                guard isEnabled else { return false }
                press()
                return true
            }
        }
    }
#endif
