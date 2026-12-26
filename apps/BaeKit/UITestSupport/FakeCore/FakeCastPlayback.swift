#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The receivers and destination of playback in the fake library.
    final class FakeCastPlayback: @unchecked Sendable {
        private let line: OwedAnswers
        private let playbackValues: FakePlaybackValues
        private let receivers = Recorded<[BridgeListedCastReceiver]?>(nil)
        private let receiverReads = CallLog<FakeCastReceivers>()
        private let listsNothingReads = CallLog<FakeCastListsNothing>()
        /// How many times casting stopped, which ends a cast still connecting.
        private let stops = Recorded(0)
        /// The codes each receiver asks for while a cast to it connects, in
        /// order, keyed by the receiver's id.
        private let codeRequests =
            Recorded<[String: [BridgeAirPlayCodeRequest]]>([:])
        /// The codes the person entered for those requests, in order.
        let codesEntered = CallLog<String>()
        /// The ids of the receivers whose owner decides whether to accept a
        /// cast.
        private let ownerDecides = Recorded<Set<String>>([])
        /// Why every receiver refuses a cast, once a test gives it.
        private let refusal = Recorded<BridgeError?>(nil)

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

        /// Core finds `listed` while the app listens.
        func findReceivers(_ listed: [BridgeListedCastReceiver]) {
            seedReceivers(listed)
            for read in receiverReads.all { read.owe(listed) }
            for read in listsNothingReads.all { read.owe(listed.isEmpty) }
        }

        func seedCodeRequests(
            _ requests: [BridgeAirPlayCodeRequest],
            of deviceId: String
        ) {
            codeRequests.change { $0[deviceId] = requests }
        }

        func seedOwnerDecision(of deviceId: String) {
            ownerDecides.change { _ = $0.insert(deviceId) }
        }

        func seedRefusal(_ error: BridgeError) {
            refusal.change { $0 = error }
        }

        func owePlaybackIfCasting() {
            if let active = receivers.value?.first(where: \.isCasting) {
                oweCastPlayback(.on(device: active.receiver))
            }
        }

        func startCastDiscovery(asker: BridgeBrowsingFor) {
            line.record(.startCastDiscovery, "\(asker)")
        }

        func stopCastDiscovery(asker: BridgeBrowsingFor) {
            line.record(.stopCastDiscovery, "\(asker)")
        }

        func stopCasting() {
            line.record(.stopCasting)
            stopCurrentCast()
        }

        func setCastEnabled(enabled: Bool) async throws {
            try await line.cancellableWrite(.setCastEnabled, "\(enabled)") {
                onCastEnabled(enabled)
                if !enabled { stopCurrentCast() }
            }
        }

        func setCastTranscodeFormat(
            format: BridgeCastTranscodeFormat
        )
            async throws
        {
            try await line.cancellableWrite(
                .setCastTranscodeFormat,
                "\(format)"
            ) {
                onCastTranscodeFormat(format)
            }
        }

        func subscribeCastPickerListsNothing()
            -> CastPickerListsNothingSubscription
        {
            let read = FakeCastListsNothing(
                line: line,
                listsNothing: receivers.value?.isEmpty
            )
            listsNothingReads.record(read)
            return read
        }

        func subscribeCastReceivers()
            -> CastReceiversSubscription
        {
            let read = FakeCastReceivers(
                line: line,
                receivers: receivers.value
            )
            receiverReads.record(read)
            return read
        }

        /// Asks `prompt` for each code the receiver wants, each request on a
        /// turn of the line, then waits in the line to cast to it. A receiver
        /// whose owner decides first says so on a turn of the line, and holds
        /// the cast until the line's turn `receiverDecision`.
        func castTo(
            deviceId: String,
            prompt: any AirPlayCodePromptCallback
        ) async throws {
            let stopsAtStart = stops.value
            if ownerDecides.value.contains(deviceId) {
                try await line.waitToSend(
                    PlaybackCommand.castTo.rawValue,
                    deviceId
                )
                await prompt.ownerDeciding(deciding: true)
                try await line.waitToSend("receiverDecision", deviceId)
                await prompt.ownerDeciding(deciding: false)
            }
            for request in codeRequests.value[deviceId] ?? [] {
                try await line.waitToSend(
                    PlaybackCommand.castTo.rawValue,
                    deviceId
                )
                let answer = await prompt.code(request: request)
                try Task.checkCancellation()
                switch answer {
                case .entered(let code): codesEntered.record(code)
                case .cancelled: throw BridgeError.Cancelled
                }
            }
            try await line.cancellableWrite(.castTo, deviceId) {
                guard stops.value == stopsAtStart else {
                    throw BridgeError.Cancelled
                }
                if let refused = refusal.value { throw refused }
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
            stops.change { $0 += 1 }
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
