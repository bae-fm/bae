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
                        retry: { Task { await list() } }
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
    }

    private func list() async {
        do {
            read = .listed(try await actions.listLibraries())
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
        if let state = library.stateLine { return state }
        guard case .openable(let storage) = library.state, let storage else {
            return localizedCloudProviderName(provider: nil)
        }
        return storage.accountLine
    }
}
