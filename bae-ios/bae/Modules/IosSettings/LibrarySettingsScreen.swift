import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("LibrarySettings")

/// The Library page: the library's name, which an admin renames, where its
/// sync and its people and devices stand, how it rates albums and tracks,
/// and the changes this iPhone asked for. A read that fails shows why, with
/// Retry, above the lists. A phone joins a library and never makes one, so
/// a library with no storage is a bug, reported and said in place.
struct LibrarySettingsScreen: View {
    @CountsBody(LibrarySettingsScreen.self)
    private var countsBody

    let back: Text

    @Environment(SettingsCalls.self)
    private var calls
    @Environment(\.openLibraryRoute)
    private var open
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(MembershipStore.self)
    private var membership
    @Environment(SyncStatusStore.self)
    private var syncStatus
    @Environment(BugReports.self)
    private var bugReports
    @Environment(SessionMessages.self)
    private var messages

    @State
    private var name = SettingsRead<String>("library name")
    @State
    private var ratingSystems = SettingsRead<BridgeRatingSystems>("rating systems")
    /// The system the person chose for albums or for tracks, until its
    /// write returns.
    @State
    private var pendingSystems: [BridgeRatedItems: BridgeRatingSystem] = [:]
    @State
    private var isRenaming = false
    @State
    private var choosingSystem: BridgeRatedItems?

    var body: some View {
        IosScreen(Text("Library"), back: back) {
            ScrollView {
                failures
                IosSection {
                    IosList {
                        if let current = name.value {
                            IosRow(
                                Text("Name"),
                                value: Text(verbatim: current),
                                press: membership.selfIsAdmin ? .opens { isRenaming = true } : nil
                            )
                        }
                        IosRow(
                            Text("Sync"),
                            value: syncWords,
                            tone: syncTone,
                            press: .opens { open(.sync) }
                        )
                        if hasStorage {
                            IosRow(
                                Text("People and devices"),
                                value: peopleAndDevices,
                                press: .opens { open(.people(inviting: false)) }
                            )
                        }
                    }
                }
                if let systems = ratingSystems.value {
                    IosSection(Text("Ratings"), note: Text("Applies to everyone in this library")) {
                        IosList {
                            ratingRow(Text("Albums"), items: .albums, systems: systems)
                            ratingRow(Text("Tracks"), items: .tracks, systems: systems)
                        }
                    }
                }
                AdminChangesList(place: .library)
            }
        }
        .onAppear { membership.showAdminChanges(at: .library) }
        .onDisappear { membership.hideAdminChanges(at: .library) }
        .environmentSheet(isPresented: $isRenaming) {
            if let current = name.value {
                RenameLibrarySheet(current: current)
            }
        }
        .navigationDestination(item: $choosingSystem) { items in
            if let systems = ratingSystems.value {
                SettingsChoiceScreen(
                    title: items == .albums ? Text("Albums") : Text("Tracks"),
                    back: Text("Library"),
                    choices: BridgeRatingSystem.allCases,
                    chosen: shownSystem(items, systems),
                    note: Text("Applies to everyone in this library"),
                    words: { Text(verbatim: $0.title) },
                    choose: { choose($0, for: items) }
                )
            }
        }
        .task { await name.follow(calls.libraryName) }
        .task { await ratingSystems.follow(calls.ratingSystems) }
        .task(id: hasStorage) {
            if !hasStorage {
                bugReports.report(
                    operation: "show a library's storage",
                    detail: "the open library has no storage"
                )
            }
        }
        .countsLayout(countsBody)
    }

    private var hasStorage: Bool { configStore.storage != nil }

    /// Why a read failed, each with Retry, and that the library has no
    /// storage.
    @ViewBuilder
    private var failures: some View {
        VStack(spacing: ThemeSpace.related) {
            if !hasStorage {
                failure(
                    DisplayError(line: localizedCoreString("core.error.category.internal")),
                    retry: nil
                )
            }
            if case .failed(let error) = name.state {
                failure(error, retry: name.retry)
            }
            if case .failed(let error) = ratingSystems.state {
                failure(error, retry: ratingSystems.retry)
            }
            if let error = membership.error {
                failure(error, retry: nil)
            }
        }
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.top, ThemeSpace.related)
    }

    private func failure(_ error: DisplayError, retry: (() -> Void)?) -> some View {
        IosNotice(
            Text(verbatim: error.line),
            subtitle: error.detail.map { Text(verbatim: $0) },
            tone: .danger,
            primary: retry.flatMap { retry in
                error.offersRetry ? IosNoticeButton(label: Text("Retry"), action: retry) : nil
            }
        )
    }

    /// The sync state's words, or that it couldn't be read; none before its
    /// first read.
    private var syncWords: Text? {
        if syncStatus.unreadable { return Text("Could not read sync status") }
        return syncStatus.shown.map { Text(verbatim: $0.statusLine) }
    }

    /// The sync state's colour; none for its ordinary states.
    private var syncTone: StatusTone? {
        if syncStatus.unreadable { return .danger }
        guard let tone = syncStatus.shown?.statusTone, tone != .neutral else { return nil }
        return tone
    }

    /// "2 people · 3 devices", once the people have been read.
    private var peopleAndDevices: Text? {
        guard let people = membership.people else { return nil }
        return Text(
            verbatim: FactList.joined([
                String(localized: "\(Int(people.members)) people"),
                String(localized: "\(Int(people.devices)) devices"),
            ])
        )
    }

    @ViewBuilder
    private func ratingRow(
        _ title: Text,
        items: BridgeRatedItems,
        systems: BridgeRatingSystems
    ) -> some View {
        IosRow(
            title,
            value: Text(verbatim: shownSystem(items, systems).title),
            press: systems.canChange ? .opens { choosingSystem = items } : nil
        )
    }

    /// The system `items` shows: the person's pick until its write returns,
    /// then the library's.
    private func shownSystem(
        _ items: BridgeRatedItems,
        _ systems: BridgeRatingSystems
    ) -> BridgeRatingSystem {
        pendingSystems[items] ?? (items == .albums ? systems.albums : systems.tracks)
    }

    /// Show the ratings of `items` with `system` for everyone. A choice for
    /// `items` waits out an earlier one for the same items.
    private func choose(_ system: BridgeRatingSystem, for items: BridgeRatedItems) {
        guard pendingSystems[items] == nil else { return }
        pendingSystems[items] = system
        messages.perform("set the rating system") {
            defer { pendingSystems[items] = nil }
            try await calls.setRatingSystem(items, system)
        }
    }
}

/// Rename library: the library's name in a field with the keyboard up, which
/// everyone in the library sees. Rename stays off while core says the name
/// is blank, and the sheet closes once core has the new name.
private struct RenameLibrarySheet: View {
    @CountsBody(RenameLibrarySheet.self)
    private var countsBody

    @State
    private var draft: String
    /// The rename under way, which closing the sheet cancels.
    @State
    private var renaming: Task<Void, Never>?
    @State
    private var failure: DisplayError?

    @Environment(Sync.self)
    private var sync
    @Environment(\.dismiss)
    private var dismiss
    @FocusState
    private var isFocused: Bool

    init(current: String) {
        _draft = State(initialValue: current)
    }

    var body: some View {
        IosSheet(
            Text("Rename library"),
            end: .action(
                Text("Rename"),
                off: renaming != nil || enteredNameIsBlank(text: draft),
                run: rename
            ),
            height: .ofContent(aboveKeyboard: true)
        ) {
            IosSection(note: Text("Everyone in the library sees this name.")) {
                IosList {
                    IosTextField(text: $draft, placeholder: Text("New name"))
                        .focused($isFocused)
                }
            }
            if let failure {
                IosNotice(
                    Text(verbatim: failure.line),
                    subtitle: failure.detail.map { Text(verbatim: $0) },
                    tone: .danger,
                    look: .quiet
                )
                .padding(.horizontal, ThemeSpace.edge)
            }
        }
        .onAppear { isFocused = true }
        .onDisappear { renaming?.cancel() }
        .countsLayout(countsBody)
    }

    private func rename() {
        failure = nil
        let name = draft.trimmingCharacters(in: .whitespacesAndNewlines)
        renaming = Task {
            defer { renaming = nil }
            do {
                try await sync.renameLibrary(name)
                dismiss()
            }
            catch {
                logger.error("Failed to rename the library: \(String(reflecting: error))")
                // A rename cancelled with its sheet shows nothing.
                failure = DisplayError(error)
            }
        }
    }
}
