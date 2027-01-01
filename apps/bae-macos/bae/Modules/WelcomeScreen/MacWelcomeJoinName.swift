import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import MacComponents
import SwiftUI

/// The step after an invite's code reads: it asks the joining person's name,
/// which their join request carries, then joins. Cancel returns to the first
/// screen. A name core refuses shows as the step's error. After a join that did
/// not reach the computer that keeps the library, Try again joins once more.
struct MacWelcomeJoinName: View {
    @CountsBody(MacWelcomeJoinName.self)
    private var countsBody

    /// The form, not a binding to its name: SwiftUI counts a binding that the
    /// screen makes as changed at each update of the window, and would run
    /// this body again.
    @Bindable
    var form: BootstrapCodeForm
    let libraryName: String
    let onCancel: () -> Void

    var body: some View {
        MacStep(String(localized: "You are invited to \(libraryName)")) {
            VStack(spacing: ThemeSpace.section) {
                FieldColumn {
                    MacTextField("Your name") {
                        BoxedField(
                            placeholder:
                                "Appears on your profile, ratings and playlists",
                            text: $form.joinName,
                            focusesWhenOn: true
                        )
                        .onFieldSubmit { form.join() }
                    }
                }
                .frame(width: 400)
                if form.error != nil {
                    MacWelcomeAttemptFailure(form: form, isCentered: true)
                        .frame(maxWidth: WelcomeLayout.columnWidth)
                }
                MacStepActions {
                    MacButton("Cancel", kind: .borderless, action: onCancel)
                        .neutral()
                        .keyboardShortcut(.cancelAction)
                    joinButton
                        .keyboardShortcut(.defaultAction)
                        .disabled(!form.canJoin)
                }
            }
        }
        .countsLayout(countsBody)
    }

    private var joinButton: some View {
        form.stoppedUnreached == nil
            ? MacButton("Join", kind: .primary, action: form.join)
            : MacButton("Try again", kind: .primary, action: form.join)
    }
}
