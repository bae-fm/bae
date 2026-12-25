#if DEBUG
    import BaeKit
    import Foundation

    extension BridgeDay {
        /// The moment of `hour` and `minute` on this day in the device's
        /// calendar.
        func date(hour: Int, minute: Int) -> Date {
            guard
                let date = Calendar.current.date(
                    from: DateComponents(
                        year: Int(year),
                        month: Int(month),
                        day: Int(day),
                        hour: hour,
                        minute: minute
                    )
                )
            else {
                preconditionFailure("the device's calendar holds \(self)")
            }
            return date
        }
    }
#endif
