#if DEBUG
    import BaeKit

    extension FakeSettings {
        public func deliverMembership(_ value: BridgeMembership) {
            membership = value
            for read in membershipReads.all { read.values.deliver(value) }
        }

        public func setDeviceStorage(_ storage: BridgeDeviceStorage) {
            deviceStorage = storage
            for read in storageReads.all { read.values.deliver(storage) }
        }

        public func deliverRecordedStorage(_ recorded: BridgeRecordedStorage) {
            for read in recordedStorageReads.all {
                read.values.deliver(recorded)
            }
        }

        /// The read of what this device keeps failed with `error`.
        public func failDeviceStorage(_ error: any Error) {
            for read in storageReads.all { read.values.fail(error) }
        }

        public func deliverRatingSystems(_ systems: BridgeRatingSystems) {
            ratingSystems = systems
            for read in ratingReads.all { read.values.deliver(systems) }
        }
    }
#endif
