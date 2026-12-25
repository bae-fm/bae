import BaeKit
import SwiftUI

/// The boxes of a PIN, one per digit, in a row that reads from left to right
/// in each language, as a number does. `box` draws one box from the digit
/// typed into it, empty until then, and from whether it is the box for the
/// next digit: the last box once every digit is typed. VoiceOver skips the
/// boxes.
public struct PinBoxes<Box: View>: View {
    @CountsBody(PinBoxes.self)
    private var countsBody

    private let digits: Int
    private let value: String
    private let box: (String, Bool) -> Box

    public init(
        digits: Int,
        value: String,
        @ViewBuilder box: @escaping (_ digit: String, _ isNext: Bool) -> Box
    ) {
        self.digits = digits
        self.value = value
        self.box = box
    }

    public var body: some View {
        let typed = Array(value)
        let next = min(typed.count, digits - 1)
        HStack(spacing: ThemeSpace.related) {
            ForEach(0..<digits, id: \.self) { index in
                box(
                    index < typed.count ? String(typed[index]) : "",
                    index == next
                )
            }
        }
        .environment(\.layoutDirection, .leftToRight)
        .accessibilityHidden(true)
        .countsLayout(countsBody)
    }
}
