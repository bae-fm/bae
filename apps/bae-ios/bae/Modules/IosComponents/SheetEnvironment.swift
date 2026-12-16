import BaeKit
import BaeKitServices
import BaeKitStore
import IosServices
import SwiftUI
import UIKit

/// The objects the app installs over its screens, which every sheet installs
/// again over its content (`environmentSheet`). On a Mac, SwiftUI runs the
/// views of a sheet's content that set its detents or present sheets of their
/// own before the content takes its presenter's environment, so such a view
/// that reads an object finds none and stops the app.
public enum SheetEnvironment {
    /// Before launch is ready, and in the shots' screens: no objects.
    case empty
    /// What a ready launch installs over every screen.
    case launched(LaunchObjects)
    /// What a ready launch installs, and what an open library installs over
    /// its screens.
    case libraryOpen(
        LaunchObjects,
        service: IosServices.AppService,
        playbackScreens: PlaybackScreens
    )

    /// What a ready launch installs over every screen.
    public struct LaunchObjects {
        let ready: ReadyLaunch
        let bugReports: BugReports

        public init(
            ready: ReadyLaunch,
            bugReports: BugReports
        ) {
            self.ready = ready
            self.bugReports = bugReports
        }
    }

    /// The environment with what the open library `service` installs added.
    public func libraryOpen(service: IosServices.AppService, playbackScreens: PlaybackScreens)
        -> SheetEnvironment
    {
        switch self {
        case .launched(let launch), .libraryOpen(let launch, _, _):
            .libraryOpen(launch, service: service, playbackScreens: playbackScreens)
        case .empty:
            preconditionFailure("a library opens only once launch is ready")
        }
    }

    /// `content` with every object of the environment, and the environment
    /// for the sheets it presents: what a sheet installs over its content,
    /// and what the open library's screen installs over the screens it shows.
    @MainActor
    @ViewBuilder
    public func install(_ content: some View) -> some View {
        let carried = content.environment(\.sheetEnvironment, self)
        switch self {
        case .empty:
            carried
        case .launched(let launch):
            launch.install(carried)
        case .libraryOpen(let launch, let service, let playbackScreens):
            service.installEnvironment(launch.install(carried))
                .environment(playbackScreens)
        }
    }
}

extension SheetEnvironment.LaunchObjects {
    @MainActor
    fileprivate func install(_ content: some View) -> some View {
        content
            .environment(ready.setup)
            .environment(ready.removals)
            .environment(bugReports)
    }
}

extension EnvironmentValues {
    /// What a sheet installs over its content.
    @Entry
    public var sheetEnvironment = SheetEnvironment.empty
    @Entry
    var iosSheetPresentingWindow: IosSheetWindowSource?
}

/// A completion registered with a sheet's dismissal callback.
@MainActor
public final class SheetDismissal {
    private var completion: Completion?

    public init() {}

    public func afterDismissal(_ action: @escaping () -> Void) {
        guard completion == nil else { return }
        completion = Completion(action: action)
    }

    public func didDismiss() {
        let finished = completion
        completion = nil
        finished?.action()
    }

    #if DEBUG
    /// Dismissals that still have a completion to run.
    public static var pendingCount: Int { Completion.pending.value }
    #endif

    private final class Completion {
        let action: () -> Void

        #if DEBUG
        static let pending = Recorded(0)
        #endif

        init(action: @escaping () -> Void) {
            self.action = action
            #if DEBUG
            Self.pending.change { $0 += 1 }
            #endif
        }

        deinit {
            #if DEBUG
            Self.pending.change { $0 -= 1 }
            #endif
        }
    }
}

extension View {
    /// The objects a ready launch installs over every screen, and over the
    /// screens' sheets.
    public func launchEnvironment(_ launch: SheetEnvironment.LaunchObjects) -> some View {
        SheetEnvironment.launched(launch).install(self)
    }

    /// `sheet(isPresented:content:)`, with the screens' objects installed
    /// over the sheet's content (`SheetEnvironment`).
    public func environmentSheet(
        isPresented: Binding<Bool>,
        onDismiss: (() -> Void)? = nil,
        @ViewBuilder content: @escaping () -> some View
    ) -> some View {
        modifier(
            EnvironmentSheet(
                presentation: .fixed(isPresented),
                onDismiss: onDismiss,
                sheet: content
            )
        )
    }

    /// Read the presentation binding in the modifier that presents the sheet.
    public func environmentSheet(
        readingPresentation: @escaping @MainActor () -> Binding<Bool>,
        @ViewBuilder content: @escaping () -> some View
    ) -> some View {
        modifier(
            EnvironmentSheet(
                presentation: .reading(readingPresentation),
                onDismiss: nil,
                sheet: content
            )
        )
    }

    /// `sheet(item:content:)`, with the screens' objects installed over the
    /// sheet's content (`SheetEnvironment`).
    public func environmentSheet<Item: Identifiable>(
        item: Binding<Item?>,
        onDismiss: (() -> Void)? = nil,
        @ViewBuilder content: @escaping (Item) -> some View
    ) -> some View {
        modifier(EnvironmentItemSheet(item: item, onDismiss: onDismiss, sheet: content))
    }
}

private struct EnvironmentSheet<Sheet: View>: ViewModifier {
    enum Presentation {
        case fixed(Binding<Bool>)
        case reading(@MainActor () -> Binding<Bool>)
    }

    let presentation: Presentation
    let onDismiss: (() -> Void)?
    let sheet: () -> Sheet

    @Environment(\.sheetEnvironment)
    private var environment
    @State
    private var window = IosSheetWindowSource()

    func body(content: Content) -> some View {
        let binding =
            switch presentation {
            case .fixed(let binding): binding
            case .reading(let read): read()
            }
        return
            content
            .background { window.anchor.allowsHitTesting(false).accessibilityHidden(true) }
            .sheet(isPresented: binding, onDismiss: onDismiss) {
                environment.install(sheet())
                    .environment(\.iosSheetPresentingWindow, window)
            }
    }
}

private struct EnvironmentItemSheet<Item: Identifiable, Sheet: View>: ViewModifier {
    let item: Binding<Item?>
    let onDismiss: (() -> Void)?
    let sheet: (Item) -> Sheet

    @Environment(\.sheetEnvironment)
    private var environment
    @State
    private var window = IosSheetWindowSource()

    func body(content: Content) -> some View {
        content
            .background { window.anchor.allowsHitTesting(false).accessibilityHidden(true) }
            .sheet(item: item, onDismiss: onDismiss) { shown in
                environment.install(sheet(shown))
                    .environment(\.iosSheetPresentingWindow, window)
            }
    }
}

/// A sheet reads the UIKit window of the screen that presents it.
@MainActor
final class IosSheetWindowSource {
    private weak var view: UIView?

    var geometry: IosSheetWindow? {
        view?.window.flatMap(IosSheetWindow.init)
    }

    fileprivate var anchor: Anchor { Anchor(source: self) }

    fileprivate struct Anchor: UIViewRepresentable {
        let source: IosSheetWindowSource

        func makeUIView(context _: Context) -> UIView {
            let view = UIView()
            source.view = view
            return view
        }

        func updateUIView(_: UIView, context _: Context) {}
    }
}
