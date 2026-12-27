import BaeKit

#if canImport(AppKit)
    import AppKit
    import OSLog
    import SwiftUI

    private let menuButtonLog = Logger.bae("menu")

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
    /// button's name (`View.readAsMenuButton`).
    struct MacMenuButtonAccessibility: NSViewRepresentable {
        let presentation: MacMenuPresentation
        /// Whether the button has the keyboard focus.
        let isFocused: Bool
        /// Opens the menu.
        let press: () -> Void

        func makeNSView(context: Context) -> ButtonView {
            ButtonView(presentation: presentation)
        }

        func updateNSView(_ view: ButtonView, context: Context) {
            view.presentation = presentation
            view.press = press
            view.isEnabled = context.environment.isEnabled
            let gainsFocus = isFocused && !view.isFocused
            view.isFocused = isFocused
            // AppKit says where the focus is as the first responder changes,
            // before this element knows that its button has it.
            if gainsFocus {
                NSAccessibility.post(
                    element: view,
                    notification: .focusedUIElementChanged
                )
            }
        }

        final class ButtonView: NSView {
            fileprivate var presentation: MacMenuPresentation
            fileprivate var press: () -> Void = {}
            fileprivate var isEnabled = true
            fileprivate var isFocused = false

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

            /// The button's place. This view stands in for the button outside
            /// the window, and SwiftUI on macOS 27.0 gives it no place of its
            /// own in a lazy stack.
            override func accessibilityFrame() -> NSRect {
                guard let frame = presentation.anchor.screenFrame else {
                    menuButtonLog.debug(
                        "No accessibility frame: the menu button is in no window"
                    )
                    return super.accessibilityFrame()
                }
                return frame
            }

            override func isAccessibilityExpanded() -> Bool {
                presentation.session?.isOpen ?? false
            }

            override func isAccessibilityEnabled() -> Bool { isEnabled }

            override func isAccessibilityFocused() -> Bool { isFocused }

            override func accessibilityPerformPress() -> Bool {
                guard isEnabled else { return false }
                press()
                return true
            }
        }
    }

    extension View {
        /// This button as assistive technology reads it: a
        /// `MacMenuButtonAccessibility`, to which `named` gives the button's
        /// name, and its value when it has one.
        func readAsMenuButton<Read: View>(
            presentation: MacMenuPresentation,
            press: @escaping () -> Void,
            named: @escaping (MacMenuButtonAccessibility) -> Read
        ) -> some View {
            modifier(
                ReadAsMenuButton(
                    presentation: presentation,
                    press: press,
                    named: named
                )
            )
        }
    }

    private struct ReadAsMenuButton<Read: View>: ViewModifier {
        let presentation: MacMenuPresentation
        let press: () -> Void
        let named: (MacMenuButtonAccessibility) -> Read

        /// Read here, so a move of the focus runs this body and not the
        /// button's.
        @FocusState
        private var focused: Bool

        func body(content: Content) -> some View {
            content
                .focused($focused)
                .accessibilityRepresentation {
                    named(
                        MacMenuButtonAccessibility(
                            presentation: presentation,
                            isFocused: focused,
                            press: press
                        )
                    )
                }
        }
    }
#endif
