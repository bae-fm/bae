#if DEBUG
    import Foundation

    /// The file a UI test reads line by line: each line is one JSON object,
    /// written as the app's recorder and event writer append it.
    enum JSONLines {
        /// Appends `object` to `file` as one line, creating the file when it
        /// does not exist; throws what stopped the write.
        static func append(_ object: [String: Any], to file: URL) throws {
            var line = try JSONSerialization.data(
                withJSONObject: object,
                options: [.sortedKeys]
            )
            line.append(10)
            if !FileManager.default.fileExists(atPath: file.path) {
                try line.write(to: file)
                return
            }
            let handle = try FileHandle(forWritingTo: file)
            defer { try? handle.close() }
            try handle.seekToEnd()
            try handle.write(contentsOf: line)
        }
    }
#endif
