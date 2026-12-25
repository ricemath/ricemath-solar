/* Included by harness.c: Given native records, When UDFs run, Then bits/errors match. */
#include <stdlib.h>
#include <inttypes.h>
static const char *const function_names[] = { "julian_day", "unix_to_julian_day", "spa_geocentric", "spa_topocentric", "solar_position", "cos_angle_of_incidence", "relative_air_mass", "absolute_air_mass", "extraterrestrial_irradiance", "haurwitz_ghi", "ineichen_perez", "clearness_index", "erbs_diffuse_fraction", "erbs", "isotropic_sky_diffuse", "ground_diffuse", "beam_component", "hay_davies_sky_diffuse", "ashrae_iam", "martin_ruiz_iam", "physical_iam", "sandia_module_temperature", "sandia_cell_temperature", "faiman_temperature", "pvsyst_temperature", "ross_temperature", "noct_simple_temperature", "generic_linear_temperature", "boland_diffuse_fraction", "boland", "orgill_hollands_diffuse_fraction", "orgill_hollands", "closure_dni", "closure_ghi", "closure_dhi", "clearsky_index", "tracker_ideal_rotation", "tracker_rotation", "tracker_surface", "profile_angle", "masking_angle", "row_shaded_fraction", "masked_sky_view_factor", "schlick_iam", "sapm_iam", "table_iam", "sun_rise_transit_set", "hour_angle", "analytic_sun_position", "sunset_hour_angle", "daily_extraterrestrial_horizontal", "reindl_sky_diffuse", "klucher_sky_diffuse", "king_sky_diffuse", "delta_t", "airmass_kasten1966", "disc_kn", "disc",
};
static XLOPER12 multi(XLOPER12 *items, const double *a, size_t count) {
    for (size_t i = 0; i < count; ++i) { items[i].xltype = xltypeNum; items[i].val.num = a[i]; }
    XLOPER12 result = {.xltype = xltypeMulti}; result.val.array.lparray = items;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return result;
}
#define PREP_1 if (count != 1) { return 1; } 
#define INVOKE_1 a[0]
#define NATIVE_1 a[0]
#define PREP_2 if (count != 2) { return 1; } 
#define INVOKE_2 a[0], a[1]
#define NATIVE_2 a[0], a[1]
#define PREP_3 if (count != 3) { return 1; } 
#define INVOKE_3 a[0], a[1], a[2]
#define NATIVE_3 a[0], a[1], a[2]
#define PREP_4 if (count != 4) { return 1; } 
#define INVOKE_4 a[0], a[1], a[2], a[3]
#define NATIVE_4 a[0], a[1], a[2], a[3]
#define PREP_5 if (count != 5) { return 1; } 
#define INVOKE_5 a[0], a[1], a[2], a[3], a[4]
#define NATIVE_5 a[0], a[1], a[2], a[3], a[4]
#define PREP_6 if (count != 6) { return 1; } 
#define INVOKE_6 a[0], a[1], a[2], a[3], a[4], a[5]
#define NATIVE_6 a[0], a[1], a[2], a[3], a[4], a[5]
#define PREP_7 if (count != 7) { return 1; } 
#define INVOKE_7 a[0], a[1], a[2], a[3], a[4], a[5], a[6]
#define NATIVE_7 a[0], a[1], a[2], a[3], a[4], a[5], a[6]
#define PREP_8 if (count != 8) { return 1; } 
#define INVOKE_8 a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]
#define NATIVE_8 a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]
#define PREP_A3 if (count != 3) { return 1; } 
#define INVOKE_A3 a[0], a[1], a[2]
#define NATIVE_A3 a[0], a[1], a[2]
#define PREP_B7 if (count != 7) { return 1; } 
#define INVOKE_B7 a[0], a[1], a[2], a[3], a[4], a[5], a[6]
#define NATIVE_B7 a[0], a[1], a[2], a[3], a[4], a[5], (int32_t)a[6]
#define PREP_P8 if (count != 8) { return 1; }
#define INVOKE_P8 a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]
#define NATIVE_P8 a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]
#define PREP_C3 if (count != 3) { return 1; }
#define INVOKE_C3 a[0], a[1], a[2]
#define NATIVE_C3 a[0], a[1], a[2]
#define PREP_C5 if (count != 5) { return 1; } 
#define INVOKE_C5 a[0], a[1], a[2], a[3], a[4]
#define NATIVE_C5 a[0], a[1], a[2], a[3], a[4]
#define PREP_D3 if (count != 8) { return 1; } rm_solar_site site; memcpy(&site, a + 2, sizeof(site)); XLOPER12 q = multi(items, a + 2, 6);
#define INVOKE_D3 a[0], a[1], &q
#define NATIVE_D3 a[0], a[1], &site
#define PREP_G2 if (count != 2) { return 1; } 
#define INVOKE_G2 a[0], a[1]
#define NATIVE_G2 a[0], a[1]
#define PREP_J3 if (count != 3) { return 1; } 
#define INVOKE_J3 a[0], a[1], a[2]
#define NATIVE_J3 (int32_t)a[0], (uint32_t)a[1], a[2]
#define PREP_L2 if (count != 7) { return 1; } XLOPER12 q = multi(items, a + 1, 6);
#define INVOKE_L2 a[0], &q
#define NATIVE_L2 a[0], a + 1
#define PREP_L3 if (count == 0 || count % 2 == 0) { return 1; } uint32_t length = (uint32_t)((count - 1) / 2); XLOPER12 q = multi(items, a + 1, length); XLOPER12 r = multi(items + length, a + 1 + length, length);
#define INVOKE_L3 a[0], &q, &r
#define NATIVE_L3 a[0], a + 1, length, a + 1 + length, length
#define PREP_N3 if (count != 8) { return 1; } rm_solar_site site; memcpy(&site, a + 2, sizeof(site)); XLOPER12 q = multi(items, a + 2, 6);
#define INVOKE_N3 a[0], a[1], &q
#define NATIVE_N3 a[0], a[1], &site
#define PREP_S3 if (count != 3) { return 1; } 
#define INVOKE_S3 a[0], a[1], a[2]
#define NATIVE_S3 a[0], a[1], a[2]
#define PREP_T2 if (count != 17) { return 1; } rm_solar_geocentric geo; rm_solar_site site; memcpy(&geo, a, sizeof(geo)); memcpy(&site, a + 11, sizeof(site)); XLOPER12 q = multi(items, a, 11); XLOPER12 r = multi(items + 11, a + 11, 6);
#define INVOKE_T2 &q, &r
#define NATIVE_T2 &geo, &site
#define UDF(fn, id, shape, help) static int replay_##fn(HMODULE library, const double *a, size_t count, const double *expected, size_t outputs, int32_t status) { \
    typedef XLOPER12 *(WINAPI *Function)(PARAMS_##shape); Function call; LOAD(call, library, "xll_" #fn); \
    XLOPER12 items[256]; (void)items; (void)count; PREP_##shape \
    if (call == NULL) { return 1; } \
    const XLOPER12 *actual = call(INVOKE_##shape); \
    if (actual == NULL) { return 1; } \
    if (status != 0) { return actual->xltype != xltypeErr || actual->val.err != ((status % 256 == 1 || status % 256 == 2) ? xlerrNum : xlerrValue); } \
    OUT_##shape native = {0}; double flat[11] = {0}; \
    if (rm_solar_##fn(NATIVE_##shape, &native, NULL) != 0 || outputs * sizeof(double) != sizeof(native)) { return 1; } \
    (void)memcpy(flat, &native, sizeof(native)); \
    if (outputs > 1 && (actual->xltype != xltypeMulti || actual->val.array.rows != 1 || actual->val.array.columns != (int32_t)outputs || actual->val.array.lparray == NULL)) { return 1; } \
    for (size_t i = 0; i < outputs; ++i) { \
        const XLOPER12 *field = outputs == 1 ? actual : &actual->val.array.lparray[i]; \
        if (field->xltype != xltypeNum || !same_bits(field->val.num, expected[i]) || !same_bits(field->val.num, flat[i])) { return 1; } \
    } return 0; \
}
#include "udf_list.h"
#undef UDF
static int decode(char *text, double *values, size_t capacity, size_t *count) {
    *count = 0;
    if (strcmp(text, "-") == 0) { return 1; }
    char *context = NULL;
    for (const char *part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
        char *end = NULL;
        if (strlen(part) != 16 || *count == capacity) { return 0; }
        uint64_t bits = strtoull(part, &end, 16);
        if (*end != '\0') { return 0; }
        (void)memcpy(&values[(*count)++], &bits, sizeof(bits));
    } return 1;
}
/* Later work (part 3): single-diode exports that have no UDF yet. The check fails if this list changes. */
static const char *const pending_udfs[] = {"desoto_parameters", "current_at_voltage", "voltage_at_current", "open_circuit_voltage", "short_circuit_current", "max_power_point"};
static int is_pending(const char *name) {
    for (size_t i = 0; i < sizeof(pending_udfs) / sizeof(pending_udfs[0]); ++i) { if (strcmp(pending_udfs[i], name) == 0) { return 1; } } return 0;
}
static int udf_problem(const char *name) {
    int found = 0;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) { if (strcmp(rows[i].proc + 4, name) == 0) { found = 1; } }
    if (found == is_pending(name)) { (void)fprintf(stderr, "UDF and pending list disagree: rm_solar_%s\n", name); return 1; }
    return 0;
}
static int coverage(const char *fixtures) {
    char path[2048]; (void)snprintf(path, sizeof(path), "%s/../../capi/include/ricemath_solar.h", fixtures);
    FILE *header = fopen(path, "r"); if (header == NULL) { return 1; }
    char line[2048]; int missing = 0; size_t pending_seen = 0;
    while (fgets(line, sizeof(line), header) != NULL) {
        char *name = strstr(line, "int32_t rm_solar_"); if (name == NULL) { continue; }
        name += strlen("int32_t rm_solar_"); char *end = strchr(name, '('); if (end == NULL) { continue; } *end = '\0';
        if (strstr(name, "_f32") != NULL || strcmp(name, "error_kind") == 0) { continue; }
        missing += udf_problem(name); pending_seen += (size_t)is_pending(name);
    }
    if (pending_seen != sizeof(pending_udfs) / sizeof(pending_udfs[0])) { (void)fprintf(stderr, "Pending list does not match the header\n"); ++missing; }
    (void)fclose(header); return missing;
}
typedef int (*Replay)(HMODULE, const double *, size_t, const double *, size_t, int32_t);
#define UDF(fn, symbol, shape, help) {#fn, replay_##fn},
static const struct { const char *name; Replay call; } replayers[] = {
#include "udf_list.h"
};
#undef UDF
static Replay find_replay(unsigned id) {
    for (size_t i = 0; i < sizeof(replayers) / sizeof(replayers[0]); ++i) { if (strcmp(function_names[id], replayers[i].name) == 0) { return replayers[i].call; } }
    return NULL;
}
typedef struct { unsigned records; unsigned replayed; unsigned skipped; unsigned differences; unsigned valid[sizeof(function_names) / sizeof(function_names[0])]; } Counts;
static int replay_line(HMODULE library, char *line, Counts *counts) {
    char *c[8] = {0}; char *context = NULL; size_t columns = 0;
    for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL && columns < 8; part = strtok_s(NULL, "\t\r\n", &context)) { c[columns++] = part; }
    if (columns != 8 || strcmp(c[0], "R") != 0) { return 1; } ++counts->records;
    if (strcmp(c[1], "f32") == 0) { return 0; }
    unsigned id = (unsigned)strtoul(c[2], NULL, 10); double args[256] = {0}; double expected[11] = {0}; size_t count = 0; size_t outputs = 0;
    if (strcmp(c[1], "f64") != 0 || id >= sizeof(function_names) / sizeof(function_names[0]) || !decode(c[4], args, 256, &count) || !decode(c[5], expected, 11, &outputs)) { return 1; }
    int32_t status = (int32_t)strtol(c[6], NULL, 10); Replay call = find_replay(id);
    if (call == NULL) { ++counts->skipped; return 0; } ++counts->replayed;
    if (call(library, args, count, expected, outputs, status) != 0) {
        if (counts->differences < 10) { (void)fprintf(stderr, "Difference: %s %s\n", function_names[id], c[3]); } return 1;
    }
    if (status == 0) { ++counts->valid[id]; } return 0;
}
static int replay(HMODULE library, const char *file, const char *fixtures) {
    FILE *input = fopen(file, "r"); if (input == NULL) { (void)fprintf(stderr, "Missing results: %s\n", file); return 1; }
    char line[16384]; Counts counts = {0}; unsigned end_count = 0; int ended = 0;
    while (fgets(line, sizeof(line), input) != NULL) {
        if (ended) { ++counts.differences; break; }
        if (strncmp(line, "END ", 4) == 0) { end_count = (unsigned)strtoul(line + 4, NULL, 10); ended = 1; continue; }
        counts.differences += (unsigned)replay_line(library, line, &counts);
    }
    int failed = ferror(input); (void)fclose(input);
    for (size_t i = 0; i < sizeof(function_names) / sizeof(function_names[0]); ++i) { if (find_replay((unsigned)i) != NULL && counts.valid[i] == 0) { (void)fprintf(stderr, "No valid replay: %s\n", function_names[i]); ++counts.differences; } }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences\n", counts.replayed, counts.skipped, counts.differences);
    int missing = coverage(fixtures);
    return failed || !ended || end_count != counts.records || counts.differences != 0 || missing != 0;
}
