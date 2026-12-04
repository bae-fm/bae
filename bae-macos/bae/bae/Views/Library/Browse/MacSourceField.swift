import BaeKit
import SwiftUI

/// One field of a person's editor: its label, its value as text the person
/// can't type into, and a pop-up beside it that names the source the value
/// came from. Opening the pop-up asks every linked source for its value as it
/// is now (`menu`); picking a source fills the field with its value.
struct MacSourceField: View {
    let label: LocalizedStringKey
    let value: String
    /// What the open pop-up lists; `nil` while core has not answered. The
    /// field calls it only while the pop-up is open, so a view that draws the
    /// field does not read what the menu changes.
    let menu: () -> SourceMenuModel?
    /// The line that names the sources core could not reach.
    let offline: (String) -> String
    /// The source the value came from, when it is known: the pop-up names
    /// it, and the menu checks it.
    var checked: BridgePersonSource?
    /// What a source with nothing for the field says in the menu.
    var none: String
    @Binding
    var isOpen: Bool

    var body: some View {
        FieldColumn {
            MacTextField(label) {
                HStack(alignment: .top, spacing: ThemeSpace.related) {
                    Text(verbatim: value)
                        .themeText(.body)
                        .lineLimit(3)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .modifier(
                            FieldChrome(
                                focused: false,
                                style: .boxed,
                                invalid: false
                            )
                        )
                        .textSelection(.enabled)
                    popUp
                }
            }
        }
    }

    private var popUp: some View {
        // The pop-up lists what the sources answer while it is open, and
        // a spinner until core has answered.
        let model = isOpen ? menu() : nil
        return MacPopUpButton(
            label: Text("Source"),
            selection: Binding(
                get: { checked },
                set: { source in
                    for row in model?.rows ?? [] where row.source == source {
                        if case .gives(_, let choose) = row.line {
                            choose()
                        }
                    }
                }
            ),
            // The closed pop-up names the source the value came from.
            placeholder: checked?.name ?? String(localized: "Source"),
            isOpen: $isOpen
        ) {
            SourceMenuModel.popUpEntries(
                model,
                offline: offline,
                none: none
            )
        }
        .frame(width: 120)
    }
}
