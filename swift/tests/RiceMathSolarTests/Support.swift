import Foundation
import XCTest

/// The root of the repository, found from the path of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Reads a text file of the repository; a missing file is a failure.
func readText(_ relative: String, file: StaticString = #filePath, line: UInt = #line) -> String {
    let url = repositoryRoot.appendingPathComponent(relative)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        XCTFail("cannot read \(relative)", file: file, line: line)
        return ""
    }
    return text
}

/// Lists the files of a folder of the repository with a suffix.
func listFiles(_ relative: String, suffix: String) -> [String] {
    let url = repositoryRoot.appendingPathComponent(relative)
    let names = (try? FileManager.default.contentsOfDirectory(atPath: url.path)) ?? []
    return names.filter { $0.hasSuffix(suffix) }.sorted()
}

/// The comparison of the Java test: equal, or within 1e-9 relative, or within a floor.
func close(_ got: Double, _ want: Double, floor: Double) -> Bool {
    got == want || abs(got - want) <= 1e-9 * abs(want) || abs(got - want) <= floor
}
