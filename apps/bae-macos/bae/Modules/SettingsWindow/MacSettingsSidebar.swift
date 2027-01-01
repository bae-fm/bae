import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// The amber Paused chip beside Transfers in the sidebar, with the arrows for
/// which transfers are paused.
private struct PausedBadge: View {
    @CountsBody(PausedBadge.self)
    private var countsBody

    let paused: PausedTransfers

    var body: some View {
        HStack(spacing: ThemeSpace.line) {
            Text(verbatim: paused.arrow)
            Text("Paused")
        }
        .chipLook(.warning)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(paused.accessibilityLabel)
        .countsLayout(countsBody)
    }
}

/// The sync state beside Library in the sidebar as a chip, in core's short
/// words and the tone it gives them, shown only while the state is amber or red.
private struct SyncBadge: View {
    @CountsBody(SyncBadge.self)
    private var countsBody

    let shown: BridgeSyncShown

    var body: some View {
        StatusChip(verbatim: shown.shortStatusLine, tone: shown.statusTone)
            .countsLayout(countsBody)
    }
}

/// Offline beside Subsonic in the sidebar, while the server is switched on and
/// not running: a warning, or danger when it could not start.
private struct SubsonicBadge: View {
    @CountsBody(SubsonicBadge.self)
    private var countsBody

    let tone: StatusTone

    var body: some View {
        StatusChip("Offline", tone: tone)
            .countsLayout(countsBody)
    }
}

/// The panes down the side of the settings window, with the state some of them
/// carry beside their title.
///
/// The chosen pane is drawn here, in the accent the person chose, and not by a
/// `List`'s selection: macOS draws that in its own accent, which the app can
/// declare once (the AccentColor asset) and cannot change while it runs.
struct MacSettingsSidebar: View {
    @CountsBody(MacSettingsSidebar.self)
    private var countsBody

    let navigation: SettingsNavigation
    /// The pages it lists.
    let pages: [SettingsPage]

    @Environment(DownloadStore.self)
    private var downloadStore
    @Environment(OutboxStore.self)
    private var outboxStore
    @Environment(SyncStatusStore.self)
    private var syncStatus
    @Environment(SubsonicStore.self)
    private var subsonicStore
    @FocusState
    private var focused: Bool

    var body: some View {
        ScrollView {
            VStack(spacing: ThemeSpace.line) {
                ForEach(pages, id: \.self) { page in
                    row(page)
                }
            }
            .padding(.horizontal, ThemeSpace.related)
            .padding(.vertical, ThemeSpace.related)
        }
        .focusable()
        .focused($focused)
        .focusEffectDisabled()
        .onKeyPress(.upArrow) { step(by: -1) }
        .onKeyPress(.downArrow) { step(by: 1) }
        // Room for the window's buttons, which sit in the sidebar's top.
        .padding(.top, MacSettingsSidebar.buttonsRoom)
        .frame(width: MacSettingsSidebar.width)
        // The board's nav is named "Settings panes" and covers the room for
        // the window's buttons.
        .accessibilityPanel(Text("Settings panes"))
        .background(
            // The board's shadow is 0 1px 4px.
            ShadowedFace(
                cornerRadius: MacSettingsSidebar.cornerRadius,
                blur: 4,
                offset: 1,
                fill: AnyShapeStyle(Theme.surface)
            )
        )
        .padding(.leading, ThemeSpace.related)
        .padding(.vertical, ThemeSpace.related)
        .countsLayout(countsBody)
    }

    private func row(_ page: SettingsPage) -> some View {
        let chosen = page == navigation.selectedPage
        return Button {
            navigation.selectedPage = page
        } label: {
            HStack(spacing: 0) {
                Text(page.title)
                Spacer(minLength: ThemeSpace.related)
                if page == .transfers,
                    let paused = PausedTransfers(
                        uploads: outboxStore.uploadsPaused,
                        downloads: downloadStore.downloadsPaused
                    )
                {
                    PausedBadge(paused: paused)
                }
                if page == .library, let shown = troubledSync {
                    SyncBadge(shown: shown)
                }
                if page == .subsonic,
                    case .notRunning(_, let tone) = subsonicStore.view.status
                {
                    SubsonicBadge(tone: tone.statusTone)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, ThemeSpace.fieldInset)
            .padding(.vertical, ThemeSpace.inline + ThemeSpace.hairline)
            .macSelection(
                chosen,
                in: RoundedRectangle(cornerRadius: ThemeRadius.field)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(chosen ? .isSelected : [])
    }

    private func step(by step: Int) -> KeyPress.Result {
        navigation.step(by: step, in: pages)
        return .handled
    }

    private static let width: CGFloat = 190
    private static let buttonsRoom: CGFloat = 24
    private static let cornerRadius: CGFloat = 12

    /// The sync state, while it is amber or red.
    private var troubledSync: BridgeSyncShown? {
        guard let shown = syncStatus.shown,
            shown.statusTone == .warning || shown.statusTone == .danger
        else { return nil }
        return shown
    }
}
