import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

struct MacSettingsSubsonic: View {
    @CountsBody(MacSettingsSubsonic.self)
    private var countsBody

    @Environment(SubsonicServer.self)
    private var subsonic
    @Environment(SubsonicStore.self)
    private var store
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.copyText)
    private var copyText

    @State
    private var names = NetworkNames.current()

    var body: some View {
        SubsonicSettingsContent(
            subsonic: subsonic,
            view: store.view,
            config: configStore.config.subsonic,
            names: names,
            copy: { copyText($0) },
            showError: { uiStore.showError($0) }
        )
        .task(id: store.view.networks) {
            names = NetworkNames.current()
        }
        .countsLayout(countsBody)
    }
}

// MARK: - SubsonicSettingsContent

/// The Subsonic pane: the switch is what the person wants, the line under it
/// is what the server is doing, and why it is not running is shown where it
/// is fixed. Every field saves on Return or on leaving it, and the port and the
/// username also after a pause in typing.
struct SubsonicSettingsContent: View {
    @CountsBody(SubsonicSettingsContent.self)
    private var countsBody

    let subsonic: SubsonicServer
    /// What the server is doing, the networks to choose from and whether a
    /// password is saved.
    let view: BridgeSubsonicView
    /// What the person set.
    let config: BridgeSubsonicConfig
    let names: NetworkNames
    let copy: @MainActor (String) -> Void
    let showError: @MainActor (any Error) -> Void

    @Environment(\.commandCount)
    private var commandCount

    /// Bumped when a password is saved, which empties the field it was typed
    /// in.
    @State
    private var passwordSaves = 0

    /// How far a list of addresses is indented.
    private static let bulletIndent: CGFloat = 16

    /// The username and password fields' width.
    private static let credentialFieldWidth: CGFloat = 180

    var body: some View {
        SettingsPane(.subsonic) {
            form
        }
        .countsLayout(countsBody)
    }

    private var form: some View {
        Form {
            MacSection {
                SettingToggleRow(
                    title: "Subsonic server",
                    note: serverNote,
                    isOn: config.enabled,
                    set: { enabled in
                        perform { try await subsonic.setEnabled(enabled) }
                    }
                )
                if let detail = failureDetail {
                    MacNested {
                        MacNotice(
                            title: String(
                                localized: "Subsonic server could not start"
                            ),
                            advice: nil,
                            error: DisplayError(
                                line: String(
                                    localized:
                                        "Subsonic server could not start"
                                ),
                                detail: detail
                            )
                        )
                    }
                }
                networkRow
                portRow
            }
            MacSection {
                usernameRow
                passwordRow
            } header: {
                Text("Sign-in")
            } footer: {
                Text(
                    "Subsonic apps sign in with this username and password. The password is kept in this Mac’s keychain."
                )
            }
        }
        .formStyle(.settings)
    }

    // MARK: Rows

    private var portRow: some View {
        SubsonicFieldRow(title: "Port") {
            if let problem = portProblem {
                DangerNote(problem)
            }
        } control: {
            SubsonicField(
                setting: .port(String(config.port)),
                invalid: portProblem != nil,
                onCommit: { text in
                    await save { try await subsonic.setPort(UInt32(text) ?? 0) }
                }
            )
        }
    }

    private var usernameRow: some View {
        SubsonicFieldRow(title: "Username") {
            if causes.contains(.missingUsername) {
                DangerNote("Required to start the server")
            }
        } control: {
            SubsonicField(
                setting: .username(config.username),
                invalid: causes.contains(.missingUsername),
                onCommit: { text in
                    await save { try await subsonic.setUsername(text) }
                }
            )
            .frame(width: Self.credentialFieldWidth)
            .accessibilityLabel(Text("Username"))
        }
    }

    private var passwordRow: some View {
        SubsonicFieldRow(title: "Password") {
            if causes.contains(.missingPassword) {
                DangerNote("Required to start the server")
            }
        } control: {
            SubsonicField(
                setting: .password(saved: view.passwordSaved),
                invalid: causes.contains(.missingPassword),
                onCommit: { text in
                    await save {
                        try await subsonic.setPassword(text)
                        passwordSaves += 1
                    }
                }
            )
            .id(passwordSaves)
            .frame(width: Self.credentialFieldWidth)
            .accessibilityLabel(Text("Password"))
        }
    }

    /// Where apps connect while the server runs: one address after the words,
    /// or a bullet for each of several, each with its network's name.
    @ViewBuilder
    private var connectNote: some View {
        if case .running(let addresses) = view.status {
            if addresses.count == 1, let address = addresses.first {
                HStack(spacing: ThemeSpace.inline) {
                    Text("Apps connect at")
                    HoverCopyText(text: address.url, copy: copy)
                }
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
            }
            else if !addresses.isEmpty {
                VStack(alignment: .leading, spacing: 0) {
                    Text("Apps connect at:")
                    // A list under the words: the bullets hang in the 16
                    // points the addresses are indented by.
                    VStack(alignment: .leading, spacing: 0) {
                        ForEach(addresses, id: \.url) { address in
                            HStack(
                                alignment: .firstTextBaseline,
                                spacing: ThemeSpace.inline
                            ) {
                                Text(verbatim: "•")
                                    .frame(
                                        width: Self.bulletIndent
                                            - ThemeSpace.inline,
                                        alignment: .trailing
                                    )
                                    .accessibilityHidden(true)
                                HoverCopyText(
                                    text: address.url,
                                    after: address.interface.map {
                                        "(\(names.name(of: $0)))"
                                    },
                                    copy: copy
                                )
                            }
                        }
                    }
                    .padding(.top, 2)
                }
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
            }
        }
    }

    // MARK: What the server says

    private var causes: [BridgeSubsonicNotRunning] {
        if case .notRunning(let causes, _) = view.status {
            causes
        }
        else {
            []
        }
    }

    /// The line under the switch.
    private var serverNote: LocalizedStringKey {
        switch view.status {
        case .off:
            return "Stream your library using a Subsonic app"
        case .running:
            return "Running"
        case .notRunning:
            for case .networkGone(let interface) in causes {
                let name = names.name(of: interface)
                return "Not running: \(name) is not connected"
            }
            return "Not running"
        }
    }

    /// What the system said, when the server could not start for a reason
    /// that is not for a field or the network to show.
    private var failureDetail: String? {
        for case .failed(let detail) in causes { return detail }
        return nil
    }

    private var portProblem: LocalizedStringKey? {
        if causes.contains(.portTaken) {
            return "Another app is using this port"
        }
        if causes.contains(.portOutOfRange) {
            return "Use a number from 1 to 65535"
        }
        return nil
    }

    // MARK: Saving

    private func perform(_ save: @escaping @Sendable () async throws -> Void) {
        UnansweredCommand.task(counting: commandCount) {
            await self.save(save)
        }
    }

    private func save(_ save: () async throws -> Void) async -> CommitAnswer {
        await UnansweredCommand.run(counting: commandCount) {
            do {
                try await save()
                return .stored
            }
            catch {
                showError(error)
                return .notStored
            }
        }
    }
}

/// The Available on row and the choice it makes.
extension SubsonicSettingsContent {
    private var networkRow: some View {
        SubsonicFieldRow(title: "Available on") {
            connectNote
        } control: {
            MacPopUpButton(
                "Available on",
                selection: config.network,
                select: { network in
                    perform { try await subsonic.setNetwork(network) }
                }
            ) {
                networkOptions
            }
            .fixedSize()
        }
    }

    // MARK: The network

    /// What the Available on menu lists.
    @MacPopUpBuilder<BridgeSubsonicNetwork>
    var networkOptions: [MacPopUpEntry<BridgeSubsonicNetwork>] {
        MacPopUpOption(
            "This Mac only",
            value: BridgeSubsonicNetwork.thisMachine
        )
        if !view.networks.isEmpty {
            MacMenuItem.divider
            for network in view.networks {
                let name = names.name(of: network.interface)
                MacPopUpOption(
                    verbatim: networkTitle(network, name: name),
                    value: BridgeSubsonicNetwork.interface(
                        interface: network.interface
                    ),
                    closedTitle: name
                )
            }
        }
        MacMenuItem.divider
        MacPopUpOption("Every network", value: BridgeSubsonicNetwork.every)
    }

    private func networkTitle(_ network: BridgeNetworkChoice, name: String)
        -> String
    {
        guard let address = network.address else {
            return String(localized: "\(name) · not connected")
        }
        return FactList.joined([name, address])
    }
}

/// One of the Subsonic server's settings as a field. Two are equal when they
/// show the same, so a run of the pane that changes something else runs no
/// body here. `onCommit` follows from the setting, so it stays out of the
/// comparison, which SwiftUI cannot make of it.
private struct SubsonicField: View, @MainActor Equatable {
    /// Which setting the field takes, and what it shows of it.
    enum Setting: Equatable {
        case port(String)
        case username(String)
        /// The password is never read back, so the field shows only whether
        /// one is saved.
        case password(saved: Bool)
    }

    @CountsBody(SubsonicField.self)
    private var countsBody

    let setting: Setting
    /// The field's edge turns red.
    let invalid: Bool
    let onCommit: @MainActor (String) async -> CommitAnswer

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.setting == rhs.setting && lhs.invalid == rhs.invalid
    }

    var body: some View {
        // The body is one view that counts its own work.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        switch setting {
        case .port(let value):
            MacPortField(value: value, invalid: invalid, onCommit: onCommit)
        case .username(let value):
            CommittedTextField(
                placeholder: "",
                value: value,
                fillsWidth: true,
                invalid: invalid,
                onCommit: onCommit
            )
        case .password(let saved):
            CommittedTextField(
                // The dots stand for a saved password; with none saved the
                // field is blank.
                placeholder: saved ? "••••••••" : "",
                value: "",
                fillsWidth: true,
                placeholderRole: saved ? .emptyMark : .hint,
                invalid: invalid,
                kind: .secret,
                savesOnlyWhenFinished: true,
                onCommit: onCommit
            )
        }
    }
}

/// A settings row with a second line under its title, and a control at the
/// trailing edge.
struct SubsonicFieldRow<Second: View, Control: View>: View {
    @CountsBody(SubsonicFieldRow.self)
    private var countsBody

    let title: LocalizedStringKey
    @ViewBuilder
    let second: Second
    @ViewBuilder
    let control: Control

    var body: some View {
        HStack(alignment: .center, spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                Text(title)
                second
            }
            // The words keep their line while the control beside them takes
            // what is left.
            .layoutPriority(1)
            // VoiceOver reads the title and its note before the control,
            // though a tall control starts higher than the note. The priority
            // orders them only as one container.
            .accessibilityElement(children: .contain)
            .accessibilitySortPriority(1)
            Spacer(minLength: 0)
            control
        }
        .countsLayout(countsBody)
    }
}

/// A row's second line when something is wrong at that row.
struct DangerNote: View {
    @CountsBody(DangerNote.self)
    private var countsBody

    let text: LocalizedStringKey

    init(_ text: LocalizedStringKey) {
        self.text = text
    }

    var body: some View {
        Text(text)
            .themeText(.detail)
            .foregroundStyle(Theme.danger)
            .countsLayout(countsBody)
    }
}
