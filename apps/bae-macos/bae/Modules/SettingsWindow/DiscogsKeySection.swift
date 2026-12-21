import AppKit
import BaeKit
import BaeKitServices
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
    @Environment(ConfigStore.self)
    var configStore

    /// Whether Search Discogs is switched on; off, the field is greyed.
    let isEnabled: Bool

    /// The key being typed, seeded from the keyring and kept after a rejected
    /// save so a typo can be fixed.
    @State
    private var draft: String = ""
    /// The in-flight save or re-check.
    @State
    private var saveTask: Task<Void, Never>?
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
                isValidating: saveTask != nil,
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
                        // Core does nothing unless the stored key is unvalidated.
                        revalidate()
                    }
                    .onChange(of: draft) { wasRejected = false }
                    .onDisappear { saveTask?.cancel() }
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
        saveTask?.cancel()
        saveError = nil
        readError = nil
        wasRejected = false
        let token = draft
        let discogs = discogs
        saveTask = Task {
            defer { saveTask = nil }
            do {
                switch try await discogs.saveDiscogsToken(token) {
                case .rejected:
                    wasRejected = true
                case .unvalidated, .valid:
                    // The status reaches the row through the config event.
                    break
                }
            }
            catch is CancellationError {
                logger.debug("saveToken cancelled")
            }
            catch {
                saveError = DisplayError(error)?
                    .rewording { line in
                        String(
                            localized: "Could not save the Discogs key: \(line)"
                        )
                    }
            }
        }
    }

    private func revalidate() {
        saveTask?.cancel()
        let discogs = discogs
        saveTask = Task {
            defer { saveTask = nil }
            do {
                try await discogs.revalidateDiscogsToken()
            }
            catch is CancellationError {
                logger.debug("revalidate cancelled")
            }
            catch {
                saveError = DisplayError(error)?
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
                    advice: String(
                        localized:
                            "Discogs has not confirmed that it works yet."
                    ),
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

    @Environment(\.isEnabled)
    private var isEnabled

    var body: some View {
        KeyTextField(
            text: $text,
            focused: $focused,
            label: label,
            prompt: prompt
        )
        .modifier(FieldChrome(focused: focused, style: .boxed))
        .opacity(isEnabled ? 1 : ThemeOpacity.off)
        .countsLayout(countsBody)
    }
}

/// The Discogs key's field: plain text, which takes the keyboard as soon as
/// it is in a window while enabled, and again each time it is enabled. It
/// draws no edge of its own; the chrome around it does.
private struct KeyTextField: NSViewRepresentable {
    @Binding
    var text: String
    @Binding
    var focused: Bool
    let label: String
    let prompt: String

    func makeNSView(context: Context) -> FocusingTextField {
        let field = FocusingTextField()
        field.setAccessibilityLabel(label)
        field.isBezeled = false
        field.isBordered = false
        field.drawsBackground = false
        field.focusRingType = .none
        let font = ThemeText.body.nsFont
        field.font = font
        field.setBoxedPlaceholder(prompt, font: font)
        field.delegate = context.coordinator
        field.cell?.usesSingleLineMode = true
        field.cell?.wraps = false
        field.cell?.isScrollable = true
        field.stringValue = text
        field.focus = context.coordinator.focus
        let enabled = context.environment.isEnabled
        context.coordinator.wasEnabled = enabled
        field.isEnabled = enabled
        if enabled {
            context.coordinator.focus.request()
        }
        return field
    }

    func updateNSView(_ field: FocusingTextField, context: Context) {
        context.coordinator.text = $text
        context.coordinator.focused = $focused
        let enabled = context.environment.isEnabled
        // SwiftUI sets the control's `isEnabled` itself before this runs, so
        // the field cannot say whether the switch just turned it on.
        let turnedOn = enabled && !context.coordinator.wasEnabled
        context.coordinator.wasEnabled = enabled
        field.isEnabled = enabled
        if turnedOn {
            context.coordinator.focus.request()
        }
        if field.stringValue != text {
            field.stringValue = text
        }
    }

    func makeCoordinator() -> Coordinator {
        Coordinator(text: $text, focused: $focused)
    }

    @MainActor
    final class Coordinator: NSObject, NSTextFieldDelegate {
        var text: Binding<String>
        var focused: Binding<Bool>
        let focus = FieldFocus()
        /// Whether the last update left the field enabled.
        var wasEnabled = false

        init(text: Binding<String>, focused: Binding<Bool>) {
            self.text = text
            self.focused = focused
        }

        func controlTextDidBeginEditing(_: Notification) {
            focused.wrappedValue = true
        }

        func controlTextDidEndEditing(_: Notification) {
            focused.wrappedValue = false
        }

        func controlTextDidChange(_ notification: Notification) {
            guard let field = notification.object as? NSTextField else {
                return
            }
            text.wrappedValue = field.stringValue
        }
    }
}
