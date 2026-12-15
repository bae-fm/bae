import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// One field of a person's editor: its label, its value under it as text the
/// person can't type into, and a pop-up beside the value that names the source the value
/// came from. Opening the pop-up asks every linked source for its value as it
/// is now (`menu`); picking a source fills the field with its value.
struct MacSourceField: View {
    @CountsBody(MacSourceField.self)
    private var countsBody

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
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            Text(label)
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
            HStack(alignment: .top, spacing: ThemeSpace.group) {
                Text(verbatim: value)
                    // The board sets the value's lines at the body's line
                    // height in the form's detail type.
                    .themeText(.detail, line: .body)
                    .foregroundStyle(Theme.textPrimary)
                    .padding(.top, ThemeSpace.compact)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .textSelection(.enabled)
                popUp
            }
        }
        // The board opens the menu under the whole field, its right edge on
        // the pop-up's.
        .popUpMenusOpenUnder()
        .countsLayout(countsBody)
    }

    private var popUp: some View {
        // The pop-up lists what the sources answer while it is open, and
        // a spinner until core has answered.
        let model = isOpen ? menu() : nil
        return MacPopUpButton(
            label: Text("Source"),
            // Each option runs its own row's choice.
            selection: Binding(get: { checked }, set: { _ in }),
            // The closed pop-up names the source the value came from.
            placeholder: checked?.name ?? String(localized: "Source"),
            isOpen: $isOpen,
            listsSources: true
        ) {
            SourceMenuModel.popUpEntries(
                model,
                offline: offline,
                none: none
            )
        }
    }
}
