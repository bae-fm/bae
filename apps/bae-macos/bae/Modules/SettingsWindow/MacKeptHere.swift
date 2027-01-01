import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// What the Sync page shows in place of the cloud home while this Mac keeps
/// the library: `MacKeptHere` as core last said it. When core could not read
/// whether the library is kept here, no device can connect, and a notice says
/// why; core reads again by itself.
struct MacKeptHereContainer: View {
    @CountsBody(MacKeptHereContainer.self)
    private var countsBody

    @Environment(KeptLibraryStore.self)
    private var store
    @Environment(LibraryKeeping.self)
    private var keeping

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        switch store.kept {
        case .here(let kept):
            MacKeptHere(kept: kept, keeping: keeping)
        case .unknown(let detail):
            MacSection {
                CannotListenNotice(detail: detail, retry: nil)
                    .aboveBox()
            }
        case .elsewhere, nil:
            EmptyView()
        }
    }
}

/// How the library's other devices connect to this Mac, which keeps it: the
/// network, with the addresses they connect at, the port and the address for
/// devices away from home. What stops them stands at its row, or in a notice
/// under the box.
struct MacKeptHere: View {
    @CountsBody(MacKeptHere.self)
    private var countsBody

    let kept: BridgeKeptHere
    let keeping: LibraryKeeping

    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount
    @Environment(\.copyText)
    private var copyText
    @Environment(\.openURL)
    private var openURL
    @Environment(\.readNetworkNames)
    private var readNames

    /// The names of this Mac's networks, read again when the networks change.
    @State
    private var names = NetworkNames()
    /// The port field's text is no port.
    @State
    private var portRefused = false
    /// The external address field's text is no address.
    @State
    private var addressRefused = false

    /// The external address field's width.
    private static let addressWidth: CGFloat = 200

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacSection {
            networkRow
                .onChange(of: kept.networks, initial: true) {
                    names = readNames()
                }
            portRow
            addressRow
        } header: {
            Text("Kept on this Mac")
        } footer: {
            notice
            Text(
                "Devices connect while this library is open in bae and this Mac is awake."
            )
        }
    }

    // MARK: The network

    private var networkRow: some View {
        SettingsFieldRow(title: "Available on") {
            switch kept.serving {
            case .running(let addresses):
                ConnectAddresses(
                    one: "Devices connect at",
                    several: "Devices connect at:",
                    addresses: addresses.map {
                        .init(
                            text: $0.address,
                            network: names.name(of: $0.interface)
                        )
                    },
                    copy: { copyText($0) }
                )
            case .notRunning(.networkGone(let interface)):
                ProblemNote(
                    "\(names.name(of: interface)) is not connected",
                    tone: .warning
                )
            case .notRunning(.noNetwork):
                ProblemNote("No network is connected", tone: .warning)
            case .notRunning(.portTaken), .notRunning(.failed):
                EmptyView()
            }
        } control: {
            MacPopUpButton(
                "Available on",
                selection: kept.network,
                select: { network in
                    perform { try await keeping.setNetwork(network) }
                }
            ) {
                networkOptions(names: names)
            }
            .fixedSize()
        }
    }

    /// What the Available on menu lists, each network by its name in `names`.
    @MacPopUpBuilder<BridgeServedNetwork>
    func networkOptions(
        names: NetworkNames
    ) -> [MacPopUpEntry<BridgeServedNetwork>] {
        MacPopUpOption("Every network", value: BridgeServedNetwork.every)
        if !kept.networks.isEmpty {
            MacMenuItem.divider
            for network in kept.networks {
                let name = names.name(of: network.interface)
                MacPopUpOption(
                    verbatim: network.title(named: name),
                    value: BridgeServedNetwork.interface(
                        interface: network.interface
                    ),
                    closedTitle: name
                )
            }
        }
    }

    // MARK: The port

    private var portRow: some View {
        SettingsFieldRow(title: "Port") {
            if portRefused {
                ProblemNote("Use a number from 1 to 65535")
            }
            else if portTaken {
                ProblemNote("Another app is using this port")
            }
        } control: {
            MacPortField(
                value: String(kept.port),
                invalid: portRefused || portTaken,
                onPutBack: { portRefused = false },
                onCommit: { text in
                    guard let port = UInt16(text), port > 0 else {
                        portRefused = true
                        return .notStored
                    }
                    portRefused = false
                    return await save { try await keeping.setPort(port) }
                }
            )
        }
    }

    private var portTaken: Bool {
        kept.serving == .notRunning(reason: .portTaken)
    }

    // MARK: The address for devices away from home

    private var addressRow: some View {
        SettingsFieldRow(title: "External address") {
            let port = String(kept.port)
            if addressRefused {
                ProblemNote(
                    "Enter an address such as music.example.com or 203.0.113.5:\(port)."
                )
            }
            else {
                Group {
                    if kept.external == nil {
                        Text(
                            "For devices away from home. Forward port \(port) on your router to this Mac, then enter your home’s address."
                        )
                    }
                    else {
                        Text("For devices away from home")
                    }
                }
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
            }
        } control: {
            CommittedTextField(
                placeholder: Self.sampleAddress,
                value: kept.external ?? "",
                name: String(localized: "External address"),
                fillsWidth: true,
                invalid: addressRefused,
                // An address is wrong until it is whole.
                savesOnlyWhenFinished: true,
                onPutBack: { addressRefused = false },
                onCommit: { text in await saveAddress(text) }
            )
            .frame(width: Self.addressWidth)
        }
    }

    /// An address of the form that the field takes, the same in each language.
    private static let sampleAddress = "music.example.com"

    private func saveAddress(_ text: String) async -> CommitAnswer {
        await UnansweredCommand.run(counting: commandCount) {
            do {
                switch try await keeping.setExternalAddress(text) {
                case .saved:
                    addressRefused = false
                    return .stored
                case .notAnAddress:
                    addressRefused = true
                    return .notStored
                }
            }
            catch {
                uiStore.showError(error)
                return .notStored
            }
        }
    }

    // MARK: What stops devices

    /// The problem that no row shows.
    @ViewBuilder
    private var notice: some View {
        switch (kept.serving, kept.discovery) {
        case (.notRunning(.failed(let detail)), _):
            CannotListenNotice(detail: detail, retry: retry)
                .noticeFooter()
        case (.running, .failed(let detail)):
            notAnnounced(detail: detail).noticeFooter()
        case (.running, .notAllowed):
            localNetworkOff.noticeFooter()
        case (.running, .announced), (.running, .nowhere), (.notRunning, _):
            EmptyView()
        }
    }

    private func notAnnounced(detail: String) -> some View {
        let title = String(localized: "Devices may not find this Mac")
        return MacNotice(
            title: title,
            advice: String(
                localized:
                    "bae could not announce it on your local network. A device that knows its address still connects."
            ),
            error: DisplayError(line: title, detail: detail),
            tone: .warning,
            action: ErrorAction { retry() },
            buttons: .below
        )
    }

    private var localNetworkOff: some View {
        MacNotice(
            title: String(localized: "Local network access is off"),
            advice: [
                String(
                    localized:
                        "Devices cannot find this Mac if its address changes."
                ),
                String(
                    localized:
                        "Turn on Local Network for bae in System Settings."
                ),
            ]
            .joined(separator: " "),
            error: nil,
            tone: .warning,
            action: ErrorAction("Open System Settings…") {
                SystemSettingsPage.localNetwork.open(openURL) {
                    uiStore.showError($0)
                }
            },
            buttons: .below
        )
    }

    // MARK: Calls

    private func retry() {
        perform { try await keeping.retryServing() }
    }

    private func perform(_ save: @escaping @Sendable () async throws -> Void) {
        UnansweredCommand.task(counting: commandCount) {
            await self.save(save)
        }
    }

    @discardableResult
    private func save(_ save: () async throws -> Void) async -> CommitAnswer {
        await UnansweredCommand.run(counting: commandCount) {
            do {
                try await save()
                return .stored
            }
            catch {
                uiStore.showError(error)
                return .notStored
            }
        }
    }
}

/// bae listens for no device, with what was said of it under Details, and
/// Retry where trying again can help.
private struct CannotListenNotice: View {
    @CountsBody(CannotListenNotice.self)
    private var countsBody

    let detail: String
    let retry: (() -> Void)?

    var body: some View {
        let title = String(
            localized: "bae could not start listening for devices"
        )
        MacNotice(
            title: title,
            advice: nil,
            error: DisplayError(line: title, detail: detail),
            action: retry.map { retry in ErrorAction { retry() } }
        )
        .countsLayout(countsBody)
    }
}

/// What the Sync page shows in place of the cloud home while another computer
/// keeps the library: how this Mac is connected to it. While it isn't, the
/// page's status says so, and there is no section.
struct MacKeptOn: View {
    @CountsBody(MacKeptOn.self)
    private var countsBody

    @Environment(SyncStatusStore.self)
    private var syncStatus

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if case .keptOn(let computer, let route?) = syncStatus.snapshot?
            .cloudHome
        {
            MacSection {
                MacRow("Connection", value: route.words)
            } header: {
                Text("Kept on \(computer)")
            }
        }
    }
}

extension BridgeComputerRoute {
    fileprivate var words: String {
        switch self {
        case .localNetwork: String(localized: "On your local network")
        case .internet: String(localized: "Over the internet")
        }
    }
}

extension BridgeNetworkChoice {
    /// The network's line in a menu: its name with its address, or that it is
    /// not connected.
    func title(named name: String) -> String {
        guard let address else {
            return String(localized: "\(name) · not connected")
        }
        return FactList.joined([name, address])
    }
}
