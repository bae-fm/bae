#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The receivers and destination of playback in the fake library.
    final class FakeCastPlayback: @unchecked Sendable {
        private let line: OwedAnswers
        private let playbackValues: FakePlaybackValues
        private let receivers = Recorded<[BridgeListedCastReceiver]?>(nil)
        private let receiverReads = CallLog<FakeCastReceivers>()

        private let onCastEnabled: @Sendable (Bool) -> Void
        private let onCastTranscodeFormat:
            @Sendable (BridgeCastTranscodeFormat)
                -> Void

        init(
            line: OwedAnswers,
            playbackValues: FakePlaybackValues,
            onCastEnabled: @escaping @Sendable (Bool) -> Void,
            onCastTranscodeFormat:
                @escaping @Sendable (BridgeCastTranscodeFormat)
                -> Void
        ) {
            self.line = line
            self.playbackValues = playbackValues
            self.onCastEnabled = onCastEnabled
            self.onCastTranscodeFormat = onCastTranscodeFormat
        }

        func seedReceivers(_ listed: [BridgeListedCastReceiver]?) {
            receivers.change { $0 = listed }
        }

        func owePlaybackIfCasting() {
            if let active = receivers.value?.first(where: \.isCasting) {
                oweCastPlayback(.on(device: active.receiver))
            }
        }

        func startCastDiscovery(asker: BridgeBrowsingFor) {
            line.record("startCastDiscovery", "\(asker)")
        }

        func stopCastDiscovery(asker: BridgeBrowsingFor) {
            line.record("stopCastDiscovery", "\(asker)")
        }

        func stopCasting() {
            line.record("stopCasting")
            stopCurrentCast()
        }

        func setCastEnabled(enabled: Bool) async throws {
            try await line.call("setCastEnabled", "\(enabled)") {}
            onCastEnabled(enabled)
            if !enabled { stopCurrentCast() }
        }

        func setCastTranscodeFormat(
            format: BridgeCastTranscodeFormat
        )
            async throws
        {
            try await line.call("setCastTranscodeFormat", "\(format)") {}
            onCastTranscodeFormat(format)
        }

        func subscribeCastPickerListsNothing()
            -> CastPickerListsNothingSubscription
        {
            guard let listed = receivers.value else {
                return NoCastPickerListsNothing()
            }
            return FakeCastListsNothing(
                line: line,
                listsNothing: listed.isEmpty
            )
        }

        func subscribeCastReceivers()
            -> CastReceiversSubscription
        {
            guard let listed = receivers.value else { return NoCastReceivers() }
            let read = FakeCastReceivers(line: line, receivers: listed)
            receiverReads.record(read)
            return read
        }

        func castTo(deviceId: String) async throws {
            try await line.call("castTo", deviceId) {
                try receivers.change { current in
                    guard var listed = current,
                        let index = listed.firstIndex(where: {
                            $0.receiver.id == deviceId
                        })
                    else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail: "no such Cast device"
                        )
                    }
                    for receiver in listed.indices {
                        listed[receiver].isCasting = receiver == index
                    }
                    current = listed
                    for read in receiverReads.all { read.owe(listed) }
                    oweCastPlayback(.on(device: listed[index].receiver))
                }
            }
        }

        private func stopCurrentCast() {
            receivers.change { current in
                guard var listed = current,
                    let index = listed.firstIndex(where: \.isCasting)
                else { return }
                listed[index].isCasting = false
                current = listed
                for read in receiverReads.all { read.owe(listed) }
                oweCastPlayback(.local)
            }
        }

        private func oweCastPlayback(_ destination: BridgeRemotePlayback) {
            playbackValues.owe(
                BridgePlaybackValues(
                    state: .stopped,
                    volume: 1,
                    isMuted: false,
                    remote: destination,
                    failure: nil
                )
            )
        }
    }
#endif
