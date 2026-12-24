import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The settings window's frame: the sidebar down the side and `pane` beside
/// it. The settings window and the screenshots of it both draw this, so a
/// shot shows the window the app opens.
struct SettingsWindowLayout<Pane: View>: View {
    @CountsBody(SettingsWindowLayout.self)
    private var countsBody

    let navigation: SettingsNavigation
    let pane: Pane

    init(
        navigation: SettingsNavigation,
        @ViewBuilder pane: () -> Pane
    ) {
        self.navigation = navigation
        self.pane = pane()
    }

    var body: some View {
        // No title bar and no sidebar toggle: the window's buttons sit in the
        // sidebar's top, and each pane puts its own title at its top left.
        HStack(spacing: 0) {
            MacSettingsSidebar(navigation: navigation)
                // VoiceOver orders the window's elements from the top, and
                // the pane's title sits above the sidebar's first pane; the
                // panes are read first, as the window lays them out.
                .accessibilitySortPriority(1)
            pane
                .scrollContentBackground(.hidden)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .windowBackground()
        }
        .windowBackground()
        .settingsWindowButtonsInSidebar()
        .ignoresSafeArea(.container, edges: .top)
        .countsLayout(countsBody)
    }
}

/// The settings window: the panes down the side, the chosen one beside them.
///
/// A sidebar and not the toolbar strip a settings window usually has, because
/// eleven panes do not fit in one: the strip put whatever ran past the window's
/// edge into an overflow menu that renders its entries disabled, so the last
/// panes could be seen and not reached. Widening the window until eleven fit is
/// no answer either — the titles are translated, and "Automation" is
/// "การทำงานอัตโนมัติ" in Thai — so the width that fits English hides a pane
/// somewhere else. A list has no edge to run past: it scrolls, and every pane
/// stays reachable in every language however many there come to be.
public struct MacSettingsWindow: View {
    @CountsBody(MacSettingsWindow.self)
    private var countsBody

    let checkForUpdatesViewModel: CheckForUpdatesViewModel
    let onResetDevice: (BridgeSyncResetCause) -> Void
    let onRestoreFromCode: () -> Void
    let onRenameLibrary: () -> Void
    let onRemoveLibrary: () -> Void
    let copySubsonicAddress: @MainActor (String) -> Void
    let copyMcpToken: @MainActor (String) -> Void

    public init(
        checkForUpdatesViewModel: CheckForUpdatesViewModel,
        onResetDevice: @escaping (BridgeSyncResetCause) -> Void,
        onRestoreFromCode: @escaping () -> Void,
        onRenameLibrary: @escaping () -> Void,
        onRemoveLibrary: @escaping () -> Void,
        copySubsonicAddress: @escaping @MainActor (String) -> Void =
            SystemActions.copyToPasteboard,
        copyMcpToken: @escaping @MainActor (String) -> Void =
            SystemActions.copyToPasteboard
    ) {
        self.checkForUpdatesViewModel = checkForUpdatesViewModel
        self.onResetDevice = onResetDevice
        self.onRestoreFromCode = onRestoreFromCode
        self.onRenameLibrary = onRenameLibrary
        self.onRemoveLibrary = onRemoveLibrary
        self.copySubsonicAddress = copySubsonicAddress
        self.copyMcpToken = copyMcpToken
    }

    @Environment(SettingsNavigation.self)
    private var navigation
    @Environment(UiStore.self)
    private var uiStore

    public var body: some View {
        SettingsWindowLayout(navigation: navigation) {
            pane(for: navigation.selectedPage)
        }
        .frame(width: 690, height: 600)
        .errorAlert(uiStore, in: .settings)
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func pane(for selectedPage: SettingsPage) -> some View {
        switch selectedPage {
        case .appearance:
            MacSettingsAppearance()
        case .library:
            MacSettingsLibrary(
                onResetDevice: onResetDevice,
                onRestoreFromCode: onRestoreFromCode,
                onCheckForUpdates: {
                    checkForUpdatesViewModel.checkForUpdates()
                },
                onRenameLibrary: onRenameLibrary,
                onRemoveLibrary: onRemoveLibrary
            )
        case .playback:
            MacSettingsPlayback()
        case .import:
            MacSettingsImport()
        case .saveAs:
            MacSettingsSaveAs()
        case .transfers:
            MacSettingsTransfers()
        case .storage:
            MacSettingsStorage()
        case .subsonic:
            MacSettingsSubsonic(copyAddress: copySubsonicAddress)
        case .automation:
            MacSettingsAutomation(copyToPasteboard: copyMcpToken)
        case .about:
            MacSettingsAbout(
                canCheckForUpdates: checkForUpdatesViewModel.canCheckForUpdates,
                onCheckForUpdates: {
                    checkForUpdatesViewModel.checkForUpdates()
                },
            )
        }
    }
}
