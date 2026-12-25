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
        Stepper(value: Binding(get: { value }, set: { step($0) }), in: 1...99) {
            EmptyView()
        }
        .labelsHidden()
        .controlSize(.small)
        // The board's stepper box.
        .frame(width: 16, height: 22)
        .modifier(StepperOpacity())
        .accessibilityLabel(label)
        .countsLayout(countsBody)
    }
}

/// Read the enabled state here so dimming the stepper leaves its binding intact.
private struct StepperOpacity: ViewModifier {
    @Environment(\.isEnabled)
    private var isEnabled

    func body(content: Content) -> some View {
        content.opacity(isEnabled ? 1 : ThemeOpacity.off)
    }
}
