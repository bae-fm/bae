import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FormFields
import MacComponents
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("MacSettingsYourName")

/// Renames this device's person's profile, which everyone in the library
/// sees. A failure stays in the sheet with the name as typed.
struct MacSettingsYourName: View {
    @CountsBody(MacSettingsYourName.self)
    private var countsBody

    let currentName: String
    /// Whether the state that presents the sheet still presents it.
    let isPresented: @MainActor () -> Bool
    let onDismiss: () -> Void

    @Environment(Sync.self)
    private var sync
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var name: String
    @State
    private var isSaving = false
    @State
    private var error: DisplayError?
    @State
    private var presence = ScreenPresence()

    init(
        name: String,
        isPresented: @escaping @MainActor () -> Bool,
        onDismiss: @escaping () -> Void
    ) {
        self.currentName = name
        self.isPresented = isPresented
        self.onDismiss = onDismiss
        _name = State(initialValue: name)
    }

    private var trimmed: String {
        name.trimmingCharacters(in: .whitespaces)
    }

    var body: some View {
        MacSheet(verbatim: currentName, width: 420) {
            FieldColumn {
                MacTextField(
                    "Name",
                    note: "Everyone in the library sees this name.",
                    off: isSaving
                ) {
                    BoxedField(text: $name)
                }
            }
            if let error {
                MacNotice(
                    title: String(localized: "Save failed"),
                    advice: String(localized: "Try saving again."),
                    error: error,
                    look: .quiet
                )
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel", action: onDismiss)
                    .keyboardShortcut(.cancelAction)
                    .disabled(isSaving)
                MacButton("Save", kind: .primary, action: save)
                    .keyboardShortcut(.defaultAction)
                    .disabled(isSaving || trimmed.isEmpty)
            }
        }
        .tracksPresence(presence, while: isPresented)
        .countsLayout(countsBody)
    }

    private func save() {
        error = nil
        isSaving = true
        let name = trimmed
        let (sync, presence, uiStore) = (sync, presence, uiStore)
        let onDismiss = onDismiss
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await sync.renameProfile(name)
                // The sheet closes as it stands, with its controls still off.
                if presence.isPresented {
                    onDismiss()
                }
            }
            catch {
                isSaving = false
                logger.error(
                    "profile rename failed: \(String(reflecting: error))"
                )
                guard let failure = DisplayError(error) else { return }
                presence.show(
                    failure,
                    orAlertIn: uiStore,
                    title: String(localized: "Save failed")
                ) { self.error = $0 }
            }
        }
    }
}
