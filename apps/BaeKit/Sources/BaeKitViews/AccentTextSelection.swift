import BaeKit

#if os(macOS)
    import AppKit
    import SwiftUI

    /// Colours the selection and caret of the window's shared field editor in
    /// the accent the person chose, as the view enters the window and as the
    /// accent changes, so a field being edited takes a new accent at once.
    /// AppKit colours the editor again each time a cell sets it up, which
    /// `EditedCell` answers.
    struct AccentTextSelection: NSViewRepresentable {
        let accent: AccentChoice

        func makeNSView(context _: Context) -> SelectionView {
            SelectionView(accent: accent)
        }

        func updateNSView(_ view: SelectionView, context _: Context) {
            view.accent = accent
        }

        final class SelectionView: NSView {
            var accent: AccentChoice {
                didSet { apply() }
            }

            init(accent: AccentChoice) {
                self.accent = accent
                super.init(frame: .zero)
            }

            @available(*, unavailable)
            required init?(coder _: NSCoder) {
                fatalError("init(coder:) has not been implemented")
            }

            override func viewDidMoveToWindow() {
                super.viewDidMoveToWindow()
                apply()
            }

            private func apply() {
                guard
                    let editor = window?.fieldEditor(true, for: nil)
                        as? NSTextView
                else { return }
                editor.colourSelectionAndCaret(in: accent)
            }
        }
    }
#endif
