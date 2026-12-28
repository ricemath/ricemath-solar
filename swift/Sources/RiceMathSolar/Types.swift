// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Change the headers or the generator, then run the generator again.

import CRiceMathSolar

public struct Site: Sendable, Equatable {
    public var latitude: Double
    public var longitude: Double
    public var elevation: Double
    public var pressure: Double
    public var temperature: Double
    public var atmosphericRefraction: Double
    public init(latitude: Double, longitude: Double, elevation: Double, pressure: Double, temperature: Double, atmosphericRefraction: Double) {
        self.latitude = latitude
        self.longitude = longitude
        self.elevation = elevation
        self.pressure = pressure
        self.temperature = temperature
        self.atmosphericRefraction = atmosphericRefraction
    }
    init(_ c: rm_solar_site) {
        self.latitude = Double(c.latitude)
        self.longitude = Double(c.longitude)
        self.elevation = Double(c.elevation)
        self.pressure = Double(c.pressure)
        self.temperature = Double(c.temperature)
        self.atmosphericRefraction = Double(c.atmospheric_refraction)
    }
    var c: rm_solar_site {
        rm_solar_site(
            latitude: latitude,
            longitude: longitude,
            elevation: elevation,
            pressure: pressure,
            temperature: temperature,
            atmospheric_refraction: atmosphericRefraction
        )
    }
}

public struct Panel: Sendable, Equatable {
    public var tilt: Double
    public var azimuth: Double
    public var areaM2: Double
    public var efficiency: Double
    public init(tilt: Double, azimuth: Double, areaM2: Double, efficiency: Double) {
        self.tilt = tilt
        self.azimuth = azimuth
        self.areaM2 = areaM2
        self.efficiency = efficiency
    }
    init(_ c: rm_solar_panel) {
        self.tilt = Double(c.tilt)
        self.azimuth = Double(c.azimuth)
        self.areaM2 = Double(c.area_m2)
        self.efficiency = Double(c.efficiency)
    }
    var c: rm_solar_panel {
        rm_solar_panel(
            tilt: tilt,
            azimuth: azimuth,
            area_m2: areaM2,
            efficiency: efficiency
        )
    }
}

public struct ClearSky: Sendable, Equatable {
    public var linkeTurbidity: Double
    public var albedo: Double
    public var solarConstant: Double
    public var deltaT: Double
    public init(linkeTurbidity: Double, albedo: Double, solarConstant: Double, deltaT: Double) {
        self.linkeTurbidity = linkeTurbidity
        self.albedo = albedo
        self.solarConstant = solarConstant
        self.deltaT = deltaT
    }
    init(_ c: rm_solar_clear_sky) {
        self.linkeTurbidity = Double(c.linke_turbidity)
        self.albedo = Double(c.albedo)
        self.solarConstant = Double(c.solar_constant)
        self.deltaT = Double(c.delta_t)
    }
    var c: rm_solar_clear_sky {
        rm_solar_clear_sky(
            linke_turbidity: linkeTurbidity,
            albedo: albedo,
            solar_constant: solarConstant,
            delta_t: deltaT
        )
    }
}

public struct PanelEnergyDayRecord: Sendable, Equatable {
    public var beam: Double
    public var skyDiffuse: Double
    public var groundReflected: Double
    public var planeEnergy: Double
    public var horizontalEnergy: Double
    public var peakIrradiance: Double
    public var peakHour: Double
    public var sunHours: Double
    public var outputKwh: Double
    public var hasPeakHour: Int32
    public init(beam: Double, skyDiffuse: Double, groundReflected: Double, planeEnergy: Double, horizontalEnergy: Double, peakIrradiance: Double, peakHour: Double, sunHours: Double, outputKwh: Double, hasPeakHour: Int32) {
        self.beam = beam
        self.skyDiffuse = skyDiffuse
        self.groundReflected = groundReflected
        self.planeEnergy = planeEnergy
        self.horizontalEnergy = horizontalEnergy
        self.peakIrradiance = peakIrradiance
        self.peakHour = peakHour
        self.sunHours = sunHours
        self.outputKwh = outputKwh
        self.hasPeakHour = hasPeakHour
    }
    init(_ c: rm_solar_panel_energy_day_record) {
        self.beam = Double(c.beam)
        self.skyDiffuse = Double(c.sky_diffuse)
        self.groundReflected = Double(c.ground_reflected)
        self.planeEnergy = Double(c.plane_energy)
        self.horizontalEnergy = Double(c.horizontal_energy)
        self.peakIrradiance = Double(c.peak_irradiance)
        self.peakHour = Double(c.peak_hour)
        self.sunHours = Double(c.sun_hours)
        self.outputKwh = Double(c.output_kwh)
        self.hasPeakHour = Int32(c.has_peak_hour)
    }
    var c: rm_solar_panel_energy_day_record {
        rm_solar_panel_energy_day_record(
            beam: beam,
            sky_diffuse: skyDiffuse,
            ground_reflected: groundReflected,
            plane_energy: planeEnergy,
            horizontal_energy: horizontalEnergy,
            peak_irradiance: peakIrradiance,
            peak_hour: peakHour,
            sun_hours: sunHours,
            output_kwh: outputKwh,
            has_peak_hour: hasPeakHour
        )
    }
}

public struct Geocentric: Sendable, Equatable {
    public var heliocentricLongitude: Double
    public var heliocentricLatitude: Double
    public var radiusVector: Double
    public var nutationLongitude: Double
    public var nutationObliquity: Double
    public var trueObliquity: Double
    public var apparentLongitude: Double
    public var apparentSiderealTime: Double
    public var rightAscension: Double
    public var declination: Double
    public var equationOfTime: Double
    public init(heliocentricLongitude: Double, heliocentricLatitude: Double, radiusVector: Double, nutationLongitude: Double, nutationObliquity: Double, trueObliquity: Double, apparentLongitude: Double, apparentSiderealTime: Double, rightAscension: Double, declination: Double, equationOfTime: Double) {
        self.heliocentricLongitude = heliocentricLongitude
        self.heliocentricLatitude = heliocentricLatitude
        self.radiusVector = radiusVector
        self.nutationLongitude = nutationLongitude
        self.nutationObliquity = nutationObliquity
        self.trueObliquity = trueObliquity
        self.apparentLongitude = apparentLongitude
        self.apparentSiderealTime = apparentSiderealTime
        self.rightAscension = rightAscension
        self.declination = declination
        self.equationOfTime = equationOfTime
    }
    init(_ c: rm_solar_geocentric) {
        self.heliocentricLongitude = Double(c.heliocentric_longitude)
        self.heliocentricLatitude = Double(c.heliocentric_latitude)
        self.radiusVector = Double(c.radius_vector)
        self.nutationLongitude = Double(c.nutation_longitude)
        self.nutationObliquity = Double(c.nutation_obliquity)
        self.trueObliquity = Double(c.true_obliquity)
        self.apparentLongitude = Double(c.apparent_longitude)
        self.apparentSiderealTime = Double(c.apparent_sidereal_time)
        self.rightAscension = Double(c.right_ascension)
        self.declination = Double(c.declination)
        self.equationOfTime = Double(c.equation_of_time)
    }
    var c: rm_solar_geocentric {
        rm_solar_geocentric(
            heliocentric_longitude: heliocentricLongitude,
            heliocentric_latitude: heliocentricLatitude,
            radius_vector: radiusVector,
            nutation_longitude: nutationLongitude,
            nutation_obliquity: nutationObliquity,
            true_obliquity: trueObliquity,
            apparent_longitude: apparentLongitude,
            apparent_sidereal_time: apparentSiderealTime,
            right_ascension: rightAscension,
            declination: declination,
            equation_of_time: equationOfTime
        )
    }
}

public struct Topocentric: Sendable, Equatable {
    public var hourAngle: Double
    public var rightAscension: Double
    public var declination: Double
    public var elevationUncorrected: Double
    public var elevation: Double
    public var zenith: Double
    public var azimuth: Double
    public init(hourAngle: Double, rightAscension: Double, declination: Double, elevationUncorrected: Double, elevation: Double, zenith: Double, azimuth: Double) {
        self.hourAngle = hourAngle
        self.rightAscension = rightAscension
        self.declination = declination
        self.elevationUncorrected = elevationUncorrected
        self.elevation = elevation
        self.zenith = zenith
        self.azimuth = azimuth
    }
    init(_ c: rm_solar_topocentric) {
        self.hourAngle = Double(c.hour_angle)
        self.rightAscension = Double(c.right_ascension)
        self.declination = Double(c.declination)
        self.elevationUncorrected = Double(c.elevation_uncorrected)
        self.elevation = Double(c.elevation)
        self.zenith = Double(c.zenith)
        self.azimuth = Double(c.azimuth)
    }
    var c: rm_solar_topocentric {
        rm_solar_topocentric(
            hour_angle: hourAngle,
            right_ascension: rightAscension,
            declination: declination,
            elevation_uncorrected: elevationUncorrected,
            elevation: elevation,
            zenith: zenith,
            azimuth: azimuth
        )
    }
}

public struct Components: Sendable, Equatable {
    public var ghi: Double
    public var dni: Double
    public var dhi: Double
    public init(ghi: Double, dni: Double, dhi: Double) {
        self.ghi = ghi
        self.dni = dni
        self.dhi = dhi
    }
    init(_ c: rm_solar_components) {
        self.ghi = Double(c.ghi)
        self.dni = Double(c.dni)
        self.dhi = Double(c.dhi)
    }
    var c: rm_solar_components {
        rm_solar_components(
            ghi: ghi,
            dni: dni,
            dhi: dhi
        )
    }
}

public struct ComponentsF32: Sendable, Equatable {
    public var ghi: Float
    public var dni: Float
    public var dhi: Float
    public init(ghi: Float, dni: Float, dhi: Float) {
        self.ghi = ghi
        self.dni = dni
        self.dhi = dhi
    }
    init(_ c: rm_solar_components_f32) {
        self.ghi = Float(c.ghi)
        self.dni = Float(c.dni)
        self.dhi = Float(c.dhi)
    }
    var c: rm_solar_components_f32 {
        rm_solar_components_f32(
            ghi: ghi,
            dni: dni,
            dhi: dhi
        )
    }
}

public struct Desoto: Sendable, Equatable {
    public var il: Double
    public var i0: Double
    public var a: Double
    public var rs: Double
    public var rsh: Double
    public init(il: Double, i0: Double, a: Double, rs: Double, rsh: Double) {
        self.il = il
        self.i0 = i0
        self.a = a
        self.rs = rs
        self.rsh = rsh
    }
    init(_ c: rm_solar_desoto) {
        self.il = Double(c.il)
        self.i0 = Double(c.i0)
        self.a = Double(c.a)
        self.rs = Double(c.rs)
        self.rsh = Double(c.rsh)
    }
    var c: rm_solar_desoto {
        rm_solar_desoto(
            il: il,
            i0: i0,
            a: a,
            rs: rs,
            rsh: rsh
        )
    }
}

public struct DesotoF32: Sendable, Equatable {
    public var il: Float
    public var i0: Float
    public var a: Float
    public var rs: Float
    public var rsh: Float
    public init(il: Float, i0: Float, a: Float, rs: Float, rsh: Float) {
        self.il = il
        self.i0 = i0
        self.a = a
        self.rs = rs
        self.rsh = rsh
    }
    init(_ c: rm_solar_desoto_f32) {
        self.il = Float(c.il)
        self.i0 = Float(c.i0)
        self.a = Float(c.a)
        self.rs = Float(c.rs)
        self.rsh = Float(c.rsh)
    }
    var c: rm_solar_desoto_f32 {
        rm_solar_desoto_f32(
            il: il,
            i0: i0,
            a: a,
            rs: rs,
            rsh: rsh
        )
    }
}

public struct MaxPower: Sendable, Equatable {
    public var vMp: Double
    public var iMp: Double
    public var pMp: Double
    public var iSc: Double
    public var vOc: Double
    public var fillFactor: Double
    public init(vMp: Double, iMp: Double, pMp: Double, iSc: Double, vOc: Double, fillFactor: Double) {
        self.vMp = vMp
        self.iMp = iMp
        self.pMp = pMp
        self.iSc = iSc
        self.vOc = vOc
        self.fillFactor = fillFactor
    }
    init(_ c: rm_solar_max_power) {
        self.vMp = Double(c.v_mp)
        self.iMp = Double(c.i_mp)
        self.pMp = Double(c.p_mp)
        self.iSc = Double(c.i_sc)
        self.vOc = Double(c.v_oc)
        self.fillFactor = Double(c.fill_factor)
    }
    var c: rm_solar_max_power {
        rm_solar_max_power(
            v_mp: vMp,
            i_mp: iMp,
            p_mp: pMp,
            i_sc: iSc,
            v_oc: vOc,
            fill_factor: fillFactor
        )
    }
}

public struct MaxPowerF32: Sendable, Equatable {
    public var vMp: Float
    public var iMp: Float
    public var pMp: Float
    public var iSc: Float
    public var vOc: Float
    public var fillFactor: Float
    public init(vMp: Float, iMp: Float, pMp: Float, iSc: Float, vOc: Float, fillFactor: Float) {
        self.vMp = vMp
        self.iMp = iMp
        self.pMp = pMp
        self.iSc = iSc
        self.vOc = vOc
        self.fillFactor = fillFactor
    }
    init(_ c: rm_solar_max_power_f32) {
        self.vMp = Float(c.v_mp)
        self.iMp = Float(c.i_mp)
        self.pMp = Float(c.p_mp)
        self.iSc = Float(c.i_sc)
        self.vOc = Float(c.v_oc)
        self.fillFactor = Float(c.fill_factor)
    }
    var c: rm_solar_max_power_f32 {
        rm_solar_max_power_f32(
            v_mp: vMp,
            i_mp: iMp,
            p_mp: pMp,
            i_sc: iSc,
            v_oc: vOc,
            fill_factor: fillFactor
        )
    }
}

public struct SurfaceOrientation: Sendable, Equatable {
    public var surfaceTilt: Double
    public var surfaceAzimuth: Double
    public init(surfaceTilt: Double, surfaceAzimuth: Double) {
        self.surfaceTilt = surfaceTilt
        self.surfaceAzimuth = surfaceAzimuth
    }
    init(_ c: rm_solar_surface_orientation) {
        self.surfaceTilt = Double(c.surface_tilt)
        self.surfaceAzimuth = Double(c.surface_azimuth)
    }
    var c: rm_solar_surface_orientation {
        rm_solar_surface_orientation(
            surface_tilt: surfaceTilt,
            surface_azimuth: surfaceAzimuth
        )
    }
}

public struct SurfaceOrientationF32: Sendable, Equatable {
    public var surfaceTilt: Float
    public var surfaceAzimuth: Float
    public init(surfaceTilt: Float, surfaceAzimuth: Float) {
        self.surfaceTilt = surfaceTilt
        self.surfaceAzimuth = surfaceAzimuth
    }
    init(_ c: rm_solar_surface_orientation_f32) {
        self.surfaceTilt = Float(c.surface_tilt)
        self.surfaceAzimuth = Float(c.surface_azimuth)
    }
    var c: rm_solar_surface_orientation_f32 {
        rm_solar_surface_orientation_f32(
            surface_tilt: surfaceTilt,
            surface_azimuth: surfaceAzimuth
        )
    }
}

public struct PerezParts: Sendable, Equatable {
    public var isotropic: Double
    public var circumsolar: Double
    public var horizon: Double
    public init(isotropic: Double, circumsolar: Double, horizon: Double) {
        self.isotropic = isotropic
        self.circumsolar = circumsolar
        self.horizon = horizon
    }
    init(_ c: rm_solar_perez_parts) {
        self.isotropic = Double(c.isotropic)
        self.circumsolar = Double(c.circumsolar)
        self.horizon = Double(c.horizon)
    }
    var c: rm_solar_perez_parts {
        rm_solar_perez_parts(
            isotropic: isotropic,
            circumsolar: circumsolar,
            horizon: horizon
        )
    }
}

public struct PerezPartsF32: Sendable, Equatable {
    public var isotropic: Float
    public var circumsolar: Float
    public var horizon: Float
    public init(isotropic: Float, circumsolar: Float, horizon: Float) {
        self.isotropic = isotropic
        self.circumsolar = circumsolar
        self.horizon = horizon
    }
    init(_ c: rm_solar_perez_parts_f32) {
        self.isotropic = Float(c.isotropic)
        self.circumsolar = Float(c.circumsolar)
        self.horizon = Float(c.horizon)
    }
    var c: rm_solar_perez_parts_f32 {
        rm_solar_perez_parts_f32(
            isotropic: isotropic,
            circumsolar: circumsolar,
            horizon: horizon
        )
    }
}

public struct SunTimes: Sendable, Equatable {
    public var transit: Double
    public var sunrise: Double
    public var sunset: Double
    public init(transit: Double, sunrise: Double, sunset: Double) {
        self.transit = transit
        self.sunrise = sunrise
        self.sunset = sunset
    }
    init(_ c: rm_solar_sun_times) {
        self.transit = Double(c.transit)
        self.sunrise = Double(c.sunrise)
        self.sunset = Double(c.sunset)
    }
    var c: rm_solar_sun_times {
        rm_solar_sun_times(
            transit: transit,
            sunrise: sunrise,
            sunset: sunset
        )
    }
}

public struct AnalyticPosition: Sendable, Equatable {
    public var zenith: Double
    public var azimuth: Double
    public init(zenith: Double, azimuth: Double) {
        self.zenith = zenith
        self.azimuth = azimuth
    }
    init(_ c: rm_solar_analytic_position) {
        self.zenith = Double(c.zenith)
        self.azimuth = Double(c.azimuth)
    }
    var c: rm_solar_analytic_position {
        rm_solar_analytic_position(
            zenith: zenith,
            azimuth: azimuth
        )
    }
}

public struct AnalyticPositionF32: Sendable, Equatable {
    public var zenith: Float
    public var azimuth: Float
    public init(zenith: Float, azimuth: Float) {
        self.zenith = zenith
        self.azimuth = azimuth
    }
    init(_ c: rm_solar_analytic_position_f32) {
        self.zenith = Float(c.zenith)
        self.azimuth = Float(c.azimuth)
    }
    var c: rm_solar_analytic_position_f32 {
        rm_solar_analytic_position_f32(
            zenith: zenith,
            azimuth: azimuth
        )
    }
}

public struct SiteMeasured: Sendable, Equatable {
    public var latitude: Measured
    public var longitude: Measured
    public var elevation: Measured
    public var pressure: Measured
    public var temperature: Measured
    public var atmosphericRefraction: Measured
    public init(latitude: Measured, longitude: Measured, elevation: Measured, pressure: Measured, temperature: Measured, atmosphericRefraction: Measured) {
        self.latitude = latitude
        self.longitude = longitude
        self.elevation = elevation
        self.pressure = pressure
        self.temperature = temperature
        self.atmosphericRefraction = atmosphericRefraction
    }
    init(_ c: rm_solar_site_measured) {
        self.latitude = Measured(c.latitude)
        self.longitude = Measured(c.longitude)
        self.elevation = Measured(c.elevation)
        self.pressure = Measured(c.pressure)
        self.temperature = Measured(c.temperature)
        self.atmosphericRefraction = Measured(c.atmospheric_refraction)
    }
    var c: rm_solar_site_measured {
        rm_solar_site_measured(
            latitude: latitude.c,
            longitude: longitude.c,
            elevation: elevation.c,
            pressure: pressure.c,
            temperature: temperature.c,
            atmospheric_refraction: atmosphericRefraction.c
        )
    }
}

public struct SiteMeasuredOut: Sendable, Equatable {
    public var latitude: MeasuredOut
    public var longitude: MeasuredOut
    public var elevation: MeasuredOut
    public var pressure: MeasuredOut
    public var temperature: MeasuredOut
    public var atmosphericRefraction: MeasuredOut
    public init(latitude: MeasuredOut, longitude: MeasuredOut, elevation: MeasuredOut, pressure: MeasuredOut, temperature: MeasuredOut, atmosphericRefraction: MeasuredOut) {
        self.latitude = latitude
        self.longitude = longitude
        self.elevation = elevation
        self.pressure = pressure
        self.temperature = temperature
        self.atmosphericRefraction = atmosphericRefraction
    }
    init(_ c: rm_solar_site_measured_out) {
        self.latitude = MeasuredOut(c.latitude)
        self.longitude = MeasuredOut(c.longitude)
        self.elevation = MeasuredOut(c.elevation)
        self.pressure = MeasuredOut(c.pressure)
        self.temperature = MeasuredOut(c.temperature)
        self.atmosphericRefraction = MeasuredOut(c.atmospheric_refraction)
    }
    var c: rm_solar_site_measured_out {
        rm_solar_site_measured_out(
            latitude: latitude.c,
            longitude: longitude.c,
            elevation: elevation.c,
            pressure: pressure.c,
            temperature: temperature.c,
            atmospheric_refraction: atmosphericRefraction.c
        )
    }
}

public struct GeocentricMeasured: Sendable, Equatable {
    public var heliocentricLongitude: Measured
    public var heliocentricLatitude: Measured
    public var radiusVector: Measured
    public var nutationLongitude: Measured
    public var nutationObliquity: Measured
    public var trueObliquity: Measured
    public var apparentLongitude: Measured
    public var apparentSiderealTime: Measured
    public var rightAscension: Measured
    public var declination: Measured
    public var equationOfTime: Measured
    public init(heliocentricLongitude: Measured, heliocentricLatitude: Measured, radiusVector: Measured, nutationLongitude: Measured, nutationObliquity: Measured, trueObliquity: Measured, apparentLongitude: Measured, apparentSiderealTime: Measured, rightAscension: Measured, declination: Measured, equationOfTime: Measured) {
        self.heliocentricLongitude = heliocentricLongitude
        self.heliocentricLatitude = heliocentricLatitude
        self.radiusVector = radiusVector
        self.nutationLongitude = nutationLongitude
        self.nutationObliquity = nutationObliquity
        self.trueObliquity = trueObliquity
        self.apparentLongitude = apparentLongitude
        self.apparentSiderealTime = apparentSiderealTime
        self.rightAscension = rightAscension
        self.declination = declination
        self.equationOfTime = equationOfTime
    }
    init(_ c: rm_solar_geocentric_measured) {
        self.heliocentricLongitude = Measured(c.heliocentric_longitude)
        self.heliocentricLatitude = Measured(c.heliocentric_latitude)
        self.radiusVector = Measured(c.radius_vector)
        self.nutationLongitude = Measured(c.nutation_longitude)
        self.nutationObliquity = Measured(c.nutation_obliquity)
        self.trueObliquity = Measured(c.true_obliquity)
        self.apparentLongitude = Measured(c.apparent_longitude)
        self.apparentSiderealTime = Measured(c.apparent_sidereal_time)
        self.rightAscension = Measured(c.right_ascension)
        self.declination = Measured(c.declination)
        self.equationOfTime = Measured(c.equation_of_time)
    }
    var c: rm_solar_geocentric_measured {
        rm_solar_geocentric_measured(
            heliocentric_longitude: heliocentricLongitude.c,
            heliocentric_latitude: heliocentricLatitude.c,
            radius_vector: radiusVector.c,
            nutation_longitude: nutationLongitude.c,
            nutation_obliquity: nutationObliquity.c,
            true_obliquity: trueObliquity.c,
            apparent_longitude: apparentLongitude.c,
            apparent_sidereal_time: apparentSiderealTime.c,
            right_ascension: rightAscension.c,
            declination: declination.c,
            equation_of_time: equationOfTime.c
        )
    }
}

public struct GeocentricMeasuredOut: Sendable, Equatable {
    public var heliocentricLongitude: MeasuredOut
    public var heliocentricLatitude: MeasuredOut
    public var radiusVector: MeasuredOut
    public var nutationLongitude: MeasuredOut
    public var nutationObliquity: MeasuredOut
    public var trueObliquity: MeasuredOut
    public var apparentLongitude: MeasuredOut
    public var apparentSiderealTime: MeasuredOut
    public var rightAscension: MeasuredOut
    public var declination: MeasuredOut
    public var equationOfTime: MeasuredOut
    public init(heliocentricLongitude: MeasuredOut, heliocentricLatitude: MeasuredOut, radiusVector: MeasuredOut, nutationLongitude: MeasuredOut, nutationObliquity: MeasuredOut, trueObliquity: MeasuredOut, apparentLongitude: MeasuredOut, apparentSiderealTime: MeasuredOut, rightAscension: MeasuredOut, declination: MeasuredOut, equationOfTime: MeasuredOut) {
        self.heliocentricLongitude = heliocentricLongitude
        self.heliocentricLatitude = heliocentricLatitude
        self.radiusVector = radiusVector
        self.nutationLongitude = nutationLongitude
        self.nutationObliquity = nutationObliquity
        self.trueObliquity = trueObliquity
        self.apparentLongitude = apparentLongitude
        self.apparentSiderealTime = apparentSiderealTime
        self.rightAscension = rightAscension
        self.declination = declination
        self.equationOfTime = equationOfTime
    }
    init(_ c: rm_solar_geocentric_measured_out) {
        self.heliocentricLongitude = MeasuredOut(c.heliocentric_longitude)
        self.heliocentricLatitude = MeasuredOut(c.heliocentric_latitude)
        self.radiusVector = MeasuredOut(c.radius_vector)
        self.nutationLongitude = MeasuredOut(c.nutation_longitude)
        self.nutationObliquity = MeasuredOut(c.nutation_obliquity)
        self.trueObliquity = MeasuredOut(c.true_obliquity)
        self.apparentLongitude = MeasuredOut(c.apparent_longitude)
        self.apparentSiderealTime = MeasuredOut(c.apparent_sidereal_time)
        self.rightAscension = MeasuredOut(c.right_ascension)
        self.declination = MeasuredOut(c.declination)
        self.equationOfTime = MeasuredOut(c.equation_of_time)
    }
    var c: rm_solar_geocentric_measured_out {
        rm_solar_geocentric_measured_out(
            heliocentric_longitude: heliocentricLongitude.c,
            heliocentric_latitude: heliocentricLatitude.c,
            radius_vector: radiusVector.c,
            nutation_longitude: nutationLongitude.c,
            nutation_obliquity: nutationObliquity.c,
            true_obliquity: trueObliquity.c,
            apparent_longitude: apparentLongitude.c,
            apparent_sidereal_time: apparentSiderealTime.c,
            right_ascension: rightAscension.c,
            declination: declination.c,
            equation_of_time: equationOfTime.c
        )
    }
}

public struct TopocentricMeasured: Sendable, Equatable {
    public var hourAngle: Measured
    public var rightAscension: Measured
    public var declination: Measured
    public var elevationUncorrected: Measured
    public var elevation: Measured
    public var zenith: Measured
    public var azimuth: Measured
    public init(hourAngle: Measured, rightAscension: Measured, declination: Measured, elevationUncorrected: Measured, elevation: Measured, zenith: Measured, azimuth: Measured) {
        self.hourAngle = hourAngle
        self.rightAscension = rightAscension
        self.declination = declination
        self.elevationUncorrected = elevationUncorrected
        self.elevation = elevation
        self.zenith = zenith
        self.azimuth = azimuth
    }
    init(_ c: rm_solar_topocentric_measured) {
        self.hourAngle = Measured(c.hour_angle)
        self.rightAscension = Measured(c.right_ascension)
        self.declination = Measured(c.declination)
        self.elevationUncorrected = Measured(c.elevation_uncorrected)
        self.elevation = Measured(c.elevation)
        self.zenith = Measured(c.zenith)
        self.azimuth = Measured(c.azimuth)
    }
    var c: rm_solar_topocentric_measured {
        rm_solar_topocentric_measured(
            hour_angle: hourAngle.c,
            right_ascension: rightAscension.c,
            declination: declination.c,
            elevation_uncorrected: elevationUncorrected.c,
            elevation: elevation.c,
            zenith: zenith.c,
            azimuth: azimuth.c
        )
    }
}

public struct TopocentricMeasuredOut: Sendable, Equatable {
    public var hourAngle: MeasuredOut
    public var rightAscension: MeasuredOut
    public var declination: MeasuredOut
    public var elevationUncorrected: MeasuredOut
    public var elevation: MeasuredOut
    public var zenith: MeasuredOut
    public var azimuth: MeasuredOut
    public init(hourAngle: MeasuredOut, rightAscension: MeasuredOut, declination: MeasuredOut, elevationUncorrected: MeasuredOut, elevation: MeasuredOut, zenith: MeasuredOut, azimuth: MeasuredOut) {
        self.hourAngle = hourAngle
        self.rightAscension = rightAscension
        self.declination = declination
        self.elevationUncorrected = elevationUncorrected
        self.elevation = elevation
        self.zenith = zenith
        self.azimuth = azimuth
    }
    init(_ c: rm_solar_topocentric_measured_out) {
        self.hourAngle = MeasuredOut(c.hour_angle)
        self.rightAscension = MeasuredOut(c.right_ascension)
        self.declination = MeasuredOut(c.declination)
        self.elevationUncorrected = MeasuredOut(c.elevation_uncorrected)
        self.elevation = MeasuredOut(c.elevation)
        self.zenith = MeasuredOut(c.zenith)
        self.azimuth = MeasuredOut(c.azimuth)
    }
    var c: rm_solar_topocentric_measured_out {
        rm_solar_topocentric_measured_out(
            hour_angle: hourAngle.c,
            right_ascension: rightAscension.c,
            declination: declination.c,
            elevation_uncorrected: elevationUncorrected.c,
            elevation: elevation.c,
            zenith: zenith.c,
            azimuth: azimuth.c
        )
    }
}

public struct ComponentsMeasured: Sendable, Equatable {
    public var ghi: Measured
    public var dni: Measured
    public var dhi: Measured
    public init(ghi: Measured, dni: Measured, dhi: Measured) {
        self.ghi = ghi
        self.dni = dni
        self.dhi = dhi
    }
    init(_ c: rm_solar_components_measured) {
        self.ghi = Measured(c.ghi)
        self.dni = Measured(c.dni)
        self.dhi = Measured(c.dhi)
    }
    var c: rm_solar_components_measured {
        rm_solar_components_measured(
            ghi: ghi.c,
            dni: dni.c,
            dhi: dhi.c
        )
    }
}

public struct ComponentsMeasuredOut: Sendable, Equatable {
    public var ghi: MeasuredOut
    public var dni: MeasuredOut
    public var dhi: MeasuredOut
    public init(ghi: MeasuredOut, dni: MeasuredOut, dhi: MeasuredOut) {
        self.ghi = ghi
        self.dni = dni
        self.dhi = dhi
    }
    init(_ c: rm_solar_components_measured_out) {
        self.ghi = MeasuredOut(c.ghi)
        self.dni = MeasuredOut(c.dni)
        self.dhi = MeasuredOut(c.dhi)
    }
    var c: rm_solar_components_measured_out {
        rm_solar_components_measured_out(
            ghi: ghi.c,
            dni: dni.c,
            dhi: dhi.c
        )
    }
}

public struct ComponentsMeasuredF32: Sendable, Equatable {
    public var ghi: MeasuredF32
    public var dni: MeasuredF32
    public var dhi: MeasuredF32
    public init(ghi: MeasuredF32, dni: MeasuredF32, dhi: MeasuredF32) {
        self.ghi = ghi
        self.dni = dni
        self.dhi = dhi
    }
    init(_ c: rm_solar_components_measured_f32) {
        self.ghi = MeasuredF32(c.ghi)
        self.dni = MeasuredF32(c.dni)
        self.dhi = MeasuredF32(c.dhi)
    }
    var c: rm_solar_components_measured_f32 {
        rm_solar_components_measured_f32(
            ghi: ghi.c,
            dni: dni.c,
            dhi: dhi.c
        )
    }
}

public struct ComponentsMeasuredOutF32: Sendable, Equatable {
    public var ghi: MeasuredOutF32
    public var dni: MeasuredOutF32
    public var dhi: MeasuredOutF32
    public init(ghi: MeasuredOutF32, dni: MeasuredOutF32, dhi: MeasuredOutF32) {
        self.ghi = ghi
        self.dni = dni
        self.dhi = dhi
    }
    init(_ c: rm_solar_components_measured_out_f32) {
        self.ghi = MeasuredOutF32(c.ghi)
        self.dni = MeasuredOutF32(c.dni)
        self.dhi = MeasuredOutF32(c.dhi)
    }
    var c: rm_solar_components_measured_out_f32 {
        rm_solar_components_measured_out_f32(
            ghi: ghi.c,
            dni: dni.c,
            dhi: dhi.c
        )
    }
}

public struct DesotoMeasured: Sendable, Equatable {
    public var il: Measured
    public var i0: Measured
    public var a: Measured
    public var rs: Measured
    public var rsh: Measured
    public init(il: Measured, i0: Measured, a: Measured, rs: Measured, rsh: Measured) {
        self.il = il
        self.i0 = i0
        self.a = a
        self.rs = rs
        self.rsh = rsh
    }
    init(_ c: rm_solar_desoto_measured) {
        self.il = Measured(c.il)
        self.i0 = Measured(c.i0)
        self.a = Measured(c.a)
        self.rs = Measured(c.rs)
        self.rsh = Measured(c.rsh)
    }
    var c: rm_solar_desoto_measured {
        rm_solar_desoto_measured(
            il: il.c,
            i0: i0.c,
            a: a.c,
            rs: rs.c,
            rsh: rsh.c
        )
    }
}

public struct DesotoMeasuredOut: Sendable, Equatable {
    public var il: MeasuredOut
    public var i0: MeasuredOut
    public var a: MeasuredOut
    public var rs: MeasuredOut
    public var rsh: MeasuredOut
    public init(il: MeasuredOut, i0: MeasuredOut, a: MeasuredOut, rs: MeasuredOut, rsh: MeasuredOut) {
        self.il = il
        self.i0 = i0
        self.a = a
        self.rs = rs
        self.rsh = rsh
    }
    init(_ c: rm_solar_desoto_measured_out) {
        self.il = MeasuredOut(c.il)
        self.i0 = MeasuredOut(c.i0)
        self.a = MeasuredOut(c.a)
        self.rs = MeasuredOut(c.rs)
        self.rsh = MeasuredOut(c.rsh)
    }
    var c: rm_solar_desoto_measured_out {
        rm_solar_desoto_measured_out(
            il: il.c,
            i0: i0.c,
            a: a.c,
            rs: rs.c,
            rsh: rsh.c
        )
    }
}

public struct DesotoMeasuredF32: Sendable, Equatable {
    public var il: MeasuredF32
    public var i0: MeasuredF32
    public var a: MeasuredF32
    public var rs: MeasuredF32
    public var rsh: MeasuredF32
    public init(il: MeasuredF32, i0: MeasuredF32, a: MeasuredF32, rs: MeasuredF32, rsh: MeasuredF32) {
        self.il = il
        self.i0 = i0
        self.a = a
        self.rs = rs
        self.rsh = rsh
    }
    init(_ c: rm_solar_desoto_measured_f32) {
        self.il = MeasuredF32(c.il)
        self.i0 = MeasuredF32(c.i0)
        self.a = MeasuredF32(c.a)
        self.rs = MeasuredF32(c.rs)
        self.rsh = MeasuredF32(c.rsh)
    }
    var c: rm_solar_desoto_measured_f32 {
        rm_solar_desoto_measured_f32(
            il: il.c,
            i0: i0.c,
            a: a.c,
            rs: rs.c,
            rsh: rsh.c
        )
    }
}

public struct DesotoMeasuredOutF32: Sendable, Equatable {
    public var il: MeasuredOutF32
    public var i0: MeasuredOutF32
    public var a: MeasuredOutF32
    public var rs: MeasuredOutF32
    public var rsh: MeasuredOutF32
    public init(il: MeasuredOutF32, i0: MeasuredOutF32, a: MeasuredOutF32, rs: MeasuredOutF32, rsh: MeasuredOutF32) {
        self.il = il
        self.i0 = i0
        self.a = a
        self.rs = rs
        self.rsh = rsh
    }
    init(_ c: rm_solar_desoto_measured_out_f32) {
        self.il = MeasuredOutF32(c.il)
        self.i0 = MeasuredOutF32(c.i0)
        self.a = MeasuredOutF32(c.a)
        self.rs = MeasuredOutF32(c.rs)
        self.rsh = MeasuredOutF32(c.rsh)
    }
    var c: rm_solar_desoto_measured_out_f32 {
        rm_solar_desoto_measured_out_f32(
            il: il.c,
            i0: i0.c,
            a: a.c,
            rs: rs.c,
            rsh: rsh.c
        )
    }
}

public struct MaxPowerMeasured: Sendable, Equatable {
    public var vMp: Measured
    public var iMp: Measured
    public var pMp: Measured
    public var iSc: Measured
    public var vOc: Measured
    public var fillFactor: Measured
    public init(vMp: Measured, iMp: Measured, pMp: Measured, iSc: Measured, vOc: Measured, fillFactor: Measured) {
        self.vMp = vMp
        self.iMp = iMp
        self.pMp = pMp
        self.iSc = iSc
        self.vOc = vOc
        self.fillFactor = fillFactor
    }
    init(_ c: rm_solar_max_power_measured) {
        self.vMp = Measured(c.v_mp)
        self.iMp = Measured(c.i_mp)
        self.pMp = Measured(c.p_mp)
        self.iSc = Measured(c.i_sc)
        self.vOc = Measured(c.v_oc)
        self.fillFactor = Measured(c.fill_factor)
    }
    var c: rm_solar_max_power_measured {
        rm_solar_max_power_measured(
            v_mp: vMp.c,
            i_mp: iMp.c,
            p_mp: pMp.c,
            i_sc: iSc.c,
            v_oc: vOc.c,
            fill_factor: fillFactor.c
        )
    }
}

public struct MaxPowerMeasuredOut: Sendable, Equatable {
    public var vMp: MeasuredOut
    public var iMp: MeasuredOut
    public var pMp: MeasuredOut
    public var iSc: MeasuredOut
    public var vOc: MeasuredOut
    public var fillFactor: MeasuredOut
    public init(vMp: MeasuredOut, iMp: MeasuredOut, pMp: MeasuredOut, iSc: MeasuredOut, vOc: MeasuredOut, fillFactor: MeasuredOut) {
        self.vMp = vMp
        self.iMp = iMp
        self.pMp = pMp
        self.iSc = iSc
        self.vOc = vOc
        self.fillFactor = fillFactor
    }
    init(_ c: rm_solar_max_power_measured_out) {
        self.vMp = MeasuredOut(c.v_mp)
        self.iMp = MeasuredOut(c.i_mp)
        self.pMp = MeasuredOut(c.p_mp)
        self.iSc = MeasuredOut(c.i_sc)
        self.vOc = MeasuredOut(c.v_oc)
        self.fillFactor = MeasuredOut(c.fill_factor)
    }
    var c: rm_solar_max_power_measured_out {
        rm_solar_max_power_measured_out(
            v_mp: vMp.c,
            i_mp: iMp.c,
            p_mp: pMp.c,
            i_sc: iSc.c,
            v_oc: vOc.c,
            fill_factor: fillFactor.c
        )
    }
}

public struct MaxPowerMeasuredF32: Sendable, Equatable {
    public var vMp: MeasuredF32
    public var iMp: MeasuredF32
    public var pMp: MeasuredF32
    public var iSc: MeasuredF32
    public var vOc: MeasuredF32
    public var fillFactor: MeasuredF32
    public init(vMp: MeasuredF32, iMp: MeasuredF32, pMp: MeasuredF32, iSc: MeasuredF32, vOc: MeasuredF32, fillFactor: MeasuredF32) {
        self.vMp = vMp
        self.iMp = iMp
        self.pMp = pMp
        self.iSc = iSc
        self.vOc = vOc
        self.fillFactor = fillFactor
    }
    init(_ c: rm_solar_max_power_measured_f32) {
        self.vMp = MeasuredF32(c.v_mp)
        self.iMp = MeasuredF32(c.i_mp)
        self.pMp = MeasuredF32(c.p_mp)
        self.iSc = MeasuredF32(c.i_sc)
        self.vOc = MeasuredF32(c.v_oc)
        self.fillFactor = MeasuredF32(c.fill_factor)
    }
    var c: rm_solar_max_power_measured_f32 {
        rm_solar_max_power_measured_f32(
            v_mp: vMp.c,
            i_mp: iMp.c,
            p_mp: pMp.c,
            i_sc: iSc.c,
            v_oc: vOc.c,
            fill_factor: fillFactor.c
        )
    }
}

public struct MaxPowerMeasuredOutF32: Sendable, Equatable {
    public var vMp: MeasuredOutF32
    public var iMp: MeasuredOutF32
    public var pMp: MeasuredOutF32
    public var iSc: MeasuredOutF32
    public var vOc: MeasuredOutF32
    public var fillFactor: MeasuredOutF32
    public init(vMp: MeasuredOutF32, iMp: MeasuredOutF32, pMp: MeasuredOutF32, iSc: MeasuredOutF32, vOc: MeasuredOutF32, fillFactor: MeasuredOutF32) {
        self.vMp = vMp
        self.iMp = iMp
        self.pMp = pMp
        self.iSc = iSc
        self.vOc = vOc
        self.fillFactor = fillFactor
    }
    init(_ c: rm_solar_max_power_measured_out_f32) {
        self.vMp = MeasuredOutF32(c.v_mp)
        self.iMp = MeasuredOutF32(c.i_mp)
        self.pMp = MeasuredOutF32(c.p_mp)
        self.iSc = MeasuredOutF32(c.i_sc)
        self.vOc = MeasuredOutF32(c.v_oc)
        self.fillFactor = MeasuredOutF32(c.fill_factor)
    }
    var c: rm_solar_max_power_measured_out_f32 {
        rm_solar_max_power_measured_out_f32(
            v_mp: vMp.c,
            i_mp: iMp.c,
            p_mp: pMp.c,
            i_sc: iSc.c,
            v_oc: vOc.c,
            fill_factor: fillFactor.c
        )
    }
}

public struct SurfaceOrientationMeasured: Sendable, Equatable {
    public var surfaceTilt: Measured
    public var surfaceAzimuth: Measured
    public init(surfaceTilt: Measured, surfaceAzimuth: Measured) {
        self.surfaceTilt = surfaceTilt
        self.surfaceAzimuth = surfaceAzimuth
    }
    init(_ c: rm_solar_surface_orientation_measured) {
        self.surfaceTilt = Measured(c.surface_tilt)
        self.surfaceAzimuth = Measured(c.surface_azimuth)
    }
    var c: rm_solar_surface_orientation_measured {
        rm_solar_surface_orientation_measured(
            surface_tilt: surfaceTilt.c,
            surface_azimuth: surfaceAzimuth.c
        )
    }
}

public struct SurfaceOrientationMeasuredOut: Sendable, Equatable {
    public var surfaceTilt: MeasuredOut
    public var surfaceAzimuth: MeasuredOut
    public init(surfaceTilt: MeasuredOut, surfaceAzimuth: MeasuredOut) {
        self.surfaceTilt = surfaceTilt
        self.surfaceAzimuth = surfaceAzimuth
    }
    init(_ c: rm_solar_surface_orientation_measured_out) {
        self.surfaceTilt = MeasuredOut(c.surface_tilt)
        self.surfaceAzimuth = MeasuredOut(c.surface_azimuth)
    }
    var c: rm_solar_surface_orientation_measured_out {
        rm_solar_surface_orientation_measured_out(
            surface_tilt: surfaceTilt.c,
            surface_azimuth: surfaceAzimuth.c
        )
    }
}

public struct SurfaceOrientationMeasuredF32: Sendable, Equatable {
    public var surfaceTilt: MeasuredF32
    public var surfaceAzimuth: MeasuredF32
    public init(surfaceTilt: MeasuredF32, surfaceAzimuth: MeasuredF32) {
        self.surfaceTilt = surfaceTilt
        self.surfaceAzimuth = surfaceAzimuth
    }
    init(_ c: rm_solar_surface_orientation_measured_f32) {
        self.surfaceTilt = MeasuredF32(c.surface_tilt)
        self.surfaceAzimuth = MeasuredF32(c.surface_azimuth)
    }
    var c: rm_solar_surface_orientation_measured_f32 {
        rm_solar_surface_orientation_measured_f32(
            surface_tilt: surfaceTilt.c,
            surface_azimuth: surfaceAzimuth.c
        )
    }
}

public struct SurfaceOrientationMeasuredOutF32: Sendable, Equatable {
    public var surfaceTilt: MeasuredOutF32
    public var surfaceAzimuth: MeasuredOutF32
    public init(surfaceTilt: MeasuredOutF32, surfaceAzimuth: MeasuredOutF32) {
        self.surfaceTilt = surfaceTilt
        self.surfaceAzimuth = surfaceAzimuth
    }
    init(_ c: rm_solar_surface_orientation_measured_out_f32) {
        self.surfaceTilt = MeasuredOutF32(c.surface_tilt)
        self.surfaceAzimuth = MeasuredOutF32(c.surface_azimuth)
    }
    var c: rm_solar_surface_orientation_measured_out_f32 {
        rm_solar_surface_orientation_measured_out_f32(
            surface_tilt: surfaceTilt.c,
            surface_azimuth: surfaceAzimuth.c
        )
    }
}

public struct PerezPartsMeasured: Sendable, Equatable {
    public var isotropic: Measured
    public var circumsolar: Measured
    public var horizon: Measured
    public init(isotropic: Measured, circumsolar: Measured, horizon: Measured) {
        self.isotropic = isotropic
        self.circumsolar = circumsolar
        self.horizon = horizon
    }
    init(_ c: rm_solar_perez_parts_measured) {
        self.isotropic = Measured(c.isotropic)
        self.circumsolar = Measured(c.circumsolar)
        self.horizon = Measured(c.horizon)
    }
    var c: rm_solar_perez_parts_measured {
        rm_solar_perez_parts_measured(
            isotropic: isotropic.c,
            circumsolar: circumsolar.c,
            horizon: horizon.c
        )
    }
}

public struct PerezPartsMeasuredOut: Sendable, Equatable {
    public var isotropic: MeasuredOut
    public var circumsolar: MeasuredOut
    public var horizon: MeasuredOut
    public init(isotropic: MeasuredOut, circumsolar: MeasuredOut, horizon: MeasuredOut) {
        self.isotropic = isotropic
        self.circumsolar = circumsolar
        self.horizon = horizon
    }
    init(_ c: rm_solar_perez_parts_measured_out) {
        self.isotropic = MeasuredOut(c.isotropic)
        self.circumsolar = MeasuredOut(c.circumsolar)
        self.horizon = MeasuredOut(c.horizon)
    }
    var c: rm_solar_perez_parts_measured_out {
        rm_solar_perez_parts_measured_out(
            isotropic: isotropic.c,
            circumsolar: circumsolar.c,
            horizon: horizon.c
        )
    }
}

public struct PerezPartsMeasuredF32: Sendable, Equatable {
    public var isotropic: MeasuredF32
    public var circumsolar: MeasuredF32
    public var horizon: MeasuredF32
    public init(isotropic: MeasuredF32, circumsolar: MeasuredF32, horizon: MeasuredF32) {
        self.isotropic = isotropic
        self.circumsolar = circumsolar
        self.horizon = horizon
    }
    init(_ c: rm_solar_perez_parts_measured_f32) {
        self.isotropic = MeasuredF32(c.isotropic)
        self.circumsolar = MeasuredF32(c.circumsolar)
        self.horizon = MeasuredF32(c.horizon)
    }
    var c: rm_solar_perez_parts_measured_f32 {
        rm_solar_perez_parts_measured_f32(
            isotropic: isotropic.c,
            circumsolar: circumsolar.c,
            horizon: horizon.c
        )
    }
}

public struct PerezPartsMeasuredOutF32: Sendable, Equatable {
    public var isotropic: MeasuredOutF32
    public var circumsolar: MeasuredOutF32
    public var horizon: MeasuredOutF32
    public init(isotropic: MeasuredOutF32, circumsolar: MeasuredOutF32, horizon: MeasuredOutF32) {
        self.isotropic = isotropic
        self.circumsolar = circumsolar
        self.horizon = horizon
    }
    init(_ c: rm_solar_perez_parts_measured_out_f32) {
        self.isotropic = MeasuredOutF32(c.isotropic)
        self.circumsolar = MeasuredOutF32(c.circumsolar)
        self.horizon = MeasuredOutF32(c.horizon)
    }
    var c: rm_solar_perez_parts_measured_out_f32 {
        rm_solar_perez_parts_measured_out_f32(
            isotropic: isotropic.c,
            circumsolar: circumsolar.c,
            horizon: horizon.c
        )
    }
}

public struct SunTimesMeasured: Sendable, Equatable {
    public var transit: Measured
    public var sunrise: Measured
    public var sunset: Measured
    public init(transit: Measured, sunrise: Measured, sunset: Measured) {
        self.transit = transit
        self.sunrise = sunrise
        self.sunset = sunset
    }
    init(_ c: rm_solar_sun_times_measured) {
        self.transit = Measured(c.transit)
        self.sunrise = Measured(c.sunrise)
        self.sunset = Measured(c.sunset)
    }
    var c: rm_solar_sun_times_measured {
        rm_solar_sun_times_measured(
            transit: transit.c,
            sunrise: sunrise.c,
            sunset: sunset.c
        )
    }
}

public struct SunTimesMeasuredOut: Sendable, Equatable {
    public var transit: MeasuredOut
    public var sunrise: MeasuredOut
    public var sunset: MeasuredOut
    public init(transit: MeasuredOut, sunrise: MeasuredOut, sunset: MeasuredOut) {
        self.transit = transit
        self.sunrise = sunrise
        self.sunset = sunset
    }
    init(_ c: rm_solar_sun_times_measured_out) {
        self.transit = MeasuredOut(c.transit)
        self.sunrise = MeasuredOut(c.sunrise)
        self.sunset = MeasuredOut(c.sunset)
    }
    var c: rm_solar_sun_times_measured_out {
        rm_solar_sun_times_measured_out(
            transit: transit.c,
            sunrise: sunrise.c,
            sunset: sunset.c
        )
    }
}

public struct AnalyticPositionMeasured: Sendable, Equatable {
    public var zenith: Measured
    public var azimuth: Measured
    public init(zenith: Measured, azimuth: Measured) {
        self.zenith = zenith
        self.azimuth = azimuth
    }
    init(_ c: rm_solar_analytic_position_measured) {
        self.zenith = Measured(c.zenith)
        self.azimuth = Measured(c.azimuth)
    }
    var c: rm_solar_analytic_position_measured {
        rm_solar_analytic_position_measured(
            zenith: zenith.c,
            azimuth: azimuth.c
        )
    }
}

public struct AnalyticPositionMeasuredOut: Sendable, Equatable {
    public var zenith: MeasuredOut
    public var azimuth: MeasuredOut
    public init(zenith: MeasuredOut, azimuth: MeasuredOut) {
        self.zenith = zenith
        self.azimuth = azimuth
    }
    init(_ c: rm_solar_analytic_position_measured_out) {
        self.zenith = MeasuredOut(c.zenith)
        self.azimuth = MeasuredOut(c.azimuth)
    }
    var c: rm_solar_analytic_position_measured_out {
        rm_solar_analytic_position_measured_out(
            zenith: zenith.c,
            azimuth: azimuth.c
        )
    }
}

public struct AnalyticPositionMeasuredF32: Sendable, Equatable {
    public var zenith: MeasuredF32
    public var azimuth: MeasuredF32
    public init(zenith: MeasuredF32, azimuth: MeasuredF32) {
        self.zenith = zenith
        self.azimuth = azimuth
    }
    init(_ c: rm_solar_analytic_position_measured_f32) {
        self.zenith = MeasuredF32(c.zenith)
        self.azimuth = MeasuredF32(c.azimuth)
    }
    var c: rm_solar_analytic_position_measured_f32 {
        rm_solar_analytic_position_measured_f32(
            zenith: zenith.c,
            azimuth: azimuth.c
        )
    }
}

public struct AnalyticPositionMeasuredOutF32: Sendable, Equatable {
    public var zenith: MeasuredOutF32
    public var azimuth: MeasuredOutF32
    public init(zenith: MeasuredOutF32, azimuth: MeasuredOutF32) {
        self.zenith = zenith
        self.azimuth = azimuth
    }
    init(_ c: rm_solar_analytic_position_measured_out_f32) {
        self.zenith = MeasuredOutF32(c.zenith)
        self.azimuth = MeasuredOutF32(c.azimuth)
    }
    var c: rm_solar_analytic_position_measured_out_f32 {
        rm_solar_analytic_position_measured_out_f32(
            zenith: zenith.c,
            azimuth: azimuth.c
        )
    }
}

