#include "ricemath_solar_uncertain.h"
#include <stdio.h>
/* Print the result of a measured call and its note. */
static void show(const char *label, const rm_measured_out *r) {
    printf("%s %.6g +/- %.6g note %d (%s)\n", label, r->value, r->std_dev, (int)r->note,
           r->note == 0 ? "nothing to report" : rm_solar_note_text(r->note));
}
int main(void) {
    rm_solar_error_detail detail = {0};
    double plain = 0;
    rm_measured_out out = {0};
    rm_measured exact_a = {2, 0};
    rm_measured exact_b = {-3.56, 0};
    rm_measured exact_c = {-0.075, 0};
    int32_t code = rm_solar_sandia_module_temperature(800, 25, 2, -3.56, -0.075, &plain, NULL);
    if (code != 0) { return 1; }
    printf("plain %.6g\n", plain);
    rm_measured poa = {800, 5};
    rm_measured air = {25, 0.5};
    code = rm_solar_sandia_module_temperature_u(poa, air, exact_a, exact_b, exact_c, &out, NULL);
    if (code != 0) { return 1; }
    show("measured", &out);
    /* An input within 2 standard deviations of its limit gives status 0 and a note. */
    rm_measured dim = {1, 10};
    code = rm_solar_sandia_module_temperature_u(dim, air, exact_a, exact_b, exact_c, &out, NULL);
    printf("near the limit: status %d\n", (int)code);
    show("measured", &out);
    /* A bad standard deviation is an error: the status and detail name std_dev. */
    rm_measured bad = {800, -1};
    code = rm_solar_sandia_module_temperature_u(bad, air, exact_a, exact_b, exact_c, &out, &detail);
    printf("bad std_dev: status %d field %s\n", (int)code, detail.field);
    /* The lower-level form: arrays, an optional correlation matrix and the gradient. */
    const double value[5] = {800, 25, 2, -3.56, -0.075};
    const double std_dev[5] = {5, 0.5, 0, 0, 0};
    double o_value = 0;
    double o_std_dev = 0;
    double grad[5] = {0};
    int32_t o_note = 0;
    code = rm_solar_sandia_module_temperature_propagate(value, std_dev, NULL, &o_value, &o_std_dev,
                                                        &o_note, grad, NULL);
    if (code != 0) { return 1; }
    printf("propagate %.6g +/- %.6g note %d d/d(poa_global) %.6g\n", o_value, o_std_dev,
           (int)o_note, grad[0]);
    return 0;
}
