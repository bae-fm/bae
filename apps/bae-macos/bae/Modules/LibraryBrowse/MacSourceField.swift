import BaeKit
import BaeKitServices
import BaeKitStore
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
                    .selectableAsOneText(value)
                    // After `selectableAsOneText`, so the text VoiceOver reads
                    // takes the value's font and colour too.
                    .themeText(.detail, line: .body)
                    .foregroundStyle(Theme.textPrimary)
                    .padding(.top, ThemeSpace.compact)
                    .frame(maxWidth: .infinity, alignment: .leading)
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
    let answer: SourceMenuAnswer?
    /// Told that the menu opened (true) or closed (false).
    var onOpenChange: ((Bool) -> Void)?

    @Environment(\.openURL)
    private var openURL

    var body: some View {
        MacPopUpButton(
            label: Text("Source"),
            selection: checked,
            select: { _ in },
            placeholder: checked?.name ?? String(localized: "Source"),
            onOpenChange: onOpenChange,
            listsSources: true,
            options: {
                SourceMenuAnswer.popUpEntries(
                    answer,
                    offline: field.offline,
                    none: field.none,
                    open: { openURL($0) }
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
    let menu: (BridgeLinkedSourceMenus) -> SourceMenuModel

    var body: some View {
        MacSourceField(
            field: field,
            value: value,
            popUp: SourceFieldMenuReader(
                field: field,
                checked: checked,
                request: request,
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
    let menu: (BridgeLinkedSourceMenus) -> SourceMenuModel

    @Environment(PersonSources.self)
    private var sources
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount
    /// Whether the menu is open, which the body does not read: an open menu
    /// changes nothing that the pop-up shows.
    @State
    private var isOpen = false
    @State
    private var reader = AsyncSubscriptionReader<BridgePersonSourceMenus>()

    var body: some View {
        MacSourceFieldMenu(
            field: field,
            checked: checked,
            answer: reader.value.map { SourceMenuAnswer($0, field: menu) },
            onOpenChange: menuChanged
        )
        .readOnChange(of: request) {
            if isOpen { readSources() }
        }
        .onDisappear { reader.close() }
        .countsLayout(countsBody)
    }

    /// The menu opened or closed.
    private func menuChanged(_ open: Bool) {
        isOpen = open
        if open {
            readSources()
        }
        else {
            reader.close()
        }
    }

    /// Asks what each source gives for the request, in place of what the
    /// sources gave before.
    private func readSources() {
        reader.close()
        let (sources, request) = (sources, request)
        reader.open(
            counting: commandCount,
            { try await sources.menus(request.personId, request.language) },
            onError: { [uiStore] in uiStore.showError($0) }
        )
    }
}
