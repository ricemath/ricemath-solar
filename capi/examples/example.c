#include "ricemath_solar.h"
#include <stdio.h>
/* Print the code of a failed call and stop the program. */
static int fail(const char *name, int32_t code) {
    printf("%s failed: code %d\n", name, (int)code);
    return 1;
}
int main(void) {
    rm_solar_site site = {39.742476, -105.1786, 1830.14, 820, 11, 0.5667};
    rm_solar_topocentric pos = {0};
    rm_solar_components c = {0};
    rm_solar_components_f32 e = {0};
    rm_solar_error_detail detail = {0};
    double jd = 0;
    double et = 0;
    double am = 0;
    int32_t code = rm_solar_julian_day(2003, 10, 17 + 70230 / 86400.0, &jd, NULL);
    if (code != 0) { return fail("julian_day", code); }
    printf("julian_day %.17g\n", jd);
    code = rm_solar_solar_position(jd, 67, &site, &pos, NULL);
    if (code != 0) { return fail("solar_position", code); }
    printf("zenith %.15g azimuth %.15g\n", pos.zenith, pos.azimuth);
    code = rm_solar_extraterrestrial_irradiance(1, 1361, &et, NULL);
    if (code != 0) { return fail("extraterrestrial_irradiance", code); }
    printf("extraterrestrial_irradiance %.17g\n", et);
    code = rm_solar_ineichen_perez(40, 1.5, 3, 500, 1367, &c, NULL);
    if (code != 0) { return fail("ineichen_perez", code); }
    printf("ineichen_perez ghi %.17g dni %.17g dhi %.17g\n", c.ghi, c.dni, c.dhi);
    code = rm_solar_erbs_f32(500, 40, 1367, &e, NULL);
    if (code != 0) { return fail("erbs_f32", code); }
    printf("erbs_f32 ghi %.9g dni %.9g dhi %.9g\n", (double)e.ghi, (double)e.dni, (double)e.dhi);
    code = rm_solar_relative_air_mass(90.5, &am, &detail);
    printf("relative_air_mass(90.5): code %d kind %s reason %s\n", (int)code, rm_solar_error_kind_name(code), detail.reason);
    printf("version %s\n", rm_solar_version());
    return 0;
}
