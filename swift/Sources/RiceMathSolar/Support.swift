// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the headers or the generator, then run the generator again.

import CRiceMathSolar

/// The kind of a failed call.
public enum ErrorKind: Int32, Sendable, Equatable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
}

/// The error of a failed call.
public struct SolarError: Error, Sendable, Equatable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status number of the C call.
    public let code: Int32
    /// The zero-based position of the argument, or nil.
    public let position: Int?
    /// The name of the field or the argument, or an empty text.
    public let field: String
    /// The reason in words.
    public let reason: String

    /// Makes an error for an argument that the wrapper itself refuses.
    public init(field: String, reason: String) {
        self.kind = .invalidInput
        self.code = 1
        self.position = nil
        self.field = field
        self.reason = reason
    }

    init(code: Int32, detail: rm_solar_error_detail) {
        self.kind = ErrorKind(rawValue: code & 255) ?? .unknownError
        self.code = code
        self.position = code >= 256 ? Int(code >> 8) - 1 : nil
        self.field = fixedText(detail.field)
        self.reason = fixedText(detail.reason)
    }

    public var description: String {
        "\(kind): \(field)" + (reason.isEmpty ? "" : " (\(reason))")
    }
}

func fixedText<T>(_ value: T) -> String {
    withUnsafeBytes(of: value) { raw in
        let bytes = raw.prefix { $0 != 0 }
        return String(decoding: bytes, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: rm_solar_error_detail) throws {
    if code != 0 { throw SolarError(code: code, detail: detail) }
}

func text(_ pointer: UnsafePointer<CChar>?) -> String {
    pointer.map { String(cString: $0) } ?? ""
}

/// The kind of a note of a measured result.
public enum NoteKind: Int32, Sendable, Equatable {
    case none = 0
    case nearLimit = 1
    case unavailable = 2
}

/// Returns the kind of a note. A note is the kind plus 256 times the input position plus 1.
public func noteKind(_ note: Int32) -> NoteKind {
    NoteKind(rawValue: note & 255) ?? .none
}

/// Returns the zero-based input position of a note, or nil.
public func notePosition(_ note: Int32) -> Int? {
    note >= 256 ? Int(note >> 8) - 1 : nil
}

/// The result of a call that takes arrays of values with their standard deviations.
public struct PropagateResult: Sendable, Equatable {
    /// The value of each output.
    public var value: [Double]
    /// The standard deviation of each output.
    public var stdDev: [Double]
    /// The note of each output.
    public var note: [Int32]
    /// The gradient (outputs by inputs, row-major), or nil when it was not asked for.
    public var gradient: [Double]?
}

/// Returns the version of the C library.
public func version() -> String {
    text(rm_solar_version())
}

/// Returns the kind number of a status number.
public func errorKindNumber(_ code: Int32) -> Int32 {
    rm_solar_error_kind(code)
}

/// Returns the name of the kind of a status number.
public func errorKindName(_ code: Int32) -> String {
    text(rm_solar_error_kind_name(code))
}

/// Returns the words for a note of a measured result.
public func noteText(_ note: Int32) -> String {
    text(rm_solar_note_text(note))
}

/// A number with its standard deviation (rm_measured).
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    init(_ c: rm_measured) {
        self.init(value: c.value, stdDev: c.std_dev)
    }
    var c: rm_measured {
        rm_measured(value: value, std_dev: stdDev)
    }
}

/// A number with its standard deviation (rm_measured_out).
public struct MeasuredOut: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public var note: Int32
    public init(value: Double, stdDev: Double, note: Int32 = 0) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(_ c: rm_measured_out) {
        self.init(value: c.value, stdDev: c.std_dev, note: c.note)
    }
    var c: rm_measured_out {
        rm_measured_out(value: value, std_dev: stdDev, note: note)
    }
}

/// A number with its standard deviation (rm_measured_f32).
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    init(_ c: rm_measured_f32) {
        self.init(value: c.value, stdDev: c.std_dev)
    }
    var c: rm_measured_f32 {
        rm_measured_f32(value: value, std_dev: stdDev)
    }
}

/// A number with its standard deviation (rm_measured_out_f32).
public struct MeasuredOutF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public var note: Int32
    public init(value: Float, stdDev: Float, note: Int32 = 0) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(_ c: rm_measured_out_f32) {
        self.init(value: c.value, stdDev: c.std_dev, note: c.note)
    }
    var c: rm_measured_out_f32 {
        rm_measured_out_f32(value: value, std_dev: stdDev, note: note)
    }
}
