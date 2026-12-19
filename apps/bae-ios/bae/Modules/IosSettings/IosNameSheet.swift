import BaeKit
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosNameSheet")

/// A name field with the keyboard up. The action stays off while the name is
/// blank or a write is running. The sheet closes when the write succeeds.
public struct IosNameSheet<Failure: View>: View {
    @CountsBody(IosNameSheet.self)
    private var countsBody

    private let title: Text
    private let action: Text
    private let placeholder: Text
    private let label: Text?
    private let onSave: @MainActor (String) async throws -> Void
    private let onFailure: @MainActor (DisplayError) -> Void
    private let notice: Failure

    @State
    private var draft: String
    @State
    private var isSaving = false
    @State
    private var dismissal = IosNameSheetDismissal()
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss
    #if DEBUG
    @Environment(\.windowPendingWork)
    private var pendingWork
    #endif
    @FocusState
    private var isFocused: Bool

    public init(
        _ title: Text,
        action: Text,
        current: String,
        placeholder: Text,
        label: Text? = nil,
        onSave: @escaping @MainActor (String) async throws -> Void,
        onFailure: @escaping @MainActor (DisplayError) -> Void,
        @ViewBuilder notice: () -> Failure
    ) {
        self.title = title
        self.action = action
        self.placeholder = placeholder
        self.label = label
        self.onSave = onSave
        self.onFailure = onFailure
        self.notice = notice()
        _draft = State(initialValue: current)
    }

    public var body: some View {
        IosSheet(
            title,
            end: .action(action, off: isSaving || enteredNameIsBlank(text: draft), run: save),
            onCancel: close
        ) {
            // Large text can push the failure notice under the keyboard.
            ScrollView {
                VStack(spacing: 0) {
                    IosSection(note: Text("Everyone in the library sees this name.")) {
                        IosList {
                            IosTextField(text: $draft, placeholder: placeholder, label: label)
                                .focused($isFocused)
                        }
                    }
                    notice
                }
            }
        }
        .background { IosNameSheetDismissal.Anchor(dismissal: dismissal).allowsHitTesting(false) }
        .onAppear { isFocused = true }
        .onDisappear { dismissal.finished(closed: true) }
        .countsLayout(countsBody)
    }

    private func close() {
        dismissal.begin()
        dismiss()
    }

    private func save() {
        guard !isSaving else { return }
        let name = draft.trimmingCharacters(in: .whitespacesAndNewlines)
        isSaving = true
        #if DEBUG
        let completion = pendingWork?.begin(.unfinishedAction)
        #endif
        // Keep the result of the submitted write even if the sheet closes.
        Task {
            #if DEBUG
            defer { withExtendedLifetime(completion) {} }
            #endif
            defer { isSaving = false }
            do {
                try await onSave(name)
                if !(await dismissal.waitForOutcome()) { close() }
            }
            catch {
                guard let failure = DisplayError(error) else { return }
                logger.error("Failed to save the name: \(String(reflecting: error))")
                if await dismissal.waitForOutcome() {
                    messages.show(failure)
                }
                else {
                    onFailure(failure)
                }
            }
        }
    }
}
