import BaeKit
import BaeKitViews
import SwiftUI

/// The version and the commit that the About pane names, each only when the
/// build names it.
public struct BuildStamp: Sendable {
    let version: String?
    let commit: String?

    /// The stamp in the running app's Info.plist.
    public static var ofThisApp: BuildStamp {
        let info = Bundle.main.infoDictionary
        return BuildStamp(
            version: info?["CFBundleShortVersionString"] as? String,
            commit: info?["BaeGitCommit"] as? String
        )
    }
}

struct MacSettingsAbout: View {
    @CountsBody(MacSettingsAbout.self)
    private var countsBody

    let canCheckForUpdates: Bool
    let onCheckForUpdates: () -> Void
    /// The app's build, whose version a shot names as the board draws it.
    var build = BuildStamp.ofThisApp

    var body: some View {
        SettingsPane(.about) {
            content
        }
        .countsLayout(countsBody)
    }

    private var content: some View {
        VStack(spacing: ThemeSpace.related) {
            Logo(size: 96, bob: true, glow: false)
            if let version = build.version {
                Text("Version \(version)")
                    .foregroundStyle(Theme.textSecondary)
            }
            if let commit = build.commit {
                Text(commit)
                    .themeText(.mono)
                    .foregroundStyle(Theme.textTertiary)
            }
            MacButton("Check for updates…") {
                onCheckForUpdates()
            }
            .disabled(!canCheckForUpdates)
        }
        .padding(.top, ThemeSpace.page + ThemeSpace.related)
        .frame(maxWidth: .infinity, alignment: .top)
    }
}
