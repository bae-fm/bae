#if os(macOS)
    import AppKit

    extension NSTextView {
        /// Selects text and points the caret in `accent`. macOS draws both in
        /// the Mac's accent, which bae never shows.
        public func colourSelectionAndCaret(in accent: AccentChoice) {
            selectedTextAttributes = [
                .backgroundColor: accent.textSelectionColor
            ]
            insertionPointColor = accent.appKitColor
        }
    }
#endif
