import BaeKit
import BaeKitViews
import SwiftUI

/// A code the person reads off a receiver's screen and types: one box per
/// digit (`digits`, which core states). The field rings the box where the
/// next digit goes while it has focus, and shows each digit as the person
/// types it, on the number pad. `error` goes under the boxes in red, with
/// every box ringed in red; `waiting` names a wait under them after a
/// spinner. `off` dims the boxes and takes no typing.
public struct IosPinField: View {
    @CountsBody(IosPinField.self)
    private var countsBody

    @Binding
    private var code: String
    private let digits: Int
    private let label: Text
    private let error: Text?
    private let waiting: Text?
    private let isOff: Bool

    private let focus: FocusState<Bool>.Binding

    /// A box's width, as the board draws it.
    private static var cellWidth: CGFloat { 40 }

    public init(
        code: Binding<String>,
        digits: Int,
        label: Text,
        focus: FocusState<Bool>.Binding,
        error: Text? = nil,
        waiting: Text? = nil,
        off: Bool = false
    ) {
        self._code = code
        self.digits = digits
        self.label = label
        self.focus = focus
        self.error = error
        self.waiting = waiting
        self.isOff = off
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            cells
            if let error {
                error
                    .themeText(.detail)
                    .foregroundStyle(Theme.danger)
            }
            if let waiting {
                IosSpinner(waiting)
            }
        }
        .padding(.horizontal, ThemeSpace.edge)
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }

    private var cells: some View {
        HStack(spacing: ThemeSpace.related) {
            ForEach(0..<digits, id: \.self) { index in
                Text(verbatim: digit(at: index))
                    .themeText(.title)
                    .monospacedDigit()
                    .frame(width: Self.cellWidth, height: ThemeSize.field)
                    .background(Theme.tile, in: .rect(cornerRadius: ThemeRadius.field))
                    .overlay {
                        RoundedRectangle(cornerRadius: ThemeRadius.field)
                            .strokeBorder(
                                ring(at: index),
                                lineWidth: isRinged(index) ? 2 : ThemeSpace.hairline
                            )
                    }
            }
        }
        .opacity(isOff ? ThemeOpacity.off : 1)
        .accessibilityHidden(true)
        .background {
            TextField(text: digitsOnly) { label }
                .keyboardType(.numberPad)
                .textContentType(.oneTimeCode)
                .focused(focus)
                .disabled(isOff)
                .opacity(0.01)
                .accessibilityLabel(label)
                .accessibilityValue(Text(verbatim: code))
                .accessibilityHidden(false)
        }
        .contentShape(.rect)
        .onTapGesture { if !isOff { focus.wrappedValue = true } }
    }

    /// The code as the person types it: ASCII digits, at most as many as the
    /// boxes.
    private var digitsOnly: Binding<String> {
        Binding(
            get: { code },
            set: { typed in
                code = typed.asciiDigits(upTo: digits)
            }
        )
    }

    private func digit(at index: Int) -> String {
        guard index < code.count else { return "" }
        return String(code[code.index(code.startIndex, offsetBy: index)])
    }

    /// Whether the box at `index` takes the strong ring: every box while
    /// the code is wrong, and the box of the next digit while the field has
    /// focus.
    private func isRinged(_ index: Int) -> Bool {
        error != nil || (focus.wrappedValue && !isOff && index == min(code.count, digits - 1))
    }

    private func ring(at index: Int) -> Color {
        if error != nil { return Theme.danger }
        return isRinged(index) ? Theme.accent : Theme.hairline
    }
}
