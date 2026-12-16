#if DEBUG
    import BaeKit

    /// The settings states the screens' tests give the fake core, as core
    /// sends them.
    extension BridgeRecordedStorage {
        /// A library recorded on an S3 bucket, with the access key `keyId`.
        public static func fakeS3(keyId: String = "AKIAFAKEKEY")
            -> BridgeRecordedStorage
        {
            BridgeRecordedStorage(
                location: .s3(
                    bucket: "fake-bucket",
                    region: "us-east-1",
                    endpoint: "https://s3.example.test",
                    profile: nil
                ),
                access: .s3AccessKey(accessKeyId: keyId)
            )
        }
    }

    extension BridgeRestoreCodeShare {
        /// A restore code of two groups, masked to its first group and its
        /// last.
        public static let fake = BridgeRestoreCodeShare(
            code: "CVR1 UJZD EGXD 3MNB",
            maskedGroups: ["CVR1", "••••", "••••", "3MNB"],
            qrText: "CVR1UJZDEGXD3MNB"
        )
    }

    extension BridgeDeviceStorage {
        /// This device keeping 2.4 GB pinned, a 1.2 GB cache that keeps up to
        /// 20 GB and 260 MB of the library's records, with the cache's five
        /// choices.
        public static func fakeUsual() -> BridgeDeviceStorage {
            let limit = { (choice: BridgeCacheLimitChoice, gigabytes: UInt64) in
                BridgeCacheLimit(
                    choice: choice,
                    bytes: gigabytes * 1_000_000_000
                )
            }
            let parts: [(BridgeStorageKind, UInt64)] = [
                (.pinned, 2_400_000_000), (.cache, 1_200_000_000),
                (.library, 260_000_000),
            ]
            return BridgeDeviceStorage(
                total: parts.reduce(0) { $0 + $1.1 },
                parts: parts.map { BridgeStoragePart(kind: $0.0, bytes: $0.1) },
                cache: 1_200_000_000,
                canClearCache: true,
                cacheLimit: limit(.gb20, 20),
                cacheLimits: [
                    limit(.gb1, 1), limit(.gb5, 5), limit(.gb10, 10),
                    limit(.gb20, 20),
                    limit(.gb50, 50),
                ],
                beforeReset: nil
            )
        }
    }

    extension BridgeRatingSystems {
        /// Stars for albums and Heart for tracks.
        public static func fake(canChange: Bool) -> BridgeRatingSystems {
            BridgeRatingSystems(
                albums: .stars,
                tracks: .heart,
                canChange: canChange
            )
        }
    }
#endif
