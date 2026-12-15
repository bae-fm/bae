import BaeKit
import Foundation

/// What the Storage boards show this iPhone keeping: 2.4 GB pinned, a
/// 1.2 GB cache that keeps up to 20 GB, and 260 MB of the library's own
/// records, with or without 540 MB a reset left.
enum BoardStorage {
    static let usual = storage([
        (.pinned, 2_400_000_000), (.cache, 1_200_000_000), (.library, 260_000_000),
    ])

    static let beforeReset = storage([
        (.pinned, 2_400_000_000), (.cache, 1_200_000_000), (.library, 260_000_000),
        (.beforeReset, 540_000_000),
    ])

    /// What core measures as `parts`, with the cache's choices of 1, 5, 10,
    /// 20 and 50 GB.
    private static func storage(_ parts: [(BridgeStorageKind, UInt64)]) -> BridgeDeviceStorage {
        let limit = { (choice: BridgeCacheLimitChoice, gigabytes: UInt64) in
            BridgeCacheLimit(choice: choice, bytes: gigabytes * 1_000_000_000)
        }
        let cache = parts.first { $0.0 == .cache }?.1 ?? 0
        return BridgeDeviceStorage(
            total: parts.reduce(0) { $0 + $1.1 },
            parts: parts.map { BridgeStoragePart(kind: $0.0, bytes: $0.1) },
            cache: cache,
            canClearCache: cache > 0,
            cacheLimit: limit(.gb20, 20),
            cacheLimits: [
                limit(.gb1, 1), limit(.gb5, 5), limit(.gb10, 10), limit(.gb20, 20),
                limit(.gb50, 50),
            ],
            beforeReset: parts.first { $0.0 == .beforeReset }?.1
        )
    }
}
