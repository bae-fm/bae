import BaeKit
import BaeKitStore
import Foundation

/// Tells core the language the app is shown in, so the library orders titles,
/// artists and composers as readers of that language expect: at launch, and
/// again whenever the system's language or region settings change. Core
/// writes the new order whole or not at all and a language it already has
/// costs nothing, so each notification is simply passed on.
@MainActor
public final class SortLanguage {
    private let set: @Sendable (_ tag: String) async throws -> Void
    private let languages: () -> [String]
    private let showError: @MainActor (Error) -> Void
    /// Where each send counts.
    private let unanswered: UnansweredCount?

    public init(
        set: @escaping @Sendable (String) async throws -> Void,
        languages: @escaping () -> [String] = { Locale.preferredLanguages },
        counting unanswered: UnansweredCount?,
        showError: @escaping @MainActor (Error) -> Void
    ) {
        self.unanswered = unanswered
        self.set = set
        self.languages = languages
        self.showError = showError
    }

    public convenience init(
        handle: any AppHandleProtocol,
        counting unanswered: UnansweredCount?,
        showError: @escaping @MainActor (Error) -> Void
    ) {
        self.init(
            set: { try await handle.settings().setSortLanguage(tag: $0) },
            counting: unanswered,
            showError: showError
        )
    }

    /// Apply the language now and after each change of the system's.
    public func start() {
        apply()
        // The center keeps the observer for the app's life, as this object is.
        NotificationCenter.default.addObserver(
            forName: NSLocale.currentLocaleDidChangeNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.apply() }
        }
    }

    /// The first language the person prefers; `und`, the root order, when the
    /// system lists none.
    var tag: String {
        languages().first ?? "und"
    }

    private func apply() {
        let tag = tag
        let set = set
        let showError = showError
        UnansweredCommand.task(counting: unanswered) {
            do { try await set(tag) }
            catch { showError(error) }
        }
    }
}
