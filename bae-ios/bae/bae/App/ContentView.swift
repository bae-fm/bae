import BaeKit
import SwiftUI

/// The app's one window: the launch's wait, the launch screen, or the open
/// library.
struct ContentView: View {
    let holder: AppSessionHolder

    var body: some View {
        Group {
            switch holder.screen {
            case .findingLibraries, .opening:
                LaunchWaitView()
            case .launch(let launch):
                LaunchView(launch: launch)
            case .libraryOpen(let service):
                LibraryOpenScreen(service: service)
                    .id(ObjectIdentifier(service))
            }
        }
        .task { await holder.start() }
    }
}

/// The sheep and the wordmark over a spinner, while the launch lists the
/// libraries or opens one.
private struct LaunchWaitView: View {
    var body: some View {
        VStack(spacing: ThemeSpace.edge) {
            Image("SheepIcon")
                .resizable()
                .scaledToFit()
                .frame(width: 96, height: 96)
            IosSpinner()
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Theme.background)
    }
}
