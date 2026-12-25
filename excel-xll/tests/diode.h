/* Included by harness.c: Given tests/data/single_diode.tsv, When each row runs through the UDF, Then the value is inside the row tolerance and an invalid row gives an error cell. */
#include <math.h>
typedef XLOPER12 *(WINAPI *Diode5)(double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Diode6)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Diode10)(double, double, double, double, double, double, double, double, double, double);
static const char *const diode_names[] = {"desoto_parameters", "current_at_voltage", "voltage_at_current", "open_circuit_voltage", "short_circuit_current", "max_power_point"};
static const char *const diode_fields[] = {"il", "i0", "a", "rs", "rsh", "v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor"};
static const XLOPER12 *diode_call(HMODULE library, unsigned which, const double *a) {
    char symbol[64]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", diode_names[which]);
    if (which == 0) { Diode10 f; LOAD(f, library, symbol); return f == NULL ? NULL : f(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9]); }
    if (which == 1 || which == 2) { Diode6 f; LOAD(f, library, symbol); return f == NULL ? NULL : f(a[0], a[1], a[2], a[3], a[4], a[5]); }
    Diode5 f; LOAD(f, library, symbol); return f == NULL ? NULL : f(a[0], a[1], a[2], a[3], a[4]);
}
static int diode_split(char *line, char **c) {
    char *context = NULL; size_t columns = 0;
    for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL && columns < 16; part = strtok_s(NULL, "\t\r\n", &context)) { c[columns++] = part; }
    return columns != 16;
}
static const XLOPER12 *diode_cell(const XLOPER12 *actual, unsigned which, const char *field) {
    if (which != 0 && which != 5) { return actual; }
    size_t index = 0; while (index < 11 && strcmp(field, diode_fields[index]) != 0) { ++index; }
    if (index == 11 || actual->xltype != xltypeMulti || actual->val.array.lparray == NULL) { return NULL; }
    return &actual->val.array.lparray[index - (which == 5 ? 5 : 0)];
}
static int diode_row(HMODULE library, char *line, unsigned *valid, unsigned *invalid) {
    char *c[16] = {0};
    if (diode_split(line, c) != 0) { return 1; }
    unsigned which = 0; while (which < 6 && strcmp(c[0], diode_names[which]) != 0) { ++which; }
    if (which == 6) { return 1; }
    double a[10] = {0}; for (size_t i = 0; i < 10; ++i) { if (strcmp(c[i + 1], "-") != 0) { a[i] = strtod(c[i + 1], NULL); } }
    const XLOPER12 *actual = diode_call(library, which, a);
    if (actual == NULL) { return 1; }
    if (strcmp(c[11], "-") != 0) { ++*invalid; return actual->xltype != xltypeErr; }
    const XLOPER12 *cell = diode_cell(actual, which, c[15]);
    if (cell == NULL) { return 1; }
    ++*valid;
    return cell->xltype != xltypeNum || !(fabs(cell->val.num - strtod(c[12], NULL)) <= strtod(c[13], NULL));
}
static int diode_replay(HMODULE library, const char *fixtures) {
    char path[2048]; (void)snprintf(path, sizeof(path), "%s/../data/single_diode.tsv", fixtures);
    FILE *input = fopen(path, "r"); if (input == NULL) { (void)fprintf(stderr, "Missing reference: %s\n", path); return 1; }
    char line[4096]; unsigned valid = 0; unsigned invalid = 0; unsigned differences = 0;
    while (fgets(line, sizeof(line), input) != NULL) {
        if (line[0] == '#' || strncmp(line, "function", 8) == 0) { continue; }
        if (diode_row(library, line, &valid, &invalid) != 0) { if (differences++ < 10) { (void)fprintf(stderr, "Single-diode difference near row %u\n", valid + invalid); } }
    }
    (void)fclose(input);
    (void)printf("XLL single-diode replay: %u rows, %u errors, %u differences\n", valid, invalid, differences);
    return differences != 0 || valid < 150 || invalid == 0;
}
