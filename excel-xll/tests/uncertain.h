/* Given tests/data/uncertain_reference.tsv, check each _U export: the value has the bits of the plain export
 * and std_dev agrees with the table. Also check an empty std_dev, a bad std_dev and a near_limit note. */
#include "uncertain_calls.h"
#include <math.h>
#include <stdlib.h>
#define U_MAX_INPUTS 8
#define U_ROWS 11
#define U_COLUMNS 40
static int close_enough(double left, double right) {
    double scale = fmax(1.0, fmax(fabs(left), fabs(right)));
    return fabs(left - right) <= 1e-9 * scale;
}
static unsigned field_index(const char *field) {
    if (field == NULL) { return 0; }
    if (strcmp(field, "dni") == 0 || strcmp(field, "azimuth") == 0) { return 1; }
    return strcmp(field, "dhi") == 0 ? 2 : 0;
}
/* Copy the numbers of a plain result: one number, or the numbers of one row. */
static unsigned plain_numbers(const XLOPER12 *plain, double *out) {
    if (plain->xltype == xltypeNum) { out[0] = plain->val.num; return 1; }
    if (plain->xltype != xltypeMulti) { return 0; }
    unsigned count = (unsigned)plain->val.array.columns;
    for (unsigned i = 0; i < count && i < U_ROWS; ++i) { out[i] = plain->val.array.lparray[i].val.num; }
    return count;
}
static int check_row(HMODULE library, char *line, unsigned *checked) {
    char *cells[U_COLUMNS] = {0}; unsigned count = 0;
    for (char *cursor = strtok(line, "\t\r\n"); cursor != NULL && count < U_COLUMNS; cursor = strtok(NULL, "\t\r\n")) { cells[count++] = cursor; }
    if (count < 17 || cells[0] == NULL) { return 1; }
    char *field = strchr(cells[0], '.');
    if (field != NULL) { *field++ = '\0'; }
    /* The XLL has no measured airmass_kasten1966 yet: its list comes from the wasm table, which has no plain form of it. */
    if (strcmp(cells[0], "airmass_kasten1966") == 0) { return 0; }
    size_t found = sizeof(uncertain_calls) / sizeof(uncertain_calls[0]);
    for (size_t i = 0; i < sizeof(uncertain_calls) / sizeof(uncertain_calls[0]); ++i) { if (strcmp(uncertain_calls[i].name, cells[0]) == 0) { found = i; } }
    if (found == sizeof(uncertain_calls) / sizeof(uncertain_calls[0])) { (void)fprintf(stderr, "no _U call for %s\n", cells[0]); return 1; }
    unsigned n = uncertain_calls[found].inputs;
    unsigned flag = uncertain_calls[found].flag;
    double a[2 * U_MAX_INPUTS + 1] = {0};
    for (unsigned i = 0; i < n; ++i) { a[i] = strtod(cells[2 + i], NULL); a[n + flag + i] = strtod(cells[9 + i], NULL); }
    if (flag != 0) { a[n] = 1.0; }
    char proc[160]; (void)snprintf(proc, sizeof(proc), "xll_%s", cells[0]);
    FARPROC plain_proc = GetProcAddress(library, proc);
    (void)snprintf(proc, sizeof(proc), "xll_%s_u", cells[0]);
    FARPROC measured_proc = GetProcAddress(library, proc);
    if (plain_proc == NULL || measured_proc == NULL) { (void)fprintf(stderr, "missing export for %s\n", cells[0]); return 1; }
    double nominal[U_ROWS] = {0};
    unsigned have = plain_numbers(uncertain_calls[found].call(plain_proc, a, 0), nominal);
    unsigned index = field_index(field);
    const XLOPER12 *got = uncertain_calls[found].call(measured_proc, a, 1);
    if (got->xltype != xltypeMulti || got->val.array.columns != 3 || (unsigned)got->val.array.rows != uncertain_calls[found].outputs || index >= have) { (void)fprintf(stderr, "bad shape for %s\n", cells[0]); return 1; }
    const XLOPER12 *row = &got->val.array.lparray[(size_t)3 * index];
    double expected = strtod(cells[count - 1], NULL);
    if (row[0].xltype != xltypeNum || row[1].xltype != xltypeNum || row[2].xltype != xltypeStr) { (void)fprintf(stderr, "bad cells for %s\n", cells[0]); return 1; }
    if (!same_bits(row[0].val.num, nominal[index])) { (void)fprintf(stderr, "value bits differ for %s\n", cells[0]); return 1; }
    if (!close_enough(row[1].val.num, expected)) { (void)fprintf(stderr, "std_dev differs for %s: %g vs %g\n", cells[0], row[1].val.num, expected); return 1; }
    ++*checked; return 0;
}
static int uncertain_extras(HMODULE library) {
    typedef XLOPER12 *(WINAPI *One)(double, double);
    One relative; LOAD(relative, library, "xll_relative_air_mass_u");
    if (relative == NULL) { return 1; }
    int failed = 0;
    const XLOPER12 *empty = relative(30.0, 0.0);
    failed |= !(empty->xltype == xltypeMulti && empty->val.array.lparray[1].val.num == 0.0 && empty->val.array.lparray[2].val.str[0] == 0);
    const double bad[] = {-1.0, INFINITY, NAN};
    for (size_t i = 0; i < 3; ++i) { failed |= relative(30.0, bad[i])->xltype != xltypeErr; }
    const XLOPER12 *limit_row = relative(89.0, 1.0);
    failed |= !(limit_row->xltype == xltypeMulti && limit_row->val.array.lparray[2].val.str[0] != 0);
    return failed;
}
static int uncertain_replay(HMODULE library, const char *fixtures) {
    char path[1024]; (void)snprintf(path, sizeof(path), "%s/../data/uncertain_reference.tsv", fixtures);
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "Missing table: %s\n", path); return 1; }
    char line[4096]; unsigned checked = 0; int failed = fgets(line, sizeof(line), file) == NULL;
    while (!failed && fgets(line, sizeof(line), file) != NULL) { failed = check_row(library, line, &checked); }
    (void)fclose(file);
    failed |= checked < 50 || uncertain_extras(library);
    (void)printf("XLL uncertain replay: %u rows\n", checked);
    return failed;
}
