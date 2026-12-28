import Foundation
import RiceMathSolar
import XCTest

final class ReplayTests: XCTestCase {
    /// Replays tests/data/uncertain_reference.tsv, the data of the Java ReferenceTest.
    func testUncertainReferenceRows() throws {
        let text = readText("tests/data/uncertain_reference.tsv")
        let lines = text.split(separator: "\n").map(String.init)
        XCTAssertGreaterThan(lines.count, 1, "the replay data is empty")
        var replayed = 0
        var names = Set<String>()
        var skipped = Set<String>()
        for line in lines.dropFirst() {
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            var arity = 0
            while arity < 7 && f[2 + arity] != "-" { arity += 1 }
            let value = (0..<arity).map { Double(f[2 + $0])! }
            let sigma = (0..<arity).map { Double(f[9 + $0])! }
            let want = (0..<arity).map { Double(f[16 + $0])! }
            let big = want.map { abs($0) }.max() ?? 0
            let result: PropagateResult
            do {
                result = try propagateByName(f[0], value: value, stdDev: sigma, wantGradient: true)
            } catch let error as SolarError where error.field == "name" {
                skipped.insert(f[0])
                continue
            }
            let label = "\(f[0]) point \(f[1])"
            let seam = result.note.contains {
                noteKind($0) == .nearLimit && noteText($0).contains("seam")
            }
            if !seam {
                XCTAssertTrue(close(result.stdDev[0], Double(f[23])!, floor: 0),
                              "\(label) stdDev \(result.stdDev[0]) vs \(f[23])")
                for i in 0..<arity {
                    XCTAssertTrue(close(result.gradient![i], want[i], floor: 1e-12 * big),
                                  "\(label) gradient \(i): \(result.gradient![i]) vs \(want[i])")
                }
            }
            XCTAssertEqual(result.gradient?.count, arity * result.value.count, "\(label) gradient length")
            names.insert(f[0])
            replayed += 1
        }
        XCTAssertGreaterThanOrEqual(replayed, 80, "rows replayed: \(replayed)")
        let header = readText("capi/include/ricemath_solar_uncertain.h")
        var all = Set<String>()
        for part in header.components(separatedBy: "rm_solar_") {
            if let end = part.range(of: "_propagate(") { all.insert(String(part[..<end.lowerBound])) }
        }
        for name in all.subtracting(names).sorted() {
            print("no replay data: \(name): the table of the Java test has no row for it")
        }
        for name in skipped.sorted() {
            print("no replay: \(name): the C library has no propagate call for it")
        }
        print("replay: \(replayed) rows agree, \(names.count) functions")
    }

    /// The `Float` calls agree with the `Double` calls to float precision; the data is double only.
    func testFloatAgreesWithDouble() throws {
        let d = try relativeAirMass(zenith: 40.0)
        let f = try relativeAirMass(zenith: Float(40.0))
        XCTAssertEqual(Double(f), d, accuracy: 1e-4)
        let dc = try erbs(ghi: 600.0, zenith: 40.0, dniExtra: 1361.0)
        let fc = try erbs(ghi: Float(600.0), zenith: Float(40.0), dniExtra: Float(1361.0))
        XCTAssertEqual(Double(fc.dni), dc.dni, accuracy: 1e-1)
        XCTAssertEqual(Double(fc.ghi), dc.ghi, accuracy: 1e-1)
    }

    func testMeasuredResultHasANote() throws {
        let m = try relativeAirMass(zenith: Measured(value: 40.0, stdDev: 0.5))
        XCTAssertEqual(m.value, try relativeAirMass(zenith: 40.0), accuracy: 1e-12)
        XCTAssertGreaterThan(m.stdDev, 0)
        XCTAssertEqual(noteKind(m.note), .none)
        XCTAssertEqual(noteKind(1), .nearLimit)
        XCTAssertFalse(noteText(1).isEmpty)
    }
}
