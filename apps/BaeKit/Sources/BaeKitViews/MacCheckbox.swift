import BaeKit
import SwiftUI

/// A checkbox and its label, for an on/off choice in a row of controls. On the
/// Mac it is drawn in the accent the person chose.
public struct MacCheckbox<Label: View>: View {
    @CountsBody(MacCheckbox.self)
    private var countsBody

    private let toggle: Toggle<Label>

    /// A checkbox whose label is in the body type.
    public init(isOn: Binding<Bool>, @ViewBuilder label: () -> Label) {
        toggle = Toggle(isOn: isOn, label: label)
    }

    public var body: some View {
        toggle
            .themeText(.body)
            #if os(macOS)
                .toggleStyle(.accentCheckbox)
            #endif
            .countsLayout(countsBody)
    }
}

extension MacCheckbox where Label == Text {
    public init(_ title: LocalizedStringKey, isOn: Binding<Bool>) {
        self.init(isOn: isOn) { Text(title) }
    }
}
