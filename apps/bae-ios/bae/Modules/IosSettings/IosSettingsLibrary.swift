import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The Library page: the library's name, which an admin renames, where its
/// sync and its people and devices stand, how it rates albums and tracks,
/// and the changes this iPhone asked for. A read that fails shows why, with
/// Retry, above the lists. A phone joins a library and never makes one, so
/// a library with no storage is a bug, reported and said in place.
struct IosSettingsLibrary: View {
    @CountsBody(IosSettingsLibrary.self)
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
    @State
    private var name = SettingsRead<String>("library name")
    @State
    private var ratingSystems = SettingsRead<BridgeRatingSystems>("rating systems")
    @State
    private var isRenaming = false
    @State
    private var choosingSystem: BridgeRatedItems?

    var body: some View {
        IosScreen(Text("Library"), back: back) {
            iosSectionScroll {
                failures
                IosSection {
                    IosList {
                        if let current = name.value {
                            IosRow(
                                Text("Name"),
                                value: Text(verbatim: current),
                                press: membership.selfIsAdmin
                                    ? .opens { isRenaming = true } : nil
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
                    IosSection(
                        Text("Ratings"),
                        note: Text("Applies to everyone in this library")
                    ) {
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
            RatingSystemChoices(items: items)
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
        if !hasStorage {
            failure(
                DisplayError(line: localizedCoreString("core.error.category.internal")),
                retry: nil
            )
        }
        if case .failed(let error) = name.state {
            failure(error, retry: { name.retry(reportingTo: bugReports) })
        }
        if case .failed(let error) = ratingSystems.state {
            failure(error, retry: { ratingSystems.retry(reportingTo: bugReports) })
        }
        if let error = membership.error {
            failure(error, retry: nil)
        }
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
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.top, ThemeSpace.related)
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
            value: Text(verbatim: systems.system(for: items).title),
            press: systems.canChange ? .opens { choosingSystem = items } : nil
        )
    }
}

extension BridgeRatingSystems {
    fileprivate func system(for items: BridgeRatedItems) -> BridgeRatingSystem {
        switch items {
        case .albums: albums
        case .tracks: tracks
        }
    }
}

/// The choices follow their own read while the Library page is off screen.
private struct RatingSystemChoices: View {
    @CountsBody(RatingSystemChoices.self)
    private var countsBody

    let items: BridgeRatedItems

    @Environment(SettingsCalls.self)
    private var calls
    @State
    private var ratingSystems = SettingsRead<BridgeRatingSystems>("rating systems")

    var body: some View {
        IosScreen(items == .albums ? Text("Albums") : Text("Tracks"), back: Text("Library")) {
            RatingSystemChoicesContent(items: items, ratingSystems: ratingSystems)
        }
        .readTaskOnAppearance(id: items) { await ratingSystems.follow(calls.ratingSystems) }
        .countsLayout(countsBody)
    }
}

private struct RatingSystemChoicesContent: View {
    @CountsBody(RatingSystemChoicesContent.self)
    private var countsBody

    let items: BridgeRatedItems
    let ratingSystems: SettingsRead<BridgeRatingSystems>

    @Environment(SettingsCalls.self)
    private var calls
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports

    var body: some View {
        Group {
            switch ratingSystems.state {
            case .loading:
                EmptyView()
            case .failed(let error):
                GeometryReader { _ in
                    ScrollView {
                        SettingsReadFailure(error: error) {
                            ratingSystems.retry(reportingTo: bugReports)
                        }
                    }
                    .iosFillsScrollView()
                }
            case .loaded(let systems):
                ScrollView {
                    SettingsChoiceSection(
                        choices: BridgeRatingSystem.allCases,
                        chosen: systems.system(for: items),
                        note: Text("Applies to everyone in this library"),
                        words: { Text(verbatim: $0.title) },
                        choose: choose
                    )
                    .disabled(!systems.canChange || calls.ratingSaves.saving.contains(items))
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func choose(_ system: BridgeRatingSystem) {
        messages.perform("set the rating system") {
            try await calls.ratingSaves.save(items, system)
        }
    }
}

/// Rename library: the library's name in a field with the keyboard up, which
/// everyone in the library sees. Rename stays off while core says the name
/// is blank, and the sheet closes once core has the new name.
private struct RenameLibrarySheet: View {
    @CountsBody(RenameLibrarySheet.self)
    private var countsBody

    let current: String

    @State
    private var failure: DisplayError?

    @Environment(Sync.self)
    private var sync

    init(current: String) {
        self.current = current
    }

    var body: some View {
        IosNameSheet(
            Text("Rename library"),
            action: Text("Rename"),
            current: current,
            placeholder: Text("New name"),
            label: Text("New name"),
            onSave: { name in
                failure = nil
                try await sync.renameLibrary(name)
            },
            onFailure: { failure = $0 },
            alertLine: { String(localized: "Could not rename the library: \($0)") }
        ) {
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
        .countsLayout(countsBody)
    }
}
