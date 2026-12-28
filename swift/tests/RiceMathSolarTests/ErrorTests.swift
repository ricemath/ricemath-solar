import RiceMathSolar
import XCTest

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try relativeAirMass(zenith: -1.0)) { error in
            guard let e = error as? SolarError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "zenith")
            XCTAssertEqual(e.position, 0)
        }
    }

    func testSecondArgumentPosition() {
        XCTAssertThrowsError(try absoluteAirMass(relativeAirMass: 1.0, pressure: -5.0)) { error in
            XCTAssertEqual((error as? SolarError)?.position, 1)
        }
    }

    func testFloatFormThrows() {
        XCTAssertThrowsError(try relativeAirMass(zenith: Float(-1.0))) { error in
            XCTAssertEqual((error as? SolarError)?.kind, .invalidInput)
        }
    }

    func testWrapperRefusesAWrongArrayLength() {
        XCTAssertThrowsError(try sapmIam(aoi: 30.0, b: [1.0, 2.0])) { error in
            XCTAssertEqual((error as? SolarError)?.field, "b")
        }
        XCTAssertThrowsError(try relativeAirMassPropagate(value: [1.0, 2.0], stdDev: [0.1])) {
            XCTAssertEqual(($0 as? SolarError)?.field, "value")
        }
        XCTAssertThrowsError(try propagateByName("no_such_function", value: [], stdDev: []))
    }

    func testBadStandardDeviationNamesStdDev() {
        XCTAssertThrowsError(try relativeAirMassPropagate(value: [40.0], stdDev: [-1.0])) {
            XCTAssertEqual(($0 as? SolarError)?.field, "std_dev")
        }
    }

    func testBulkErrors() throws {
        XCTAssertThrowsError(try bulkFunctionID("no_such_function")) { error in
            XCTAssertEqual((error as? SolarError)?.kind, .invalidInput)
        }
        let id = try bulkFunctionID("relative_air_mass")
        let result = try bulkCall(function: id, rows: 3, inputs: [[30.0, -1.0, 60.0]])
        XCTAssertEqual(result.rowStatus, [0, 1, 0])
        XCTAssertTrue(result.outputs[0][1].isNaN)
        XCTAssertThrowsError(try bulkCall(function: id, rows: 3, inputs: [[30.0, 40.0]]))
    }

    func testBulkMatchesPlainCalls() throws {
        let id = try bulkFunctionID("relative_air_mass")
        let (result, summary) = try bulkCallStats(function: id, rows: 2, inputs: [[30.0, 60.0]])
        XCTAssertEqual(result.outputs[0][1], try relativeAirMass(zenith: 60.0))
        XCTAssertEqual(summary.count, 2)
        var total = summary
        try bulkStatsMerge(target: &total, source: summary)
        XCTAssertEqual(total.count, 4)
        let single = try bulkCall(function: id, rows: 1, inputs: [[Float(30.0)]])
        XCTAssertEqual(single.rowStatus, [0])
    }

    func testStructsAndStrings() throws {
        let site = Site(latitude: 40.0, longitude: -105.0, elevation: 1600.0, pressure: 835.0,
                        temperature: 15.0, atmosphericRefraction: 0.5667)
        let jd = try julianDay(year: 2026, month: 6, day: 21.5)
        let position = try solarPosition(jd: jd, deltaT: 69.0, site: site)
        XCTAssertTrue(position.zenith > 0 && position.zenith < 180)
        XCTAssertFalse(version().isEmpty)
        XCTAssertEqual(errorKindName(0x101), "invalid_input")
        XCTAssertThrowsError(try tableIam(aoi: 10.0, angles: [0.0, 90.0], values: [1.0]))
    }
}
