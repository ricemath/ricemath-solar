// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the headers or the generator, then run the generator again.

import CRiceMathSolar

/// Calls `rm_solar_cos_angle_of_incidence_propagate`: 4 inputs, 1 outputs.
public func cosAngleOfIncidencePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 4)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 4)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_cos_angle_of_incidence_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_relative_air_mass_propagate`: 1 inputs, 1 outputs.
public func relativeAirMassPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 1)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 1)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_relative_air_mass_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_absolute_air_mass_propagate`: 2 inputs, 1 outputs.
public func absoluteAirMassPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 2)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 2)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_absolute_air_mass_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_extraterrestrial_irradiance_propagate`: 2 inputs, 1 outputs.
public func extraterrestrialIrradiancePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 2)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 2)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_extraterrestrial_irradiance_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_haurwitz_ghi_propagate`: 1 inputs, 1 outputs.
public func haurwitzGhiPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 1)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 1)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_haurwitz_ghi_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_ineichen_perez_propagate`: 5 inputs, 3 outputs.
public func ineichenPerezPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 5)
    var outValue = [Double](repeating: 0, count: 3)
    var outStd = [Double](repeating: 0, count: 3)
    var outNote = [Int32](repeating: 0, count: 3)
    var grad = [Double](repeating: 0, count: 15)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_ineichen_perez_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_clearness_index_propagate`: 3 inputs, 1 outputs.
public func clearnessIndexPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_clearness_index_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_erbs_diffuse_fraction_propagate`: 1 inputs, 1 outputs.
public func erbsDiffuseFractionPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 1)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 1)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_erbs_diffuse_fraction_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_erbs_propagate`: 3 inputs, 3 outputs.
public func erbsPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 3)
    var outStd = [Double](repeating: 0, count: 3)
    var outNote = [Int32](repeating: 0, count: 3)
    var grad = [Double](repeating: 0, count: 9)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_erbs_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_isotropic_sky_diffuse_propagate`: 2 inputs, 1 outputs.
public func isotropicSkyDiffusePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 2)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 2)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_isotropic_sky_diffuse_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_ground_diffuse_propagate`: 3 inputs, 1 outputs.
public func groundDiffusePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_ground_diffuse_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_beam_component_propagate`: 5 inputs, 1 outputs.
public func beamComponentPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 5)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 5)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_beam_component_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_hay_davies_sky_diffuse_propagate`: 7 inputs, 1 outputs.
public func hayDaviesSkyDiffusePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 7)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 7)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_hay_davies_sky_diffuse_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_ashrae_iam_propagate`: 2 inputs, 1 outputs.
public func ashraeIamPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 2)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 2)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_ashrae_iam_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_martin_ruiz_iam_propagate`: 2 inputs, 1 outputs.
public func martinRuizIamPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 2)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 2)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_martin_ruiz_iam_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_physical_iam_propagate`: 4 inputs, 1 outputs.
public func physicalIamPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 4)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 4)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_physical_iam_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_sandia_module_temperature_propagate`: 5 inputs, 1 outputs.
public func sandiaModuleTemperaturePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 5)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 5)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_sandia_module_temperature_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_sandia_cell_temperature_propagate`: 6 inputs, 1 outputs.
public func sandiaCellTemperaturePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 6)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 6)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_sandia_cell_temperature_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_faiman_temperature_propagate`: 5 inputs, 1 outputs.
public func faimanTemperaturePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 5)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 5)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_faiman_temperature_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_pvsyst_temperature_propagate`: 7 inputs, 1 outputs.
public func pvsystTemperaturePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 7)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 7)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_pvsyst_temperature_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_delta_t_propagate`: 1 inputs, 1 outputs.
public func deltaTPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 1)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 1)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_delta_t_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_ross_temperature_propagate`: 3 inputs, 1 outputs.
public func rossTemperaturePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_ross_temperature_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_noct_simple_temperature_propagate`: 5 inputs, 1 outputs.
public func noctSimpleTemperaturePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 5)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 5)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_noct_simple_temperature_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_generic_linear_temperature_propagate`: 7 inputs, 1 outputs.
public func genericLinearTemperaturePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 7)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 7)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_generic_linear_temperature_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_boland_diffuse_fraction_propagate`: 3 inputs, 1 outputs.
public func bolandDiffuseFractionPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_boland_diffuse_fraction_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_boland_propagate`: 5 inputs, 3 outputs.
public func bolandPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 5)
    var outValue = [Double](repeating: 0, count: 3)
    var outStd = [Double](repeating: 0, count: 3)
    var outNote = [Int32](repeating: 0, count: 3)
    var grad = [Double](repeating: 0, count: 15)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_boland_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_orgill_hollands_diffuse_fraction_propagate`: 1 inputs, 1 outputs.
public func orgillHollandsDiffuseFractionPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 1)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 1)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_orgill_hollands_diffuse_fraction_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_orgill_hollands_propagate`: 3 inputs, 3 outputs.
public func orgillHollandsPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 3)
    var outStd = [Double](repeating: 0, count: 3)
    var outNote = [Int32](repeating: 0, count: 3)
    var grad = [Double](repeating: 0, count: 9)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_orgill_hollands_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_closure_dni_propagate`: 3 inputs, 1 outputs.
public func closureDniPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_closure_dni_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_closure_ghi_propagate`: 3 inputs, 1 outputs.
public func closureGhiPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_closure_ghi_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_closure_dhi_propagate`: 3 inputs, 1 outputs.
public func closureDhiPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_closure_dhi_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_clearsky_index_propagate`: 3 inputs, 1 outputs.
public func clearskyIndexPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_clearsky_index_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_tracker_ideal_rotation_propagate`: 4 inputs, 1 outputs.
public func trackerIdealRotationPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 4)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 4)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_tracker_ideal_rotation_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_profile_angle_propagate`: 3 inputs, 1 outputs.
public func profileAnglePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_profile_angle_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_masking_angle_propagate`: 3 inputs, 1 outputs.
public func maskingAnglePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_masking_angle_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_row_shaded_fraction_propagate`: 3 inputs, 1 outputs.
public func rowShadedFractionPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_row_shaded_fraction_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_masked_sky_view_factor_propagate`: 2 inputs, 1 outputs.
public func maskedSkyViewFactorPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 2)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 2)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_masked_sky_view_factor_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_schlick_iam_propagate`: 1 inputs, 1 outputs.
public func schlickIamPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 1)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 1)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_schlick_iam_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_hour_angle_propagate`: 3 inputs, 1 outputs.
public func hourAnglePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_hour_angle_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_sunset_hour_angle_propagate`: 2 inputs, 1 outputs.
public func sunsetHourAnglePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 2)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 2)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_sunset_hour_angle_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_daily_extraterrestrial_horizontal_propagate`: 3 inputs, 1 outputs.
public func dailyExtraterrestrialHorizontalPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 3)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_daily_extraterrestrial_horizontal_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_reindl_sky_diffuse_propagate`: 8 inputs, 1 outputs.
public func reindlSkyDiffusePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 8)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 8)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_reindl_sky_diffuse_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_perez_sky_diffuse_propagate`: 8 inputs, 1 outputs.
public func perezSkyDiffusePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 8)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 8)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_perez_sky_diffuse_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_klucher_sky_diffuse_propagate`: 6 inputs, 1 outputs.
public func klucherSkyDiffusePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 6)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 6)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_klucher_sky_diffuse_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_king_sky_diffuse_propagate`: 4 inputs, 1 outputs.
public func kingSkyDiffusePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 4)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 4)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_king_sky_diffuse_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_unix_to_julian_day_propagate`: 1 inputs, 1 outputs.
public func unixToJulianDayPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 1)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 1)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_unix_to_julian_day_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_spa_geocentric_propagate`: 2 inputs, 11 outputs.
public func spaGeocentricPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 2)
    var outValue = [Double](repeating: 0, count: 11)
    var outStd = [Double](repeating: 0, count: 11)
    var outNote = [Int32](repeating: 0, count: 11)
    var grad = [Double](repeating: 0, count: 22)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_spa_geocentric_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_solar_position_propagate`: 8 inputs, 7 outputs.
public func solarPositionPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 8)
    var outValue = [Double](repeating: 0, count: 7)
    var outStd = [Double](repeating: 0, count: 7)
    var outNote = [Int32](repeating: 0, count: 7)
    var grad = [Double](repeating: 0, count: 56)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_solar_position_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_spa_topocentric_propagate`: 17 inputs, 7 outputs.
public func spaTopocentricPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 17)
    var outValue = [Double](repeating: 0, count: 7)
    var outStd = [Double](repeating: 0, count: 7)
    var outNote = [Int32](repeating: 0, count: 7)
    var grad = [Double](repeating: 0, count: 119)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_spa_topocentric_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_sun_rise_transit_set_propagate`: 8 inputs, 3 outputs.
public func sunRiseTransitSetPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 8)
    var outValue = [Double](repeating: 0, count: 3)
    var outStd = [Double](repeating: 0, count: 3)
    var outNote = [Int32](repeating: 0, count: 3)
    var grad = [Double](repeating: 0, count: 24)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_sun_rise_transit_set_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_analytic_sun_position_propagate`: 3 inputs, 2 outputs.
public func analyticSunPositionPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 2)
    var outStd = [Double](repeating: 0, count: 2)
    var outNote = [Int32](repeating: 0, count: 2)
    var grad = [Double](repeating: 0, count: 6)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_analytic_sun_position_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_tracker_rotation_propagate`: 6 inputs, 1 outputs.
public func trackerRotationPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, backtrack: Bool, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 6)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 6)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_tracker_rotation_propagate(value, stdDev, corr, (backtrack ? 1 : 0), &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_tracker_surface_propagate`: 3 inputs, 2 outputs.
public func trackerSurfacePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 3)
    var outValue = [Double](repeating: 0, count: 2)
    var outStd = [Double](repeating: 0, count: 2)
    var outNote = [Int32](repeating: 0, count: 2)
    var grad = [Double](repeating: 0, count: 6)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_tracker_surface_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_airmass_kasten1966_propagate`: 1 inputs, 1 outputs.
public func airmassKasten1966Propagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 1)
    var outValue = [Double](repeating: 0, count: 1)
    var outStd = [Double](repeating: 0, count: 1)
    var outNote = [Int32](repeating: 0, count: 1)
    var grad = [Double](repeating: 0, count: 1)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_airmass_kasten1966_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

/// Calls `rm_solar_perez_components_propagate`: 8 inputs, 3 outputs.
public func perezComponentsPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, wantGradient: Bool = false) throws -> PropagateResult {
    try checkPropagate(value, stdDev, corr, inputs: 8)
    var outValue = [Double](repeating: 0, count: 3)
    var outStd = [Double](repeating: 0, count: 3)
    var outNote = [Int32](repeating: 0, count: 3)
    var grad = [Double](repeating: 0, count: 24)
    var detail = rm_solar_error_detail()
    let code = grad.withUnsafeMutableBufferPointer { g in
        rm_solar_perez_components_propagate(value, stdDev, corr, &outValue, &outStd,
            &outNote, wantGradient ? g.baseAddress : nil, &detail)
    }
    try check(code, detail)
    return PropagateResult(value: outValue, stdDev: outStd, note: outNote,
        gradient: wantGradient ? grad : nil)
}

func checkPropagate(_ value: [Double], _ stdDev: [Double], _ corr: [Double]?,
                    inputs: Int) throws {
    if value.count != inputs {
        throw SolarError(field: "value", reason: "value needs \(inputs) numbers")
    }
    if stdDev.count != inputs {
        throw SolarError(field: "std_dev", reason: "std_dev needs \(inputs) numbers")
    }
    if let corr, corr.count != inputs * inputs {
        throw SolarError(field: "corr", reason: "corr needs \(inputs * inputs) numbers")
    }
}

/// Calls a propagate function by the C name of the plain function (for example `ross_temperature`).
public func propagateByName(_ name: String, value: [Double], stdDev: [Double],
                            corr: [Double]? = nil, backtrack: Bool = false,
                            wantGradient: Bool = false) throws -> PropagateResult {
    switch name {
    case "cos_angle_of_incidence":
        return try cosAngleOfIncidencePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "relative_air_mass":
        return try relativeAirMassPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "absolute_air_mass":
        return try absoluteAirMassPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "extraterrestrial_irradiance":
        return try extraterrestrialIrradiancePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "haurwitz_ghi":
        return try haurwitzGhiPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "ineichen_perez":
        return try ineichenPerezPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "clearness_index":
        return try clearnessIndexPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "erbs_diffuse_fraction":
        return try erbsDiffuseFractionPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "erbs":
        return try erbsPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "isotropic_sky_diffuse":
        return try isotropicSkyDiffusePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "ground_diffuse":
        return try groundDiffusePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "beam_component":
        return try beamComponentPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "hay_davies_sky_diffuse":
        return try hayDaviesSkyDiffusePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "ashrae_iam":
        return try ashraeIamPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "martin_ruiz_iam":
        return try martinRuizIamPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "physical_iam":
        return try physicalIamPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "sandia_module_temperature":
        return try sandiaModuleTemperaturePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "sandia_cell_temperature":
        return try sandiaCellTemperaturePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "faiman_temperature":
        return try faimanTemperaturePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "pvsyst_temperature":
        return try pvsystTemperaturePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "delta_t":
        return try deltaTPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "ross_temperature":
        return try rossTemperaturePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "noct_simple_temperature":
        return try noctSimpleTemperaturePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "generic_linear_temperature":
        return try genericLinearTemperaturePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "boland_diffuse_fraction":
        return try bolandDiffuseFractionPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "boland":
        return try bolandPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "orgill_hollands_diffuse_fraction":
        return try orgillHollandsDiffuseFractionPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "orgill_hollands":
        return try orgillHollandsPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "closure_dni":
        return try closureDniPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "closure_ghi":
        return try closureGhiPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "closure_dhi":
        return try closureDhiPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "clearsky_index":
        return try clearskyIndexPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "tracker_ideal_rotation":
        return try trackerIdealRotationPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "profile_angle":
        return try profileAnglePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "masking_angle":
        return try maskingAnglePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "row_shaded_fraction":
        return try rowShadedFractionPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "masked_sky_view_factor":
        return try maskedSkyViewFactorPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "schlick_iam":
        return try schlickIamPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "hour_angle":
        return try hourAnglePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "sunset_hour_angle":
        return try sunsetHourAnglePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "daily_extraterrestrial_horizontal":
        return try dailyExtraterrestrialHorizontalPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "reindl_sky_diffuse":
        return try reindlSkyDiffusePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "perez_sky_diffuse":
        return try perezSkyDiffusePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "klucher_sky_diffuse":
        return try klucherSkyDiffusePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "king_sky_diffuse":
        return try kingSkyDiffusePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "unix_to_julian_day":
        return try unixToJulianDayPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "spa_geocentric":
        return try spaGeocentricPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "solar_position":
        return try solarPositionPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "spa_topocentric":
        return try spaTopocentricPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "sun_rise_transit_set":
        return try sunRiseTransitSetPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "analytic_sun_position":
        return try analyticSunPositionPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "tracker_rotation":
        return try trackerRotationPropagate(value: value, stdDev: stdDev, corr: corr,
            backtrack: backtrack, wantGradient: wantGradient)
    case "tracker_surface":
        return try trackerSurfacePropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "airmass_kasten1966":
        return try airmassKasten1966Propagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    case "perez_components":
        return try perezComponentsPropagate(value: value, stdDev: stdDev, corr: corr,
            wantGradient: wantGradient)
    default:
        throw SolarError(field: "name", reason: "unknown function")
    }
}
