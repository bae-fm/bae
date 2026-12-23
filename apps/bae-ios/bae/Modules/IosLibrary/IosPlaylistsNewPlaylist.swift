import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosPlaylistsNewPlaylist")

/// A playlist's name and who sees it, in a sheet titled `title` with Cancel
/// and Done: Name, then Who sees it, Only me or Everyone, with the choice's
/// note under it. Done stays off while core says the name is blank, and
/// Cancel and Done are off while `save` runs. New playlist stays open while
/// it saves. The sheet closes on success and shows why a save failed. The
/// save runs on after the sheet closes, and an alert then shows why it
/// failed.
struct IosPlaylistsNewPlaylist: View {
    @CountsBody(IosPlaylistsNewPlaylist.self)
    private var countsBody

    private let title: Text
    private let mode: Mode
    private let save: (_ name: String, _ sharing: BridgeSharing) async throws -> Void

    @Environment(\.dismiss)
    private var dismiss
    @Environment(\.commandCount)
    private var commandCount
    @Environment(SessionMessages.self)
    private var messages
    @State
    private var name: String
    @State
    private var sharing: BridgeSharing
    @State
    private var isSaving = false
    @State
    private var dismissal = IosSheetDismissal()
    @State
    private var failure: DisplayError?
    @FocusState
    private var nameFocused: Bool

    enum Mode {
        case create
        case edit
    }

    /// The choices of who sees a playlist, in the order the control shows
    /// them.
    private static let choices: [BridgeSharing] = [.private, .household]

    /// A sheet that starts on `name` and `sharing`: empty and Only me for a
    /// new playlist, the playlist's own for an edit.
    init(
        title: Text,
        name: String = "",
        sharing: BridgeSharing = .private,
        mode: Mode = .create,
        save: @escaping (_ name: String, _ sharing: BridgeSharing) async throws -> Void
    ) {
        self.title = title
        self.mode = mode
        self.save = save
        _name = State(initialValue: name)
        _sharing = State(initialValue: sharing)
    }

    /// The sheet's height, as the board draws it.
    private static var height: CGFloat { 420 }

    var body: some View {
        IosSheet(
            title,
            end: .action(
                Text("Done"),
                off: enteredNameIsBlank(text: name) || isSaving,
                run: done
            ),
            cancelOff: isSaving,
            height: IosSheetHeight(points: Self.height, orLarge: true)
        ) {
            ScrollView {
                VStack(spacing: 0) {
                    IosSection {
                        IosList {
                            IosTextField(
                                text: $name,
                                placeholder: Text(verbatim: ""),
                                title: Text("Name")
                            )
                            .focused($nameFocused)
                        }
                    }
                    IosSection(Text("Who sees it"), note: Text(verbatim: sharing.note)) {
                        IosSegmentedControl(
                            Text("Who sees it"),
                            options: Self.choices,
                            selection: sharing,
                            onSelect: { sharing = $0 },
                            wide: true
                        ) { Text(verbatim: $0.label) }
                    }
                    if let failure {
                        IosNotice(Text(verbatim: failure.line), tone: .danger, look: .quiet)
                            .padding(.horizontal, ThemeSpace.edge)
                    }
                }
            }
            .disabled(locksDismissal)
        }
        .interactiveDismissDisabled(locksDismissal)
        .tracksDismissal(dismissal)
        .countsLayout(countsBody)
    }

    private var locksDismissal: Bool {
        guard case .create = mode else { return false }
        return isSaving
    }

    private func done() {
        guard !isSaving else { return }
        let draftName = name
        let draftSharing = sharing
        let focus = $nameFocused
        let hadFocus = focus.wrappedValue
        focus.wrappedValue = false
        failure = nil
        isSaving = true
        let messages = messages
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await save(draftName, draftSharing)
                if !(await dismissal.waitForOutcome()) { dismiss() }
            }
            catch {
                logger.error("save playlist failed: \(String(reflecting: error))")
                guard let failed = DisplayError(error) else {
                    isSaving = false
                    return
                }
                await dismissal.show(
                    failed,
                    orAlertIn: messages,
                    as: failed.rewording {
                        String(localized: "Could not save the playlist: \($0)")
                    }
                ) {
                    failure = failed
                    isSaving = false
                    if hadFocus { focus.wrappedValue = true }
                }
            }
        }
    }
}

struct IosPlaylistsEdit: View {
    @CountsBody(IosPlaylistsEdit.self)
    private var countsBody

    let name: String
    let sharing: BridgeSharing
    let save: (_ name: String, _ sharing: BridgeSharing) async throws -> Void

    var body: some View {
        IosPlaylistsNewPlaylist(
            title: Text("Edit playlist"),
            name: name,
            sharing: sharing,
            mode: .edit,
            save: save
        )
        .countsLayout(countsBody)
    }
}
