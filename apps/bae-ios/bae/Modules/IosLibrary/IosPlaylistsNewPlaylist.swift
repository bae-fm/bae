import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI
import os.log

private let logger = Logger.bae("IosPlaylistsNewPlaylist")

/// A playlist's name and who sees it, in a sheet titled `title` with Cancel
/// and Done: Name, then Who sees it, Only me or Everyone, with the choice's
/// note under it. Done stays off while core says the name is blank and
/// while `save` runs. New playlist stays open while it saves. The sheet
/// closes on success and shows why a save failed.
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
    @State
    private var name: String
    @State
    private var sharing: BridgeSharing
    @State
    private var saving: Task<Void, Never>?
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
                off: enteredNameIsBlank(text: name) || saving != nil,
                run: done
            ),
            onCancel: {
                cancelSave()
                dismiss()
            },
            cancelOff: locksDismissal,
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
        .onDisappear(perform: cancelSave)
        .countsLayout(countsBody)
    }

    private var locksDismissal: Bool {
        guard case .create = mode else { return false }
        return saving != nil
    }

    private func done() {
        guard saving == nil else { return }
        let draftName = name
        let draftSharing = sharing
        let focus = $nameFocused
        let hadFocus = focus.wrappedValue
        focus.wrappedValue = false
        failure = nil
        saving = UnansweredCommand.task(counting: commandCount) {
            do {
                try await save(draftName, draftSharing)
                guard !Task.isCancelled else { return }
                dismiss()
            }
            catch {
                logger.error("save playlist failed: \(String(reflecting: error))")
                guard !Task.isCancelled else { return }
                failure = DisplayError(error)
                saving = nil
                if hadFocus { focus.wrappedValue = true }
            }
        }
    }

    private func cancelSave() {
        saving?.cancel()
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
