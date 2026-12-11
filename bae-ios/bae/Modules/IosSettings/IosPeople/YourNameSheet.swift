import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI
import os.log

private let logger = Logger.bae("YourNameSheet")

/// Your name: the person's name in a field with the keyboard up, which
/// everyone in the library sees. Save stays off while the name is blank, and
/// the sheet closes once core has the new name. A failure keeps the sheet and
/// the typed name, and says so in a quiet notice with Details for the cause.
struct YourNameSheet: View {
    @CountsBody(YourNameSheet.self)
    private var countsBody

    @State
    private var draft: String
    /// The save under way, which closing the sheet cancels.
    @State
    private var saving: Task<Void, Never>?
    @State
    private var failure: DisplayError?
    /// The cause of the failure, while its Details show.
    @State
    private var details: DisplayError?

    @Environment(Sync.self)
    private var sync
    @Environment(\.dismiss)
    private var dismiss
    @FocusState
    private var isFocused: Bool

    init(current: String) {
        _draft = State(initialValue: current)
    }

    #if DEBUG
    // periphery:ignore - called by baeShots
    /// The sheet holding `typed`, after a save of it failed with `failure`
    /// when it has one.
    init(typed: String, failure: DisplayError?) {
        _draft = State(initialValue: typed)
        _failure = State(initialValue: failure)
    }
    #endif

    var body: some View {
        IosSheet(
            Text("Your name"),
            end: .action(
                Text("Save"),
                off: saving != nil || enteredNameIsBlank(text: draft),
                run: save
            ),
            height: .ofContent(aboveKeyboard: true)
        ) {
            IosSection(note: Text("Everyone in the library sees this name.")) {
                IosList {
                    IosTextField(
                        text: $draft,
                        placeholder: Text(verbatim: ""),
                        label: Text("Name")
                    )
                    .focused($isFocused)
                }
            }
            if let failure {
                IosNotice(
                    Text("Could not save the name."),
                    tone: .danger,
                    look: .quiet,
                    secondary: IosNoticeButton(label: Text("Details")) {
                        details = failure
                    }
                )
                .padding(.horizontal, ThemeSpace.edge)
                .padding(.top, ThemeSpace.section)
            }
            // The board leaves a section's space at the sheet's foot.
            Color.clear.frame(height: ThemeSpace.section)
        }
        .failureAlert($details)
        .onAppear { isFocused = true }
        .onDisappear { saving?.cancel() }
        .countsLayout(countsBody)
    }

    private func save() {
        failure = nil
        let name = draft.trimmingCharacters(in: .whitespacesAndNewlines)
        saving = Task {
            defer { saving = nil }
            do {
                try await sync.renameProfile(name)
                dismiss()
            }
            catch {
                logger.error("Failed to rename the profile: \(String(reflecting: error))")
                // A save cancelled with its sheet shows nothing.
                failure = DisplayError(error)
            }
        }
    }
}
