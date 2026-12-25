#if DEBUG
    import BaeKit

    extension BridgeStorageLocation {
        /// The S3 bucket that a fake library is recorded on.
        public static let fakeS3 = BridgeStorageLocation.s3(
            bucket: "fake-bucket",
            region: "us-east-1",
            endpoint: "https://s3.example.test",
            profile: nil
        )
    }

    extension BridgeRecordedStorage {
        /// A library recorded on an S3 bucket, with the access key `keyId`.
        public static func fakeS3(keyId: String = "AKIAFAKEKEY")
            -> BridgeRecordedStorage
        {
            BridgeRecordedStorage(
                location: .fakeS3,
                access: .s3AccessKey(accessKeyId: keyId)
            )
        }
    }
#endif
