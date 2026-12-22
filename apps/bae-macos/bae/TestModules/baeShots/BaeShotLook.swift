import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

@testable import Fixtures
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

/// bae's look in a shot, as the design boards draw: dark, Midnight, Pink, the
/// time stopped at `ShotClock.now`, and bae's own layers. A scene
/// whose board shows another look stages it itself.
@MainActor
struct BaeShotLook: ShotLook {
    func dress(_ view: AnyView, framedAs frame: ShotFrame) -> any ShotDressing {
        BaeShotDressing(view, framedAs: frame)
    }
}

/// bae's look for one render: its preferences suite and its stack of layers.
@MainActor
private final class BaeShotDressing: ShotDressing {
    private static let mode = AppearanceMode.dark
    private static let tone = SurfaceTone.midnight
    private static let accent = AccentChoice.pink

    let rootView: AnyView
    private let suite: String
    private let defaults: UserDefaults
    private let modals: ModalWindows
    private weak var window: NSWindow?

    init(_ view: AnyView, framedAs frame: ShotFrame) {
        // One suite for each render in each process, so a capture that runs
        // at the same time as this one never shares or removes it.
        let suite =
            "fm.bae.appearance-shots.\(ProcessInfo.processInfo.processIdentifier).\(UUID().uuidString)"
        guard let defaults = UserDefaults(suiteName: suite) else {
            preconditionFailure("Cannot create screenshot preferences")
        }
        defaults.set(Self.mode.rawValue, forKey: "appearance.mode")
        defaults.set(Self.accent.rawValue, forKey: "appearance.accent")
        defaults.set(Self.tone.rawValue, forKey: "appearance.tone")
        self.suite = suite
        self.defaults = defaults

        // The bugs a shot's views report go to the crash reporter, which no
        // shot starts.
        let bugReports = BugReports(CoreBugReporter())
        // A layer that fades in, or an alert that slides in, would be captured
        // partway.
        modals = ModalWindows(
            animates: false,
            keyboardFocus: .renderer,
            bugReporter: bugReports
        )
        let timed = view.layerEnvironment {
            $0.environment(\.clockNow, ShotClock.now)
                .environment(bugReports)
        }
        let titled =
            if case .window(_, .themed, _) = frame {
                AnyView(timed.themedWindowTitleBar())
            }
            else {
                AnyView(timed)
            }
        rootView = AnyView(
            titled
                .appAppearance()
                // Each layer over the view reads the shot's preferences and
                // stays still as the view does.
                .layerEnvironment { content in
                    content
                        .defaultAppStorage(defaults)
                        .shotStill()
                }
                .modalWindows(modals)
        )
    }

    func dress(_ window: NSWindow) {
        self.window = window
        window.appearance = NSAppearance(named: .darkAqua)
        window.holdsSpinnersStill = true
    }

    /// A layer is a separate window over the scene's, so the element list
    /// adds its elements where it draws them over that window. A board reads
    /// a layer before the player, which is the last element the window's own
    /// content holds, and an open menu after everything, unless the menu
    /// names the element it is read before. The window under a
    /// layer that another layer covers is out of reach, as a board lists it.
    /// An alert is a sheet, which the renderer takes in with the window or
    /// layer it is on.
    var overlays: [ShotOverlay] {
        let layers = modals.panels
        let sheetMenus = (window?.attachedSheet?.childWindows ?? [])
            .compactMap { $0 as? NSPanel }
            .filter { ShotMenuWindows.holds($0) && !layers.contains($0) }
        return (layers + sheetMenus)
            .map { panel in
                let covered = layers.contains {
                    modals.parent(of: $0) === panel
                        && modals.cover(ofLayer: $0) == .presentingView
                }
                let reading: ShotOverlay.Reading =
                    if covered {
                        .unlisted
                    }
                    else if !ShotMenuWindows.holds(panel) {
                        .before { tree, root in
                            Self.playerStart(in: tree, root: root)
                        }
                    }
                    else if let name = ShotMenuWindows.readBefore(panel) {
                        .before { tree, _ in
                            tree.nodes.firstIndex { $0.controlName == name }
                        }
                    }
                    else {
                        .last
                    }
                return ShotOverlay(
                    panel: panel,
                    reading: reading,
                    takesKeyboard: !ShotMenuWindows.holds(panel)
                )
            }
    }

    func undress() {
        defaults.removePersistentDomain(forName: suite)
    }

    /// The index of the first element of the player, which the window's
    /// content holds after everything but an open menu: the part of the window
    /// that holds the button naming what plays, or else its last part.
    private static func playerStart(
        in tree: AccessibilityTree,
        root: Int?
    ) -> Int? {
        let nodes = tree.nodes
        guard let root else { return nil }
        let parts = nodes.indices.filter { nodes[$0].parent == root }
        func part(of index: Int) -> Int? {
            var current = index
            while let parent = nodes[current].parent, parent != root {
                current = parent
            }
            return nodes[current].parent == root ? current : nil
        }
        let playing = nodes.indices.first {
            nodes[$0].role == NSAccessibility.Role.button.rawValue
                && nodes[$0].controlName?.hasPrefix("Now playing") == true
        }
        return playing.flatMap(part(of:)) ?? parts.last
    }
}
