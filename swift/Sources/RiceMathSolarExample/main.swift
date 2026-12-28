import RiceMathSolar

do {
    let jd = try julianDay(year: 2000, month: 1, day: 1.5)
    print("Julian day: \(jd)")
    _ = try relativeAirMass(zenith: -1.0)
} catch let error as SolarError {
    print("\(error.kind): \(error.field)")
}
