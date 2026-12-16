import BaeKit
import BaeKitViews
import IosComponents
import SwiftUI
import os.log

private let logger = Logger.bae("PlaylistSheet")

/// A playlist's name and who sees it, in a sheet titled `title` with Cancel
/// and Done: Name, then Who sees it, Only me or Everyone, with the choice's
/// note under it. Done stays off while core says the name is blank and
/// while `save` runs; it closes the sheet once `save` returns, and a failure
/// keeps the sheet open with why. New playlist and Edit playlist share it.
struct PlaylistSheet: View {
    @CountsBody(PlaylistSheet.self)
    private var countsBody

    private let title: Text
    private let mode: Mode
    private let save: (_ name: String, _ sharing: BridgeSharing) async throws -> Void

    @Environment(\.dismiss)
    private var dismiss
    @State
    private var name: String
    @State
    private var sharing: BridgeSharing
    @State
    private var saving = false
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
            end: .action(Text("Done"), off: enteredNameIsBlank(text: name) || saving, run: done),
            height: IosSheetHeight(points: Self.height, orLarge: true)
        ) {
            ScrollView {
                VStack(spacing: 0) {
                    IosSection {
                        IosList {
                            nameField
                        }
                    }
                    IosSection(Text("Who sees it"), note: Text(verbatim: sharing.note)) {
                        IosSegmentedControl(
                            Text("Who sees it"),
                            options: Self.choices,
                            selection: $sharing,
                            wide: true
                        ) { Text(verbatim: $0.label) }
                    }
                    if let failure {
                        IosNotice(Text(verbatim: failure.line), tone: .danger, look: .quiet)
                            .padding(.horizontal, ThemeSpace.edge)
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var nameField: some View {
        let field = IosTextField(text: $name, placeholder: Text(verbatim: ""), title: Text("Name"))
        if mode == .edit {
            field.focused($nameFocused)
        }
        else {
            field
        }
    }

    private func done() {
        guard !saving else { return }
        let restoreFocus = mode == .edit && nameFocused
        if restoreFocus { nameFocused = false }
        saving = true
        failure = nil
        Task {
            do {
                try await save(name, sharing)
                dismiss()
            }
            catch {
                logger.error("save playlist failed: \(String(reflecting: error))")
                failure = DisplayError(error)
                saving = false
                if restoreFocus { nameFocused = true }
            }
        }
    }
}
