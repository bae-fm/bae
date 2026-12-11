import BaeKit

/// A step a long call runs, as a progress line shows it: its name, and how
/// much of it is done, nil while there is nothing to count.
public protocol ProgressStep: Sendable, Equatable {
    /// What the step's title is made from: two steps with the same key have
    /// the same title, however their counts differ, so a line that follows a
    /// moving count words its title only when the key changes.
    associatedtype TitleKey: Equatable
    var titleKey: TitleKey { get }
    var title: String { get }
    var fraction: Double? { get }
}

extension BridgeOpenProgress: ProgressStep {
    public var titleKey: String { key }
    public var title: String { localizedCoreString(key) }
}

extension BridgeBootstrapStep: ProgressStep {
    public var titleKey: String {
        switch self {
        case .opening(let progress): progress.key
        case .loading(let progress): progress.key
        }
    }
    public var title: String {
        switch self {
        case .opening(let progress):
            progress.title
        case .loading(let progress):
            localizedCoreString(progress.key)
        }
    }
    public var fraction: Double? {
        switch self {
        case .opening(let progress):
            progress.fraction
        case .loading(let progress):
            progress.fraction
        }
    }
}

extension BridgeClosingProgress: ProgressStep {
    public var titleKey: String { key }
    public var title: String { localizedCoreString(key) }
    /// A close's steps count nothing.
    public var fraction: Double? { nil }
}

extension BridgeStorageSetupProgress: ProgressStep {
    public var titleKey: String { key }
    public var title: String {
        localizedCoreString(key)
    }
}

extension BridgeSetupProgress: ProgressStep {
    public var titleKey: String { key }
    public var title: String { localizedCoreString(key) }
}

extension SetupLine: ProgressStep {
    public var titleKey: String {
        switch self {
        case .step(let progress): progress.key
        case .storage(let progress): progress.key
        }
    }
    public var title: String {
        switch self {
        case .step(let progress): progress.title
        case .storage(let progress): progress.title
        }
    }
    public var fraction: Double? {
        switch self {
        case .step(let progress): progress.fraction
        case .storage(let progress): progress.fraction
        }
    }
}
