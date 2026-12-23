import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("RestoreFileSheet")

/// A source file that moved before it uploaded: put it back, then retry.
/// `heading` says which file and what happened to it; `detail` is the error
/// behind it, when one is kept. A retry runs on after the sheet closes.
struct RestoreFileSheet: View {
    @CountsBody(RestoreFileSheet.self)
    private var countsBody

    let heading: String
    let detail: String?
    /// Whether the state that presents the sheet still presents it.
    let isPresented: @MainActor () -> Bool
    let onDismiss: () -> Void

    @Environment(\.commandCount)
    private var commandCount
    @Environment(Sync.self)
    private var sync
    @Environment(UiStore.self)
    private var uiStore

    @State
    private var isRetrying = false
    @State
    private var error: DisplayError?
    @State
    private var presence = ScreenPresence()

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            Text(heading)
                .themeText(.heading)
            Text(
                "Put the file back where it was when it was imported, then retry."
            )
            .themeText(.body)
            .foregroundStyle(Theme.textSecondary)
            if let detail {
                Text(detail)
                    .themeText(.mono)
                    .textSelection(.enabled)
            }
            if let error {
                MacNotice(error: error)
            }
            MacSheetFooter {
                MacButton("Cancel", action: onDismiss)
                    .keyboardShortcut(.cancelAction)
                    .disabled(isRetrying)
                MacButton("Retry", kind: .primary) { retry() }
                    .keyboardShortcut(.defaultAction)
                    .disabled(isRetrying)
            }
        }
        .padding()
        .frame(width: 440)
        .tracksPresence(presence, while: isPresented)
        .countsLayout(countsBody)
    }

    private func retry() {
        error = nil
        isRetrying = true
        let (sync, presence, uiStore) = (sync, presence, uiStore)
        let onDismiss = onDismiss
        UnansweredCommand.task(counting: commandCount) {
            defer { isRetrying = false }
            do {
                try await sync.retryOutbox()
                if presence.isPresented {
                    onDismiss()
                }
            }
            catch {
                logger.error(
                    "upload retry failed: \(String(reflecting: error))"
                )
                guard let failure = DisplayError(error) else { return }
                presence.show(
                    failure,
                    orAlertIn: uiStore,
                    as: failure.rewording {
                        String(localized: "Could not retry the upload: \($0)")
                    }
                ) { self.error = $0 }
            }
        }
    }
}
