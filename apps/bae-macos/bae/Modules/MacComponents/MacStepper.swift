import BaeKit
import BaeKitViews
import SwiftUI

/// The system's stepper beside a count it changes, from 1 to 99, with its
/// label hidden and named by what it counts (`label`).
public struct MacStepper: View {
    @CountsBody(MacStepper.self)
    private var countsBody
    @Environment(\.isEnabled)
    private var isEnabled

    let label: String
    let value: Int
    /// Takes the count a step makes.
    let step: (Int) -> Void

    public init(
        label: String,
        value: Int,
        step: @escaping (Int) -> Void
    ) {
        self.label = label
        self.value = value
        self.step = step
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
        .opacity(isEnabled ? 1 : ThemeOpacity.off)
        .accessibilityLabel(label)
        .countsLayout(countsBody)
    }
}
