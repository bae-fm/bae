import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// One field of a person's editor: its label, its value under it as text the
/// person can't type into, and a pop-up beside the value that names the source the value
/// came from. Opening the pop-up asks every linked source for its value as it
/// is now. Picking a source fills the field with its value.
struct MacSourceField: View {
    @CountsBody(MacSourceField.self)
    private var countsBody

    let field: PersonField
    let personId: String
    let language: String
    let value: String
    /// The source the value came from, when it is known: the pop-up names
    /// it, and the menu checks it.
    let checked: BridgePersonSource?
    let menu: (BridgePersonSourceMenus) -> SourceMenuModel

    @Environment(PersonSources.self)
    private var sources
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var isOpen = false
    @State
    private var reader = AsyncSubscriptionReader<BridgePersonSourceMenus>()

    init(
        field: PersonField,
        personId: String,
        language: String,
        value: String,
        checked: BridgePersonSource?,
        menu: @escaping (BridgePersonSourceMenus) -> SourceMenuModel
    ) {
        self.field = field
        self.personId = personId
        self.language = language
        self.value = value
        self.checked = checked
        self.menu = menu
    }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            Text(field.label)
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
        .readTask(id: isOpen ? language : nil) {
            if isOpen {
                let (sources, personId, language) = (
                    sources, personId, language
                )
                reader.open(
                    { try await sources.menus(personId, language) },
                    onError: { [uiStore] in uiStore.showError($0) }
                )
            }
            else {
                reader.close()
            }
        }
        .onDisappear { reader.close() }
        .countsLayout(countsBody)
    }

    private var popUp: some View {
        // The pop-up lists what the sources answer while it is open, and
        // a spinner until core has answered.
        let model = isOpen ? reader.value.map(menu) : nil
        return MacPopUpButton(
            label: Text("Source"),
            // Each option runs its own row's choice.
            selection: .constant(checked),
            // The closed pop-up names the source the value came from.
            placeholder: checked?.name ?? String(localized: "Source"),
            isOpen: $isOpen,
            listsSources: true
        ) {
            SourceMenuModel.popUpEntries(
                model,
                offline: field.offline,
                none: field.none
            )
        }
    }
}
