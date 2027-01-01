import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// The step after an invite's code reads: it asks the joining person's name,
/// which their join request carries, then joins; Join is off while the name
/// is blank. Back returns to the welcome. A name core refuses shows as the
/// step's error, and so does a computer that keeps the library and did not
/// answer.
struct IosWelcomeJoinName: View {
    @CountsBody(IosWelcomeJoinName.self)
    private var countsBody

    let libraryName: String
    @Binding
    var name: String
    let error: DisplayError?
    /// Why the last Join did not reach the computer that keeps the library.
    var unreached: ComputerUnreached?
    let canJoin: Bool
    let onJoin: () -> Void
    let onBack: () -> Void

    @FocusState
    private var focused: Bool

    var body: some View {
        IosScreen(Text("Join library"), back: Text("Back")) {
            IosStep(String(localized: "You are invited to \(libraryName)"), top: true) {
                IosSection(Text("Your name"), flush: true) {
                    IosList {
                        IosTextField(
                            text: $name,
                            placeholder: Text("Appears on your profile, ratings and playlists"),
                            label: Text("Your name")
                        )
                        .focused($focused)
                        .onSubmit { if canJoin { onJoin() } }
                    }
                }
                if let unreached {
                    IosWelcomeUnreachedNotice(unreached: unreached)
                }
                else if let error {
                    IosNotice(Text(verbatim: error.line), tone: .danger, look: .quiet)
                }
                IosButton(Text("Join"), large: true, off: !canJoin, action: onJoin)
            }
        }
        .iosBack(onBack)
        .onAppear { focused = true }
        .countsLayout(countsBody)
    }
}
