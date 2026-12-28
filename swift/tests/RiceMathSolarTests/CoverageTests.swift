import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// The C function names of the headers, read when the test runs.
    func headerNames() -> Set<String> {
        var names = Set<String>()
        let pattern = try! NSRegularExpression(pattern: "\\b(rm_solar_\\w+)\\(")
        for header in listFiles("capi/include", suffix: ".h") {
            let text = readText("capi/include/" + header)
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                names.insert(String(text[Range(match.range(at: 1), in: text)!]))
            }
        }
        return names
    }

    func testEveryHeaderFunctionHasACallOrAReason() {
        let names = headerNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")
        var sources = ""
        for file in listFiles("swift/Sources/RiceMathSolar", suffix: ".swift") {
            sources += readText("swift/Sources/RiceMathSolar/" + file)
        }
        XCTAssertFalse(sources.isEmpty, "no wrapper source was found")
        var reasons = [String: String]()
        for line in readText("swift/not-in-this-package.tsv").split(separator: "\n") {
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "bad line in not-in-this-package.tsv: \(line)")
            if parts.count == 2 { reasons[parts[0]] = parts[1] }
        }
        for name in names.sorted() {
            let called = sources.contains(name + "(")
            let listed = reasons[name] != nil || reasons[String(name.dropFirst(9))] != nil
            XCTAssertTrue(called || listed,
                          "\(name) has no Swift call and no line in not-in-this-package.tsv")
        }
        for name in reasons.keys {
            XCTAssertTrue(names.contains("rm_solar_" + name) || names.contains(name),
                          "not-in-this-package.tsv names an unknown function: \(name)")
        }
        print("coverage: \(names.count) C functions read, \(reasons.count) listed with a reason")
    }

    func testGeneratedFilesAreMarked() {
        let files = listFiles("swift/Sources/RiceMathSolar", suffix: ".swift")
        XCTAssertFalse(files.isEmpty, "no wrapper source was found")
        for file in files where file != "Bulk.swift" {
            let text = readText("swift/Sources/RiceMathSolar/" + file)
            let head = text.split(separator: "\n").prefix(3)
            XCTAssertTrue(head.contains { $0.contains("DO NOT EDIT") }, "\(file) has no DO NOT EDIT")
        }
    }
}
