#if DEBUG
    import BaeKit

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
#endif
