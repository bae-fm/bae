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
        BuildStamp(info: Bundle.main.infoDictionary)
    }
}

extension BuildStamp {
    /// The stamp in `info`, an app's Info.plist.
    init(info: [String: Any]?) {
        version = BuildInfo.infoString("CFBundleShortVersionString", in: info)
        commit = BuildInfo.infoString("BaeGitCommit", in: info)
    }
}

struct MacSettingsAbout: View {
    @CountsBody(MacSettingsAbout.self)
    private var countsBody

    let canCheckForUpdates: Bool
    let onCheckForUpdates: () -> Void
    /// The app's build, whose version a shot names as the board draws it.
    var build = BuildStamp.ofThisApp

    /// The widest the notice about Discogs' API runs before it wraps.
    private static var noticeWidth: CGFloat { 420 }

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
            Text(verbatim: bridgeDiscogsApiNotice())
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
                .multilineTextAlignment(.center)
                .frame(maxWidth: Self.noticeWidth)
                // With the stack's spacing, a page's space above the notice.
                // A stack of its own for the views above would ask the logo
                // and the button more layout questions.
                .padding(.top, ThemeSpace.page - ThemeSpace.related)
        }
        .padding(.top, ThemeSpace.page + ThemeSpace.related)
    }
}
