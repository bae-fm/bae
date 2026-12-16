import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// One source-backed field of the person editor.
struct MacSourceField<PopUp: View>: View {
    @CountsBody(MacSourceField.self)
    private var countsBody

    let field: PersonField
    let value: String
    let popUp: PopUp

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            Text(field.label)
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
            HStack(alignment: .top, spacing: ThemeSpace.group) {
                Text(verbatim: value)
                    .themeText(.detail, line: .body)
                    .foregroundStyle(Theme.textPrimary)
                    .padding(.top, ThemeSpace.compact)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .textSelection(.enabled)
                popUp
            }
        }
        .popUpMenusOpenUnder()
        .countsLayout(countsBody)
    }
}

/// The menu of a source field, from loading through the sources' answers.
struct MacSourceFieldMenu: View {
    @CountsBody(MacSourceFieldMenu.self)
    private var countsBody

    let field: PersonField
    let checked: BridgePersonSource?
    let model: SourceMenuModel?
    @Binding
    var isOpen: Bool

    var body: some View {
        MacPopUpButton(
            label: Text("Source"),
            selection: checked,
            select: { _ in },
            placeholder: checked?.name ?? String(localized: "Source"),
            isOpen: $isOpen,
            listsSources: true,
            options: {
                SourceMenuModel.popUpEntries(
                    model,
                    offline: field.offline,
                    none: field.none
                )
            }
        )
        .countsLayout(countsBody)
    }
}

/// Reads the source rows only while the field's menu is open.
struct MacSourceFieldContainer: View {
    @CountsBody(MacSourceFieldContainer.self)
    private var countsBody

    let field: PersonField
    let value: String
    let checked: BridgePersonSource?
    let request: BridgePersonEditTextRequest
    let displayedLanguage: String
    let menu: (BridgePersonSourceMenus) -> SourceMenuModel

    var body: some View {
        MacSourceField(
            field: field,
            value: value,
            popUp: SourceFieldMenuReader(
                field: field,
                checked: checked,
                request: request,
                displayedLanguage: displayedLanguage,
                menu: menu
            )
        )
        .countsLayout(countsBody)
    }
}

private struct SourceFieldMenuReader: View {
    @CountsBody(SourceFieldMenuReader.self)
    private var countsBody

    let field: PersonField
    let checked: BridgePersonSource?
    let request: BridgePersonEditTextRequest
    let displayedLanguage: String
    let menu: (BridgePersonSourceMenus) -> SourceMenuModel

    @Environment(PersonSources.self)
    private var sources
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var isOpen = false
    @State
    private var reader = AsyncSubscriptionReader<BridgePersonSourceMenus>()

    var body: some View {
        MacSourceFieldMenu(
            field: field,
            checked: checked,
            model: model,
            isOpen: $isOpen
        )
        .readTask(id: isOpen ? request : nil, reads: isOpen) {
            guard !Task.isCancelled else { return }
            reader.close()
            if isOpen {
                let (sources, request) = (sources, request)
                reader.open(
                    {
                        try await sources.menus(
                            request.personId,
                            request.language
                        )
                    },
                    onError: { [uiStore] in uiStore.showError($0) }
                )
            }
        }
        .onDisappear { reader.close() }
        .countsLayout(countsBody)
    }

    private var model: SourceMenuModel? {
        guard isOpen, let menus = reader.value,
            menus.language == displayedLanguage
        else { return nil }
        return menu(menus)
    }
}
