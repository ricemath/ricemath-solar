import Dispatch
import Foundation
import RiceMathSolar
import XCTest

final class FailureCount: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    var failures: Int {
        lock.lock()
        defer { lock.unlock() }
        return count
    }
    func add() {
        lock.lock()
        count += 1
        lock.unlock()
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResults() throws {
        let want = try relativeAirMass(zenith: 45.0)
        let wantStd = try relativeAirMassPropagate(value: [45.0], stdDev: [1.0]).stdDev[0]
        let counter = FailureCount()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<2000 {
                let got = try? relativeAirMass(zenith: 45.0)
                let std = try? relativeAirMassPropagate(value: [45.0], stdDev: [1.0]).stdDev[0]
                if got != want || std != wantStd { counter.add() }
            }
        }
        XCTAssertEqual(counter.failures, 0)
    }
}
