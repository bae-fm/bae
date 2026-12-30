import AppKit
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FormFields
import MacComponents
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("DiscogsKey")

/// The Discogs key under the Search Discogs switch in Import settings: the
/// field that takes it, and what Discogs said of the key saved.
struct DiscogsKeySection: View {
    @CountsBody(DiscogsKeySection.self)
    private var countsBody

    @Environment(Discogs.self)
    var discogs
    @Environment(\.commandCount)
    private var commandCount
    @Environment(ConfigStore.self)
    var configStore
    @Environment(UiStore.self)
    private var uiStore

    /// Whether Search Discogs is switched on; off, the field is greyed.
    let isEnabled: Bool

    /// The key being typed, seeded from the keyring and kept after a rejected
    /// save so a typo can be fixed.
    @State
    private var draft: String = ""
    /// How many saves and re-checks of the key run. Nothing cancels a save:
    /// closing the pane leaves it running.
    @State
    private var runs = 0
    /// The re-check of the stored key, which closing the pane ends.
    @State
    private var recheck = CancellableTaskSlot()
    /// How many re-checks have started, so that a re-check knows that a newer
    /// one replaced it.
    @State
    private var rechecks = 0
    @State
    private var presence = ScreenPresence()
    /// Whether Discogs turned down the key last saved. A rejected key is not
    /// stored, so core's status does not say so.
    @State
    private var wasRejected = false
    /// The last save or re-check error.
    @State
    private var saveError: DisplayError?
    /// Set when the stored key can't be read back for display.
    @State
    private var readError: DisplayError?

    var body: some View {
        Group {
            let content = DiscogsSettingsContent(
                draft: $draft,
                status: configStore.config.discogsTokenStatus,
                isEnabled: isEnabled,
                isValidating: runs > 0,
                wasRejected: wasRejected,
                saveError: saveError,
                readError: readError,
                onSave: { saveToken() },
                onRecheck: { revalidate() },
            )
            // The lifecycle hangs on the content: a settings box holds the section
            // as rows, and a section with nothing to show has no row to hang it on.
            if !content.isBlank {
                content
                    .readTask {
                        await seedDraftFromStoredKey()
                        // The pane closed while the key was read.
                        guard !Task.isCancelled else { return }
                        // Core does nothing unless the stored key is unvalidated.
                        revalidate()
                    }
                    .onChange(of: draft) { wasRejected = false }
                    .onDisappear { recheck.cancel() }
                    .tracksPresence(presence)
            }
        }
        .countsLayout(countsBody)
    }

    /// Fills the draft with the stored key when one is configured.
    private func seedDraftFromStoredKey() async {
        guard configStore.config.discogsTokenStatus != .notConfigured else {
            return
        }
        do {
            if let stored = try await discogs.getDiscogsToken() {
                draft = stored
            }
            else {
                logger.warning(
                    "Discogs status says a key is configured but the keyring returned none"
                )
            }
        }
        catch {
            // A nil line means a cancellation, which shows nothing.
            readError = DisplayError(error)?
                .rewording { line in
                    String(
                        localized:
                            "Could not read the stored Discogs key: \(line)"
                    )
                }
        }
    }

    private func saveToken() {
        saveError = nil
        readError = nil
        wasRejected = false
        let token = draft
        let discogs = discogs
        let (presence, uiStore) = (presence, uiStore)
        runs += 1
        UnansweredCommand.task(counting: commandCount) {
            defer { runs -= 1 }
            do {
                switch try await discogs.saveDiscogsToken(token) {
                case .rejected:
                    let line = String(localized: "Invalid key")
                    presence.show(
                        DisplayError(
                            line: String(
                                localized:
                                    "Could not save the Discogs key: \(line)"
                            )
                        ),
                        orAlertIn: uiStore
                    ) { _ in wasRejected = true }
                case .unvalidated, .valid:
                    // The status reaches the row through the config event.
                    break
                }
            }
            catch is CancellationError {
                logger.debug("saveToken cancelled")
            }
            catch {
                guard
                    let failure = logger.failure(
                        "Saving the key failed",
                        error
                    )?
                    .rewording({ line in
                        String(
                            localized:
                                "Could not save the Discogs key: \(line)"
                        )
                    })
                else { return }
                presence.show(failure, orAlertIn: uiStore) { saveError = $0 }
            }
        }
    }

    private func revalidate() {
        let discogs = discogs
        runs += 1
        rechecks += 1
        let number = rechecks
        recheck.replace(counting: commandCount) {
            defer { runs -= 1 }
            do {
                try await discogs.revalidateDiscogsToken()
            }
            catch is CancellationError {
                logger.debug("revalidate cancelled")
            }
            catch {
                let failure = logger.failure(
                    "Re-checking the key failed",
                    error
                )
                // A newer re-check says how it ends.
                guard number == rechecks else { return }
                saveError = failure?
                    .rewording { line in
                        String(
                            localized:
                                "Could not re-check the Discogs key: \(line)"
                        )
                    }
            }
        }
    }
}

// MARK: - DiscogsSettingsContent (pure leaf)

/// The key's rows under the Discogs switch: the field and Save, or what Discogs
/// said of the saved key, the check with Discogs while it runs, and any error
/// from the last action.
struct DiscogsSettingsContent: View {
    @CountsBody(DiscogsSettingsContent.self)
    private var countsBody

    @Binding
    var draft: String
    let status: BridgeDiscogsTokenStatus
    /// Whether Search Discogs is switched on.
    let isEnabled: Bool
    let isValidating: Bool
    /// Whether Discogs turned down the key just saved, which core did not store.
    let wasRejected: Bool
    let saveError: DisplayError?
    let readError: DisplayError?
    let onSave: () -> Void
    let onRecheck: () -> Void

    /// Nothing to show: a working key, which the switch's row says, with no
    /// check running and nothing gone wrong.
    var isBlank: Bool {
        isEnabled && status == .valid && !isValidating && !wasRejected
            && saveError == nil && readError == nil
    }

    private var takesKey: Bool {
        !isEnabled || status == .notConfigured || status == .rejected
    }

    private var isInvalid: Bool {
        isEnabled && (status == .rejected || wasRejected)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            if takesKey {
                keyInput
            }
            if isInvalid {
                MacNotice(
                    title: String(localized: "Invalid key"),
                    advice: nil,
                    error: nil
                )
            }
            if isEnabled, status == .unvalidated {
                MacNotice(
                    title: String(localized: "Key not checked"),
                    advice: String(localized: "Your key is saved."),
                    error: nil,
                    tone: .warning,
                    action: ErrorAction(
                        "Check now",
                        isDisabled: isValidating,
                        perform: onRecheck
                    )
                )
            }
            if isValidating {
                MacSpinner(
                    Text(
                        "Checking the key with Discogs…",
                        comment:
                            "Import settings, Discogs key: while bae asks Discogs whether the key works, after a save or a re-check."
                    ),
                    size: 12
                )
            }
            if let saveError {
                MacNotice(error: saveError)
            }
            if let readError {
                MacNotice(error: readError)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }

    /// Key field and Save. The field takes the keyboard as it shows, and as
    /// the switch turns it on.
    private var keyInput: some View {
        MacFieldRow(withoutLabel: {
            KeyField(
                text: $draft,
                label: String(localized: "API key"),
                prompt: String(localized: "Your free Discogs key")
            )
            MacButton("Save", kind: .fieldAction, action: onSave)
                .disabled(draft.isEmpty || isValidating)
        })
        .disabled(!isEnabled)
    }
}

/// The key's field in the chrome every boxed field has.
private struct KeyField: View {
    @CountsBody(KeyField.self)
    private var countsBody

    @Binding
    var text: String
    let label: String
    let prompt: String

    @State
    private var focused = false
    @State
    private var focus = FieldFocus()

    @Environment(\.isEnabled)
    private var isEnabled

    var body: some View {
        KeyTextField(
            text: $text,
            focused: $focused,
            focus: focus,
            label: label,
            prompt: prompt
        )
        .takesKeyboardWhenOn(focus)
        .modifier(FieldChrome(focused: focused, style: .boxed))
        .opacity(isEnabled ? 1 : ThemeOpacity.off)
        .onTurnedOff { focused = false }
        .countsLayout(countsBody)
    }
}

/// The Discogs key's field: plain text, which serves the requests of `focus`
/// for the keyboard. It draws no edge of its own; the chrome around it does.
private struct KeyTextField: NSViewRepresentable {
    @Binding
    var text: String
    @Binding
    var focused: Bool
    let focus: FieldFocus
    let label: String
    let prompt: String
    @Environment(BugReports.self)
    var bugReports: BugReports?
    @Environment(UiStore.self)
    var uiStore: UiStore?

    func makeNSView(context: Context) -> UndimmedTextField {
        let field = UndimmedTextField()
        field.useAsBoxedEditor(
            cell: EditedInsetTextFieldCell(
                accent: context.environment.accentChoice,
                bugs: EditBugs(
                    reportingTo: bugReports,
                    onBug: { [uiStore] in uiStore?.showError($0) }
                )
            )
        )
        // A key too long for the field is cut off at its edge, with no "…".
        field.lineBreakMode = .byClipping
        field.setAccessibilityLabel(label)
        let font = ThemeText.body.nsFont
        field.font = font
        field.textColor = NSColor(Theme.textPrimary)
        field.startText(in: context.environment.layoutDirection)
        field.setBoxedPlaceholder(prompt, font: font)
        field.delegate = context.coordinator
        // The box rings as the field takes the keyboard, before any typing.
        field.onEditingChange = { [coordinator = context.coordinator] editing in
            coordinator.focused.wrappedValue = editing
        }
        field.cell?.usesSingleLineMode = true
        field.stringValue = text
        field.focus = focus
        field.setTakesInput(context.environment.isEnabled)
        return field
    }

    func updateNSView(_ field: UndimmedTextField, context: Context) {
        context.coordinator.text = $text
        context.coordinator.focused = $focused
        guard let cell = field.cell as? EditedInsetTextFieldCell else {
            preconditionFailure("makeNSView installs an edited inset cell")
        }
        cell.accent = context.environment.accentChoice
        if field.stringValue != text {
            field.stringValue = text
        }
        field.setTakesInput(context.environment.isEnabled)
    }

    func makeCoordinator() -> Coordinator {
        Coordinator(text: $text, focused: $focused)
    }

    @MainActor
    final class Coordinator: NSObject, NSTextFieldDelegate {
        var text: Binding<String>
        var focused: Binding<Bool>

        init(text: Binding<String>, focused: Binding<Bool>) {
            self.text = text
            self.focused = focused
        }

        func controlTextDidChange(_ notification: Notification) {
            guard let field = notification.object as? NSTextField else {
                return
            }
            text.wrappedValue = field.stringValue
        }
    }
}
