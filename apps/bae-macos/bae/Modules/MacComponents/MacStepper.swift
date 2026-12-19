import BaeKit
import BaeKitViews
import SwiftUI

/// The system's stepper beside a count it changes, from 1 to 99, with its
/// label hidden and named by what it counts (`label`).
public struct MacStepper: View {
    @CountsBody(MacStepper.self)
    private var countsBody

    let label: String
    let value: Int
    /// Takes the count a step makes.
    let step: (Int) -> Void
    /// The stepper takes no input and dims, as while the release editor
    /// reads a file.
    var off = false

    public init(
        label: String,
        value: Int,
        step: @escaping (Int) -> Void,
        off: Bool = false
    ) {
        self.label = label
        self.value = value
        self.step = step
        self.off = off
    }

    public var body: some View {
        // A binding passed in counts as changed at each update of the window,
        // so the stepper makes its own from the count and the action.
        Stepper(value: Binding(get: { value }, set: step), in: 1...99) {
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
