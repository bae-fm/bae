import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("LibrariesScreenContainer")

/// The Libraries screen: one row for each library on this iPhone, with the
/// storage provider and account it is in; a tap on another opens it in place
/// of the open one.
struct LibrariesScreenContainer: View {
    let back: Text

    @Environment(\.sessionActions)
    private var actions
    @State
    private var read = Read.reading
    /// The read Retry started.
    @State
    private var retryRead = CancellableTaskSlot()

    /// The screen's read of the libraries: not back yet, the libraries, or
    /// why it failed.
    private enum Read {
        case reading
        case listed([BridgeLibrary])
        case failed(DisplayError)
    }

    var body: some View {
        IosScreen(Text("Libraries"), back: back) {
            switch read {
            case .reading:
                EmptyView()
            case .failed(let error):
                GeometryReader { screen in
                    DetailReadFailure(
                        title: Text("Could not load your libraries"),
                        error: error,
                        retry: { retryRead.replace { await list() } }
                    )
                    .environment(\.iosScreenRemainingHeight, screen.size.height)
                }
            case .listed(let libraries):
                ScrollView {
                    IosSection {
                        IosList {
                            ForEach(libraries, id: \.id) { library in
                                IosRow(
                                    Text(verbatim: library.title),
                                    subtitle: Text(verbatim: line(library)),
                                    press: .runs { actions.switchLibrary(library) }
                                )
                            }
                        }
                    }
                }
            }
        }
        .task { await list() }
        .onDisappear { retryRead.cancel() }
    }

    private func list() async {
        do {
            let libraries = try await actions.listLibraries()
            try Task.checkCancellation()
            read = .listed(libraries)
        }
        catch is CancellationError {
            return
        }
        catch {
            logger.error("Failed to list libraries: \(String(reflecting: error))")
            guard let shown = DisplayError(error) else { return }
            read = .failed(shown)
        }
    }

    /// What a library's row says under its name: why it can't open, or the
    /// provider and account it is in.
    private func line(_ library: BridgeLibrary) -> String {
        switch library.state {
        case .openable(let storage?):
            return storage.accountLine
        case .openable(nil):
            return localizedCloudProviderName(provider: nil)
        case .unreadable, .nameUnreadable, .replacementUnfinished,
            .deletionUnfinished:
            guard let line = library.stateLine else {
                preconditionFailure("a library that can't open says why")
            }
            return line
        }
    }
}
