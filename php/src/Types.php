<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.
// Change the headers or the generator, then run the generator again.

declare(strict_types=1);

namespace RiceMath\Solar;

final readonly class Site
{
    public function __construct(
        public float $latitude,
        public float $longitude,
        public float $elevation,
        public float $pressure,
        public float $temperature,
        public float $atmosphericRefraction,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->latitude = $this->latitude;
        $c->longitude = $this->longitude;
        $c->elevation = $this->elevation;
        $c->pressure = $this->pressure;
        $c->temperature = $this->temperature;
        $c->atmospheric_refraction = $this->atmosphericRefraction;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->latitude,
            $c->longitude,
            $c->elevation,
            $c->pressure,
            $c->temperature,
            $c->atmospheric_refraction,
        );
    }
}

final readonly class Panel
{
    public function __construct(
        public float $tilt,
        public float $azimuth,
        public float $areaM2,
        public float $efficiency,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->tilt = $this->tilt;
        $c->azimuth = $this->azimuth;
        $c->area_m2 = $this->areaM2;
        $c->efficiency = $this->efficiency;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->tilt,
            $c->azimuth,
            $c->area_m2,
            $c->efficiency,
        );
    }
}

final readonly class ClearSky
{
    public function __construct(
        public float $linkeTurbidity,
        public float $albedo,
        public float $solarConstant,
        public float $deltaT,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->linke_turbidity = $this->linkeTurbidity;
        $c->albedo = $this->albedo;
        $c->solar_constant = $this->solarConstant;
        $c->delta_t = $this->deltaT;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->linke_turbidity,
            $c->albedo,
            $c->solar_constant,
            $c->delta_t,
        );
    }
}

final readonly class PanelEnergyDayRecord
{
    public function __construct(
        public float $beam,
        public float $skyDiffuse,
        public float $groundReflected,
        public float $planeEnergy,
        public float $horizontalEnergy,
        public float $peakIrradiance,
        public float $peakHour,
        public float $sunHours,
        public float $outputKwh,
        public int $hasPeakHour,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->beam = $this->beam;
        $c->sky_diffuse = $this->skyDiffuse;
        $c->ground_reflected = $this->groundReflected;
        $c->plane_energy = $this->planeEnergy;
        $c->horizontal_energy = $this->horizontalEnergy;
        $c->peak_irradiance = $this->peakIrradiance;
        $c->peak_hour = $this->peakHour;
        $c->sun_hours = $this->sunHours;
        $c->output_kwh = $this->outputKwh;
        $c->has_peak_hour = $this->hasPeakHour;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->beam,
            $c->sky_diffuse,
            $c->ground_reflected,
            $c->plane_energy,
            $c->horizontal_energy,
            $c->peak_irradiance,
            $c->peak_hour,
            $c->sun_hours,
            $c->output_kwh,
            $c->has_peak_hour,
        );
    }
}

final readonly class Geocentric
{
    public function __construct(
        public float $heliocentricLongitude,
        public float $heliocentricLatitude,
        public float $radiusVector,
        public float $nutationLongitude,
        public float $nutationObliquity,
        public float $trueObliquity,
        public float $apparentLongitude,
        public float $apparentSiderealTime,
        public float $rightAscension,
        public float $declination,
        public float $equationOfTime,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->heliocentric_longitude = $this->heliocentricLongitude;
        $c->heliocentric_latitude = $this->heliocentricLatitude;
        $c->radius_vector = $this->radiusVector;
        $c->nutation_longitude = $this->nutationLongitude;
        $c->nutation_obliquity = $this->nutationObliquity;
        $c->true_obliquity = $this->trueObliquity;
        $c->apparent_longitude = $this->apparentLongitude;
        $c->apparent_sidereal_time = $this->apparentSiderealTime;
        $c->right_ascension = $this->rightAscension;
        $c->declination = $this->declination;
        $c->equation_of_time = $this->equationOfTime;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->heliocentric_longitude,
            $c->heliocentric_latitude,
            $c->radius_vector,
            $c->nutation_longitude,
            $c->nutation_obliquity,
            $c->true_obliquity,
            $c->apparent_longitude,
            $c->apparent_sidereal_time,
            $c->right_ascension,
            $c->declination,
            $c->equation_of_time,
        );
    }
}

final readonly class Topocentric
{
    public function __construct(
        public float $hourAngle,
        public float $rightAscension,
        public float $declination,
        public float $elevationUncorrected,
        public float $elevation,
        public float $zenith,
        public float $azimuth,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->hour_angle = $this->hourAngle;
        $c->right_ascension = $this->rightAscension;
        $c->declination = $this->declination;
        $c->elevation_uncorrected = $this->elevationUncorrected;
        $c->elevation = $this->elevation;
        $c->zenith = $this->zenith;
        $c->azimuth = $this->azimuth;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->hour_angle,
            $c->right_ascension,
            $c->declination,
            $c->elevation_uncorrected,
            $c->elevation,
            $c->zenith,
            $c->azimuth,
        );
    }
}

final readonly class Components
{
    public function __construct(
        public float $ghi,
        public float $dni,
        public float $dhi,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->ghi = $this->ghi;
        $c->dni = $this->dni;
        $c->dhi = $this->dhi;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->ghi,
            $c->dni,
            $c->dhi,
        );
    }
}

final readonly class Desoto
{
    public function __construct(
        public float $il,
        public float $i0,
        public float $a,
        public float $rs,
        public float $rsh,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->il = $this->il;
        $c->i0 = $this->i0;
        $c->a = $this->a;
        $c->rs = $this->rs;
        $c->rsh = $this->rsh;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->il,
            $c->i0,
            $c->a,
            $c->rs,
            $c->rsh,
        );
    }
}

final readonly class MaxPower
{
    public function __construct(
        public float $vMp,
        public float $iMp,
        public float $pMp,
        public float $iSc,
        public float $vOc,
        public float $fillFactor,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->v_mp = $this->vMp;
        $c->i_mp = $this->iMp;
        $c->p_mp = $this->pMp;
        $c->i_sc = $this->iSc;
        $c->v_oc = $this->vOc;
        $c->fill_factor = $this->fillFactor;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->v_mp,
            $c->i_mp,
            $c->p_mp,
            $c->i_sc,
            $c->v_oc,
            $c->fill_factor,
        );
    }
}

final readonly class SurfaceOrientation
{
    public function __construct(
        public float $surfaceTilt,
        public float $surfaceAzimuth,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->surface_tilt = $this->surfaceTilt;
        $c->surface_azimuth = $this->surfaceAzimuth;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->surface_tilt,
            $c->surface_azimuth,
        );
    }
}

final readonly class PerezParts
{
    public function __construct(
        public float $isotropic,
        public float $circumsolar,
        public float $horizon,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->isotropic = $this->isotropic;
        $c->circumsolar = $this->circumsolar;
        $c->horizon = $this->horizon;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->isotropic,
            $c->circumsolar,
            $c->horizon,
        );
    }
}

final readonly class SunTimes
{
    public function __construct(
        public float $transit,
        public float $sunrise,
        public float $sunset,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->transit = $this->transit;
        $c->sunrise = $this->sunrise;
        $c->sunset = $this->sunset;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->transit,
            $c->sunrise,
            $c->sunset,
        );
    }
}

final readonly class AnalyticPosition
{
    public function __construct(
        public float $zenith,
        public float $azimuth,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->zenith = $this->zenith;
        $c->azimuth = $this->azimuth;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->zenith,
            $c->azimuth,
        );
    }
}

final readonly class Measured
{
    public function __construct(
        public float $value,
        public float $stdDev,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->value = $this->value;
        $c->std_dev = $this->stdDev;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->value,
            $c->std_dev,
        );
    }
}

final readonly class MeasuredOut
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $c->value = $this->value;
        $c->std_dev = $this->stdDev;
        $c->note = $this->note;
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            $c->value,
            $c->std_dev,
            $c->note,
        );
    }

    /** Return the text of the note; an empty text for no note. */
    public function noteText(): string
    {
        return $this->note === 0 ? '' : Solar::noteText($this->note);
    }
}

final readonly class SiteMeasured
{
    public function __construct(
        public Measured $latitude,
        public Measured $longitude,
        public Measured $elevation,
        public Measured $pressure,
        public Measured $temperature,
        public Measured $atmosphericRefraction,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->latitude->fillC($c->latitude);
        $this->longitude->fillC($c->longitude);
        $this->elevation->fillC($c->elevation);
        $this->pressure->fillC($c->pressure);
        $this->temperature->fillC($c->temperature);
        $this->atmosphericRefraction->fillC($c->atmospheric_refraction);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->latitude),
            Measured::fromC($c->longitude),
            Measured::fromC($c->elevation),
            Measured::fromC($c->pressure),
            Measured::fromC($c->temperature),
            Measured::fromC($c->atmospheric_refraction),
        );
    }
}

final readonly class SiteMeasuredOut
{
    public function __construct(
        public MeasuredOut $latitude,
        public MeasuredOut $longitude,
        public MeasuredOut $elevation,
        public MeasuredOut $pressure,
        public MeasuredOut $temperature,
        public MeasuredOut $atmosphericRefraction,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->latitude->fillC($c->latitude);
        $this->longitude->fillC($c->longitude);
        $this->elevation->fillC($c->elevation);
        $this->pressure->fillC($c->pressure);
        $this->temperature->fillC($c->temperature);
        $this->atmosphericRefraction->fillC($c->atmospheric_refraction);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->latitude),
            MeasuredOut::fromC($c->longitude),
            MeasuredOut::fromC($c->elevation),
            MeasuredOut::fromC($c->pressure),
            MeasuredOut::fromC($c->temperature),
            MeasuredOut::fromC($c->atmospheric_refraction),
        );
    }
}

final readonly class GeocentricMeasured
{
    public function __construct(
        public Measured $heliocentricLongitude,
        public Measured $heliocentricLatitude,
        public Measured $radiusVector,
        public Measured $nutationLongitude,
        public Measured $nutationObliquity,
        public Measured $trueObliquity,
        public Measured $apparentLongitude,
        public Measured $apparentSiderealTime,
        public Measured $rightAscension,
        public Measured $declination,
        public Measured $equationOfTime,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->heliocentricLongitude->fillC($c->heliocentric_longitude);
        $this->heliocentricLatitude->fillC($c->heliocentric_latitude);
        $this->radiusVector->fillC($c->radius_vector);
        $this->nutationLongitude->fillC($c->nutation_longitude);
        $this->nutationObliquity->fillC($c->nutation_obliquity);
        $this->trueObliquity->fillC($c->true_obliquity);
        $this->apparentLongitude->fillC($c->apparent_longitude);
        $this->apparentSiderealTime->fillC($c->apparent_sidereal_time);
        $this->rightAscension->fillC($c->right_ascension);
        $this->declination->fillC($c->declination);
        $this->equationOfTime->fillC($c->equation_of_time);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->heliocentric_longitude),
            Measured::fromC($c->heliocentric_latitude),
            Measured::fromC($c->radius_vector),
            Measured::fromC($c->nutation_longitude),
            Measured::fromC($c->nutation_obliquity),
            Measured::fromC($c->true_obliquity),
            Measured::fromC($c->apparent_longitude),
            Measured::fromC($c->apparent_sidereal_time),
            Measured::fromC($c->right_ascension),
            Measured::fromC($c->declination),
            Measured::fromC($c->equation_of_time),
        );
    }
}

final readonly class GeocentricMeasuredOut
{
    public function __construct(
        public MeasuredOut $heliocentricLongitude,
        public MeasuredOut $heliocentricLatitude,
        public MeasuredOut $radiusVector,
        public MeasuredOut $nutationLongitude,
        public MeasuredOut $nutationObliquity,
        public MeasuredOut $trueObliquity,
        public MeasuredOut $apparentLongitude,
        public MeasuredOut $apparentSiderealTime,
        public MeasuredOut $rightAscension,
        public MeasuredOut $declination,
        public MeasuredOut $equationOfTime,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->heliocentricLongitude->fillC($c->heliocentric_longitude);
        $this->heliocentricLatitude->fillC($c->heliocentric_latitude);
        $this->radiusVector->fillC($c->radius_vector);
        $this->nutationLongitude->fillC($c->nutation_longitude);
        $this->nutationObliquity->fillC($c->nutation_obliquity);
        $this->trueObliquity->fillC($c->true_obliquity);
        $this->apparentLongitude->fillC($c->apparent_longitude);
        $this->apparentSiderealTime->fillC($c->apparent_sidereal_time);
        $this->rightAscension->fillC($c->right_ascension);
        $this->declination->fillC($c->declination);
        $this->equationOfTime->fillC($c->equation_of_time);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->heliocentric_longitude),
            MeasuredOut::fromC($c->heliocentric_latitude),
            MeasuredOut::fromC($c->radius_vector),
            MeasuredOut::fromC($c->nutation_longitude),
            MeasuredOut::fromC($c->nutation_obliquity),
            MeasuredOut::fromC($c->true_obliquity),
            MeasuredOut::fromC($c->apparent_longitude),
            MeasuredOut::fromC($c->apparent_sidereal_time),
            MeasuredOut::fromC($c->right_ascension),
            MeasuredOut::fromC($c->declination),
            MeasuredOut::fromC($c->equation_of_time),
        );
    }
}

final readonly class TopocentricMeasured
{
    public function __construct(
        public Measured $hourAngle,
        public Measured $rightAscension,
        public Measured $declination,
        public Measured $elevationUncorrected,
        public Measured $elevation,
        public Measured $zenith,
        public Measured $azimuth,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->hourAngle->fillC($c->hour_angle);
        $this->rightAscension->fillC($c->right_ascension);
        $this->declination->fillC($c->declination);
        $this->elevationUncorrected->fillC($c->elevation_uncorrected);
        $this->elevation->fillC($c->elevation);
        $this->zenith->fillC($c->zenith);
        $this->azimuth->fillC($c->azimuth);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->hour_angle),
            Measured::fromC($c->right_ascension),
            Measured::fromC($c->declination),
            Measured::fromC($c->elevation_uncorrected),
            Measured::fromC($c->elevation),
            Measured::fromC($c->zenith),
            Measured::fromC($c->azimuth),
        );
    }
}

final readonly class TopocentricMeasuredOut
{
    public function __construct(
        public MeasuredOut $hourAngle,
        public MeasuredOut $rightAscension,
        public MeasuredOut $declination,
        public MeasuredOut $elevationUncorrected,
        public MeasuredOut $elevation,
        public MeasuredOut $zenith,
        public MeasuredOut $azimuth,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->hourAngle->fillC($c->hour_angle);
        $this->rightAscension->fillC($c->right_ascension);
        $this->declination->fillC($c->declination);
        $this->elevationUncorrected->fillC($c->elevation_uncorrected);
        $this->elevation->fillC($c->elevation);
        $this->zenith->fillC($c->zenith);
        $this->azimuth->fillC($c->azimuth);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->hour_angle),
            MeasuredOut::fromC($c->right_ascension),
            MeasuredOut::fromC($c->declination),
            MeasuredOut::fromC($c->elevation_uncorrected),
            MeasuredOut::fromC($c->elevation),
            MeasuredOut::fromC($c->zenith),
            MeasuredOut::fromC($c->azimuth),
        );
    }
}

final readonly class ComponentsMeasured
{
    public function __construct(
        public Measured $ghi,
        public Measured $dni,
        public Measured $dhi,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->ghi->fillC($c->ghi);
        $this->dni->fillC($c->dni);
        $this->dhi->fillC($c->dhi);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->ghi),
            Measured::fromC($c->dni),
            Measured::fromC($c->dhi),
        );
    }
}

final readonly class ComponentsMeasuredOut
{
    public function __construct(
        public MeasuredOut $ghi,
        public MeasuredOut $dni,
        public MeasuredOut $dhi,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->ghi->fillC($c->ghi);
        $this->dni->fillC($c->dni);
        $this->dhi->fillC($c->dhi);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->ghi),
            MeasuredOut::fromC($c->dni),
            MeasuredOut::fromC($c->dhi),
        );
    }
}

final readonly class DesotoMeasured
{
    public function __construct(
        public Measured $il,
        public Measured $i0,
        public Measured $a,
        public Measured $rs,
        public Measured $rsh,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->il->fillC($c->il);
        $this->i0->fillC($c->i0);
        $this->a->fillC($c->a);
        $this->rs->fillC($c->rs);
        $this->rsh->fillC($c->rsh);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->il),
            Measured::fromC($c->i0),
            Measured::fromC($c->a),
            Measured::fromC($c->rs),
            Measured::fromC($c->rsh),
        );
    }
}

final readonly class DesotoMeasuredOut
{
    public function __construct(
        public MeasuredOut $il,
        public MeasuredOut $i0,
        public MeasuredOut $a,
        public MeasuredOut $rs,
        public MeasuredOut $rsh,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->il->fillC($c->il);
        $this->i0->fillC($c->i0);
        $this->a->fillC($c->a);
        $this->rs->fillC($c->rs);
        $this->rsh->fillC($c->rsh);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->il),
            MeasuredOut::fromC($c->i0),
            MeasuredOut::fromC($c->a),
            MeasuredOut::fromC($c->rs),
            MeasuredOut::fromC($c->rsh),
        );
    }
}

final readonly class MaxPowerMeasured
{
    public function __construct(
        public Measured $vMp,
        public Measured $iMp,
        public Measured $pMp,
        public Measured $iSc,
        public Measured $vOc,
        public Measured $fillFactor,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->vMp->fillC($c->v_mp);
        $this->iMp->fillC($c->i_mp);
        $this->pMp->fillC($c->p_mp);
        $this->iSc->fillC($c->i_sc);
        $this->vOc->fillC($c->v_oc);
        $this->fillFactor->fillC($c->fill_factor);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->v_mp),
            Measured::fromC($c->i_mp),
            Measured::fromC($c->p_mp),
            Measured::fromC($c->i_sc),
            Measured::fromC($c->v_oc),
            Measured::fromC($c->fill_factor),
        );
    }
}

final readonly class MaxPowerMeasuredOut
{
    public function __construct(
        public MeasuredOut $vMp,
        public MeasuredOut $iMp,
        public MeasuredOut $pMp,
        public MeasuredOut $iSc,
        public MeasuredOut $vOc,
        public MeasuredOut $fillFactor,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->vMp->fillC($c->v_mp);
        $this->iMp->fillC($c->i_mp);
        $this->pMp->fillC($c->p_mp);
        $this->iSc->fillC($c->i_sc);
        $this->vOc->fillC($c->v_oc);
        $this->fillFactor->fillC($c->fill_factor);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->v_mp),
            MeasuredOut::fromC($c->i_mp),
            MeasuredOut::fromC($c->p_mp),
            MeasuredOut::fromC($c->i_sc),
            MeasuredOut::fromC($c->v_oc),
            MeasuredOut::fromC($c->fill_factor),
        );
    }
}

final readonly class SurfaceOrientationMeasured
{
    public function __construct(
        public Measured $surfaceTilt,
        public Measured $surfaceAzimuth,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->surfaceTilt->fillC($c->surface_tilt);
        $this->surfaceAzimuth->fillC($c->surface_azimuth);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->surface_tilt),
            Measured::fromC($c->surface_azimuth),
        );
    }
}

final readonly class SurfaceOrientationMeasuredOut
{
    public function __construct(
        public MeasuredOut $surfaceTilt,
        public MeasuredOut $surfaceAzimuth,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->surfaceTilt->fillC($c->surface_tilt);
        $this->surfaceAzimuth->fillC($c->surface_azimuth);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->surface_tilt),
            MeasuredOut::fromC($c->surface_azimuth),
        );
    }
}

final readonly class PerezPartsMeasured
{
    public function __construct(
        public Measured $isotropic,
        public Measured $circumsolar,
        public Measured $horizon,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->isotropic->fillC($c->isotropic);
        $this->circumsolar->fillC($c->circumsolar);
        $this->horizon->fillC($c->horizon);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->isotropic),
            Measured::fromC($c->circumsolar),
            Measured::fromC($c->horizon),
        );
    }
}

final readonly class PerezPartsMeasuredOut
{
    public function __construct(
        public MeasuredOut $isotropic,
        public MeasuredOut $circumsolar,
        public MeasuredOut $horizon,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->isotropic->fillC($c->isotropic);
        $this->circumsolar->fillC($c->circumsolar);
        $this->horizon->fillC($c->horizon);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->isotropic),
            MeasuredOut::fromC($c->circumsolar),
            MeasuredOut::fromC($c->horizon),
        );
    }
}

final readonly class SunTimesMeasured
{
    public function __construct(
        public Measured $transit,
        public Measured $sunrise,
        public Measured $sunset,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->transit->fillC($c->transit);
        $this->sunrise->fillC($c->sunrise);
        $this->sunset->fillC($c->sunset);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->transit),
            Measured::fromC($c->sunrise),
            Measured::fromC($c->sunset),
        );
    }
}

final readonly class SunTimesMeasuredOut
{
    public function __construct(
        public MeasuredOut $transit,
        public MeasuredOut $sunrise,
        public MeasuredOut $sunset,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->transit->fillC($c->transit);
        $this->sunrise->fillC($c->sunrise);
        $this->sunset->fillC($c->sunset);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->transit),
            MeasuredOut::fromC($c->sunrise),
            MeasuredOut::fromC($c->sunset),
        );
    }
}

final readonly class AnalyticPositionMeasured
{
    public function __construct(
        public Measured $zenith,
        public Measured $azimuth,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->zenith->fillC($c->zenith);
        $this->azimuth->fillC($c->azimuth);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->zenith),
            Measured::fromC($c->azimuth),
        );
    }
}

final readonly class AnalyticPositionMeasuredOut
{
    public function __construct(
        public MeasuredOut $zenith,
        public MeasuredOut $azimuth,
    ) {
    }

    /** Write the fields into a C structure. */
    public function fillC(\FFI\CData $c): void
    {
        $this->zenith->fillC($c->zenith);
        $this->azimuth->fillC($c->azimuth);
    }

    /** Read the fields of a C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->zenith),
            MeasuredOut::fromC($c->azimuth),
        );
    }
}
