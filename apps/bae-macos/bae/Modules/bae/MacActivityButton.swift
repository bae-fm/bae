import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The Activity button in the title bar: core's mark for what this device is
/// doing, a progress ring or a pause symbol, a warning symbol while a problem
/// the person hasn't dismissed is listed, both, or no button. Clicking it
/// opens the Activity panel in a popover.
struct MacActivityButton: View {
    @CountsBody(MacActivityButton.self)
    private var countsBody

    @Environment(SyncActivityStore.self)
    private var store
    @Environment(SubsonicStore.self)
    private var subsonicStore
    @Environment(SettingsNavigation.self)
    private var settingsNavigation
    @Environment(\.openSettingsWindow)
    private var openSettings
    @Environment(\.openStorageManager)
    private var openStorageManager
    @Environment(\.launchProblems)
    private var launchProblems
    @Environment(\.libraryLoadError)
    private var libraryLoadError

    @State
    private var panel = ActivityPanelState()
    /// The details a problem in the panel opened; the alert shows from here,
    /// since the panel's popover has closed by then.
    @State
    private var openedDetails: ErrorDetails?
    /// The problems the person took out of the panel, by kind, for as long
    /// as they stay listed.
    @State
    private var dismissed: Set<ActivityProblemID> = []

    private var app: [AppProblem] {
        launchProblems.problems + [libraryLoadError?.problem].compactMap { $0 }
    }

    private var problems: ActivityProblems {
        ActivityProblems(
            app: app,
            indicator: store.indicator,
            error: store.error,
            subsonic: subsonicStore.view.status,
            dismissed: dismissed
        )
    }

    var body: some View {
        let problems = problems
        let mark = store.mark(panel: panel)
        let shown = mark != nil || problems.needsAttention
        Group {
            if shown {
                Button {
                    panel.isOpen = true
                } label: {
                    ActivityGlyph(
                        mark: mark,
                        needsAttention: problems.needsAttention
                    )
                    .accessibilityElement(children: .ignore)
                    .frame(
                        width: ThemeSize.hitTarget,
                        height: ThemeSize.hitTarget
                    )
                    .contentShape(Rectangle())
                }
                .buttonStyle(IconHoverButtonStyle().accentFocus())
                .help(localizedCoreString("core.activity.title"))
                .accessibilityLabel(localizedCoreString("core.activity.title"))
                // The popover's modifier makes the binding, so that this
                // body reads whether the panel is open only for the mark.
                .macPopover(readingPresentation: { Bindable(panel).isOpen }) {
                    MacActivityPanel {
                        MacActivity(
                            problems: problems,
                            app: app,
                            dismissed: $dismissed,
                            onOpenSettings: openSyncSettings,
                            onOpenStorageManager: {
                                panel.isOpen = false
                                openStorageManager()
                            },
                            subsonic: subsonicStore.view.status,
                            onOpenSubsonicSettings: openSubsonicSettings
                        )
                    }
                    .environment(
                        \.showErrorDetails,
                        ShowErrorDetailsAction { details in
                            panel.isOpen = false
                            // The alert is a sheet, which opens on the main
                            // actor's next turn, after SwiftUI has closed
                            // the popover.
                            Task { @MainActor in
                                openedDetails = details
                            }
                        }
                    )
                }
            }
        }
        .errorDetailsAlert($openedDetails)
        .onChange(of: problems.listed) { _, listed in
            dismissed.formIntersection(listed)
        }
        .onChange(of: shown) { _, shown in
            if !shown {
                panel.isOpen = false
            }
        }
        .countsLayout(countsBody)
    }

    private func openSubsonicSettings() {
        panel.isOpen = false
        settingsNavigation.open(.subsonic, present: { openSettings() })
    }

    private func openSyncSettings() {
        panel.isOpen = false
        settingsNavigation.open(.library, present: { openSettings() })
    }
}

/// The ring or the pause symbol, the warning, or both.
private struct ActivityGlyph: View {
    @CountsBody(ActivityGlyph.self)
    private var countsBody

    let mark: BridgeActivityMark?
    let needsAttention: Bool

    var body: some View {
        HStack(spacing: ThemeSpace.inline) {
            switch mark {
            case .ring(let ring):
                ActivityRing(ring: ring)
            case .pause:
                Image(systemName: "pause.fill")
                    .themeIcon(.large)
            case nil:
                EmptyView()
            }
            if needsAttention {
                StatusGlyph(.warning)
                    .themeIcon(.large)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The button's ring. It reads the line core names, so a change of what that
/// line's read says redraws the ring alone.
private struct ActivityRing: View {
    @CountsBody(ActivityRing.self)
    private var countsBody

    @Environment(SyncActivityStore.self)
    private var store

    let ring: BridgeActivityRing

    var body: some View {
        MacProgressRing(store.share(of: ring))
            .countsLayout(countsBody)
    }
}

/// The popover's body: the list inset as the boards draw it (4 above, 14 at
/// the sides and below), scrolling once it is taller than the popover allows.
private struct MacActivityPanel<Content: View>: View {
    @CountsBody(MacActivityPanel.self)
    private var countsBody

    @ViewBuilder
    let content: Content

    private static var width: CGFloat { 360 }
    private static var maxHeight: CGFloat { 480 }
    private static var inset: CGFloat { 14 }

    var body: some View {
        ContentSizedScrollView(maxHeight: Self.maxHeight) {
            content
                .padding(.top, ThemeSpace.inline)
                .padding(.horizontal, Self.inset)
                .padding(.bottom, Self.inset)
                .frame(width: Self.width)
        }
        .frame(width: Self.width)
        .countsLayout(countsBody)
    }
}
