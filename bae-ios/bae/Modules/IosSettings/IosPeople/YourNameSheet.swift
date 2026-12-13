import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosSettings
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

    private let current: String
    @State
    private var failure: DisplayError?
    /// The cause of the failure, while its Details show.
    @State
    private var details: DisplayError?

    @Environment(Sync.self)
    private var sync

    init(current: String) {
        self.current = current
    }

    #if DEBUG
    // periphery:ignore - called by baeShots
    /// The sheet holding `typed`, after a save of it failed with `failure`
    /// when it has one.
    init(typed: String, failure: DisplayError?) {
        current = typed
        _failure = State(initialValue: failure)
    }
    #endif

    var body: some View {
        IosNameSheet(
            Text("Your name"),
            action: Text("Save"),
            current: current,
            placeholder: Text(verbatim: ""),
            label: Text("Name"),
            onSave: { name in
                failure = nil
                try await sync.renameProfile(name)
            },
            onFailure: { error in
                logger.error("Failed to rename the profile: \(String(reflecting: error))")
                failure = DisplayError(error)
            }
        ) {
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
        .countsLayout(countsBody)
    }
}
