#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The add-device pairings the app started, each with its own id and read
    /// of its status.
    final class FakeAddDevicePairings: Sendable {
        private let line: OwedAnswers
        private let started = Recorded(0)
        private let reads =
            CallLog<(pairing: String, read: FakeAddDeviceStatus)>()
        /// Each new device's request delivered so far, with the pairing whose
        /// read got it.
        private let requests =
            CallLog<(request: BridgeAddDeviceRequest, pairing: String)>()

        init(line: OwedAnswers) {
            self.line = line
        }

        /// A new pairing, whose id counts the pairings started so far.
        func start() -> BridgeAddDevice {
            let number = started.change { started in
                started += 1
                return started
            }
            return BridgeAddDevice(
                id: "\(number)",
                code: "PAIR-CODE",
                qrText: "PAIR-CODE"
            )
        }

        /// A new read of the status of the pairing `pairing`.
        func follow(_ pairing: String) -> FakeAddDeviceStatus {
            let read = FakeAddDeviceStatus(line: line, pairing: pairing)
            reads.record((pairing, read))
            return read
        }

        func deliver(_ status: BridgeAddDeviceStatus, to pairing: String) {
            if case .waiting(let request?) = status {
                requests.record((request, pairing))
            }
            read(of: pairing).values.deliver(status)
        }

        func fail(_ error: any Error, of pairing: String) {
            read(of: pairing).values.fail(error)
        }

        /// Takes the call `name`, the person's answer to `request`, and owes
        /// `status` to the read of the pairing that the request came to.
        func answer(
            _ name: String,
            to request: BridgeAddDeviceRequest,
            moving status: BridgeAddDeviceStatus
        ) async throws {
            guard
                let pairing = requests.all
                    .first(where: { $0.request === request })?
                    .pairing
            else {
                throw line.fail(
                    "\(name) got a request that no pairing was given"
                )
            }
            try await line.cancellableWrite(name, pairing) { [self] in
                read(of: pairing).values.owe(status)
            }
        }

        private func read(of pairing: String) -> FakeAddDeviceStatus {
            guard
                let followed = reads.all.first(where: { $0.pairing == pairing })
            else {
                preconditionFailure(
                    "The app doesn't follow the pairing \(pairing)"
                )
            }
            return followed.read
        }
    }
#endif
