import SwiftUI

/// What Settings → Storage's usage part draws on each platform, from what
/// core measured: the total and one segment for each kind that holds bytes,
/// in the order core lists them. A kind core leaves out is not drawn.
public struct StorageUsage: Equatable {
    public struct Segment: Equatable, Identifiable {
        public let kind: BridgeStorageKind
        public let bytes: UInt64
        /// This kind's part of the total, from 0 to 1.
        public let share: Double

        public var id: BridgeStorageKind { kind }
    }

    public let total: UInt64
    public let segments: [Segment]

    public init(_ storage: BridgeDeviceStorage) {
        total = storage.total
        segments = storage.parts.map { part in
            Segment(
                kind: part.kind,
                bytes: part.bytes,
                share: storage.total == 0
                    ? 0 : Double(part.bytes) / Double(storage.total)
            )
        }
    }
}

extension BridgeStorageKind {
    /// The accent whose selection step colors this kind, the same in both
    /// themes: blue, lime, orchid and mint keep apart for colour-blind
    /// viewers and each reaches 3:1 on the surface.
    private var accent: AccentChoice {
        switch self {
        case .pinned: .blue
        case .cache: .lime
        case .library: .orchid
        case .beforeReset: .mint
        }
    }

    public var color: Color { accent.buttonColor }

    public var title: String {
        switch self {
        case .pinned:
            String(localized: "Pinned", table: "Storage", bundle: .module)
        case .cache:
            String(localized: "Cache", table: "Storage", bundle: .module)
        case .library:
            String(localized: "Library", table: "Storage", bundle: .module)
        case .beforeReset:
            String(
                localized: "From before the reset",
                table: "Storage",
                bundle: .module
            )
        }
    }
}
