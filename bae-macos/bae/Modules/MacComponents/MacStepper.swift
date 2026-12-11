import BaeKit
import BaeKitViews
import SwiftUI

/// The system's stepper beside a count it changes, from 1 to 99, with its
/// label hidden and named by what it counts (`label`).
public struct MacStepper: View {
    @CountsBody(MacStepper.self)
    private var countsBody

    let label: String
    @Binding
    var value: Int
    /// The stepper takes no input and dims, as while the release editor
    /// reads a file.
    var off = false

    public init(
        label: String,
        value: Binding<Int>,
        off: Bool = false
    ) {
        self.label = label
        _value = value
        self.off = off
    }

    public var body: some View {
        Stepper(value: $value, in: 1...99) {
            EmptyView()
        }
        .labelsHidden()
        .controlSize(.small)
        // The board's stepper box.
        .frame(width: 16, height: 22)
        .disabled(off)
        .opacity(off ? ThemeOpacity.off : 1)
        .accessibilityLabel(label)
        .countsLayout(countsBody)
    }
}
