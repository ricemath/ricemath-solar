import CRiceMathSolar

/// The result of a bulk call.
public struct BulkResult<T: Sendable & Equatable>: Sendable, Equatable {
    /// One array of results for each output.
    public var outputs: [[T]]
    /// One code for each row: 0 ok, 1 invalid input, 2 no value, 3 other.
    public var rowStatus: [Int32]
}

/// The summary of the results of a bulk call.
public struct BulkSummary: Sendable, Equatable {
    public var count: UInt64
    public var failed: UInt64
    public var mean: Double
    public var stdDev: Double
    public var hasMin: Bool
    public var hasMax: Bool
    public var minRow: UInt64
    public var min: Double
    public var maxRow: UInt64
    public var max: Double
    var stateValid: UInt64
    var state: [UInt64]

    init(_ c: rm_solar_summary) {
        count = c.count
        failed = c.failed
        mean = c.mean
        stdDev = c.std_dev
        hasMin = c.has_min != 0
        hasMax = c.has_max != 0
        minRow = c.min_row
        min = c.min
        maxRow = c.max_row
        max = c.max
        stateValid = c.state_valid
        state = withUnsafeBytes(of: c.state) { Array($0.bindMemory(to: UInt64.self)) }
    }

    var c: rm_solar_summary {
        var s = rm_solar_summary()
        s.count = count
        s.failed = failed
        s.mean = mean
        s.std_dev = stdDev
        s.has_min = hasMin ? 1 : 0
        s.has_max = hasMax ? 1 : 0
        s.min_row = minRow
        s.min = min
        s.max_row = maxRow
        s.max = max
        s.state_valid = stateValid
        withUnsafeMutableBytes(of: &s.state) { raw in
            for (index, value) in state.prefix(12).enumerated() {
                raw.storeBytes(of: value, toByteOffset: index * 8, as: UInt64.self)
            }
        }
        return s
    }
}

private func withPointers<T, R>(_ arrays: [[T]], _ body: ([UnsafePointer<T>?]) -> R) -> R {
    func go(_ index: Int, _ found: [UnsafePointer<T>?]) -> R {
        if index == arrays.count { return body(found) }
        return arrays[index].withUnsafeBufferPointer { go(index + 1, found + [$0.baseAddress]) }
    }
    return go(0, [])
}

private func bulkRun<T: Numeric & Sendable & Equatable>(
    _ rows: Int, _ inputs: [[T]], _ outputCount: Int,
    _ call: ([UnsafePointer<T>?], [UInt64], [UnsafeMutablePointer<T>?], UnsafeMutablePointer<Int32>,
             inout rm_solar_error_detail) -> Int32
) throws -> BulkResult<T> {
    let lengths = inputs.map { UInt64($0.count) }
    var flat = [T](repeating: 0, count: rows * outputCount)
    var status = [Int32](repeating: 0, count: rows)
    var detail = rm_solar_error_detail()
    let code: Int32 = withPointers(inputs) { ins in
        flat.withUnsafeMutableBufferPointer { buffer in
            let outs: [UnsafeMutablePointer<T>?] = (0..<outputCount).map { index in
                buffer.baseAddress.map { $0 + index * rows }
            }
            return status.withUnsafeMutableBufferPointer { call(ins, lengths, outs, $0.baseAddress!, &detail) }
        }
    }
    try check(code, detail)
    let outputs = (0..<outputCount).map { Array(flat[($0 * rows)..<(($0 + 1) * rows)]) }
    return BulkResult(outputs: outputs, rowStatus: status)
}

private func statsStruct(_ firstRow: UInt64) -> rm_solar_bulk_stats {
    var stats = rm_solar_bulk_stats()
    stats.size = UInt64(MemoryLayout<rm_solar_bulk_stats>.size)
    stats.parts = 1
    stats.first_row = firstRow
    return stats
}

/// Finds the number of a bulk function from the name of the plain function.
public func bulkFunctionID(_ name: String) throws -> UInt32 {
    var out: UInt32 = 0
    var detail = rm_solar_error_detail()
    let code = rm_solar_bulk_function_id(name, &out, &detail)
    try check(code, detail)
    return out
}

/// Runs one function on many rows (calls `rm_solar_bulk_call`).
/// Each input has `rows` numbers, or one number that is used for every row.
public func bulkCall(function: UInt32, rows: Int, inputs: [[Double]],
                     outputCount: Int = 1) throws -> BulkResult<Double> {
    try bulkRun(rows, inputs, outputCount) { ins, lengths, outs, status, detail in
        rm_solar_bulk_call(function, UInt64(rows), ins, lengths, outs, status, &detail)
    }
}

/// Runs one function on many rows of `Float` (calls `rm_solar_bulk_call_f32`).
public func bulkCall(function: UInt32, rows: Int, inputs: [[Float]],
                     outputCount: Int = 1) throws -> BulkResult<Float> {
    try bulkRun(rows, inputs, outputCount) { ins, lengths, outs, status, detail in
        rm_solar_bulk_call_f32(function, UInt64(rows), ins, lengths, outs, status, &detail)
    }
}

/// Runs one function on many rows and also gives a summary (calls `rm_solar_bulk_call_stats`).
public func bulkCallStats(function: UInt32, rows: Int, inputs: [[Double]], outputCount: Int = 1,
                          firstRow: UInt64 = 0) throws -> (BulkResult<Double>, BulkSummary) {
    var stats = statsStruct(firstRow)
    let result = try bulkRun(rows, inputs, outputCount) { ins, lengths, outs, status, detail in
        rm_solar_bulk_call_stats(function, UInt64(rows), ins, lengths, outs, status, &stats, &detail)
    }
    return (result, BulkSummary(stats.summary))
}

/// Runs one function on many rows of `Float` and also gives a summary
/// (calls `rm_solar_bulk_call_stats_f32`).
public func bulkCallStats(function: UInt32, rows: Int, inputs: [[Float]], outputCount: Int = 1,
                          firstRow: UInt64 = 0) throws -> (BulkResult<Float>, BulkSummary) {
    var stats = statsStruct(firstRow)
    let result = try bulkRun(rows, inputs, outputCount) { ins, lengths, outs, status, detail in
        rm_solar_bulk_call_stats_f32(function, UInt64(rows), ins, lengths, outs, status, &stats,
                                     &detail)
    }
    return (result, BulkSummary(stats.summary))
}

/// Adds the summary `source` to the summary `target` (calls `rm_solar_bulk_stats_merge`).
public func bulkStatsMerge(target: inout BulkSummary, source: BulkSummary) throws {
    var dst = statsStruct(0)
    var src = statsStruct(0)
    dst.summary = target.c
    src.summary = source.c
    var detail = rm_solar_error_detail()
    let code = rm_solar_bulk_stats_merge(&dst, &src, &detail)
    try check(code, detail)
    target = BulkSummary(dst.summary)
}
