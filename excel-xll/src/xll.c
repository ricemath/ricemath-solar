#include "xll_abi.h"
#include "ricemath_solar.h"
#include "ricemath_solar_uncertain.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <limits.h>
#define UDF(fn, id, shape, help)
#include "udf_list.h"
#undef UDF
typedef int (WINAPI *Callback)(int, int, XLOPER12 **, XLOPER12 *);
static Callback callback;
static _Thread_local XLOPER12 result;
static int Excel12v(int function, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback == NULL ? 1 : callback(function, count, args, out);
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = rm_solar_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_SOLAR_INVALID_INPUT || kind == RM_SOLAR_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
typedef struct { double *values; uint32_t count; } Slice;
static int read_values(const XLOPER12 *input, Slice *slice) {
    XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 copy = {0};
    XLOPER12 *args[] = {&copy, &type};
    if (input == NULL) { return 0; }
    copy = *input;
    XLOPER12 coerced = {0};
    if (Excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    int valid = 0;
    if (coerced.xltype == xltypeMulti && coerced.val.array.rows > 0 && coerced.val.array.columns > 0 && coerced.val.array.lparray != NULL) {
        uint64_t count = (uint64_t)coerced.val.array.rows * (uint64_t)coerced.val.array.columns;
        if (count <= UINT32_MAX && count <= SIZE_MAX / sizeof(double)) {
            slice->values = malloc((size_t)count * sizeof(double));
            if (slice->values != NULL) {
                slice->count = (uint32_t)count; valid = 1;
                for (uint32_t index = 0; index < slice->count; ++index) {
                    if (coerced.val.array.lparray[index].xltype != xltypeNum) { valid = 0; break; }
                    slice->values[index] = coerced.val.array.lparray[index].val.num;
                }
            }
        }
    }
    XLOPER12 *release[] = {&coerced};
    (void)Excel12v(xlFree, NULL, 1, release);
    return valid;
}
static int integer(double value, double low, double high) {
    return value >= low && value <= high && (double)(int64_t)value == value;
}
static XLOPER12 *finish_values(int32_t code, const void *value, size_t bytes) {
    size_t count = bytes / sizeof(double);
    static _Thread_local XLOPER12 fields[11];
    double numbers[11] = {0};
    if (code != 0) { return finish(code, 0.0); }
    (void)memcpy(numbers, value, count * sizeof(double));
    if (count == 1) { return finish(0, numbers[0]); }
    for (size_t index = 0; index < count; ++index) { fields[index].xltype = xltypeNum; fields[index].val.num = numbers[index]; }
    result.xltype = xltypeMulti; result.val.array.lparray = fields;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result;
}
#define CALL_1(fn) rm_solar_##fn(a, &value, NULL)
#define CALL_2(fn) rm_solar_##fn(a, b, &value, NULL)
#define CALL_3(fn) rm_solar_##fn(a, b, c, &value, NULL)
#define CALL_4(fn) rm_solar_##fn(a, b, c, d, &value, NULL)
#define CALL_5(fn) rm_solar_##fn(a, b, c, d, e, &value, NULL)
#define CALL_6(fn) rm_solar_##fn(a, b, c, d, e, f, &value, NULL)
#define CALL_7(fn) rm_solar_##fn(a, b, c, d, e, f, g, &value, NULL)
#define CALL_8(fn) rm_solar_##fn(a, b, c, d, e, f, g, h, &value, NULL)
#define CALL_DS(fn) rm_solar_##fn(a, b, c, d, e, f, g, h, i, j, &value, NULL)
#define CALL_M5(fn) rm_solar_##fn(a, b, c, d, e, &value, NULL)
#define CALL_C3(fn) rm_solar_##fn(a, b, c, &value, NULL)
#define CALL_C5(fn) rm_solar_##fn(a, b, c, d, e, &value, NULL)
#define CALL_P8(fn) rm_solar_##fn(a, b, c, d, e, f, g, h, &value, NULL)
#define CALL_S3(fn) rm_solar_##fn(a, b, c, &value, NULL)
#define CALL_A3(fn) rm_solar_##fn(a, b, c, &value, NULL)
#define CALL_G2(fn) rm_solar_##fn(a, b, &value, NULL)
#define CALL_J3(fn) (integer(a, INT32_MIN, INT32_MAX) && integer(b, 0, UINT32_MAX) ? rm_solar_##fn((int32_t)a, (uint32_t)b, c, &value, NULL) : RM_SOLAR_INVALID_INPUT)
#define CALL_B7(fn) (integer(g, INT32_MIN, INT32_MAX) ? rm_solar_##fn(a, b, c, d, e, f, (int32_t)g, &value, NULL) : RM_SOLAR_INVALID_INPUT)
#define CALL_T2(fn) (read_values(a, &u) && u.count == 11 && read_values(b, &v) && v.count == 6 ? topocentric(u.values, v.values, &value) : RM_SOLAR_INVALID_INPUT)
#define CALL_N3(fn) (read_values(c, &u) && u.count == 6 ? position_##fn(a, b, u.values, &value) : RM_SOLAR_INVALID_INPUT)
#define CALL_D3(fn) CALL_N3(fn)
#define CALL_L2(fn) (read_values(b, &u) && u.count == 6 ? rm_solar_##fn(a, u.values, &value, NULL) : RM_SOLAR_INVALID_INPUT)
#define CALL_L3(fn) (read_values(b, &u) && read_values(c, &v) ? rm_solar_##fn(a, u.values, u.count, v.values, v.count, &value, NULL) : RM_SOLAR_INVALID_INPUT)
static int32_t topocentric(const double *geo, const double *site, rm_solar_topocentric *out) {
    rm_solar_geocentric g; rm_solar_site s;
    (void)memcpy(&g, geo, sizeof(g)); (void)memcpy(&s, site, sizeof(s));
    return rm_solar_spa_topocentric(&g, &s, out, NULL);
}
static int32_t position_solar_position(double jd, double dt, const double *site, rm_solar_topocentric *out) {
    rm_solar_site s; (void)memcpy(&s, site, sizeof(s)); return rm_solar_solar_position(jd, dt, &s, out, NULL);
}
static int32_t position_sun_rise_transit_set(double jd, double dt, const double *site, rm_solar_sun_times *out) {
    rm_solar_site s; (void)memcpy(&s, site, sizeof(s)); return rm_solar_sun_rise_transit_set(jd, dt, &s, out, NULL);
}
#define UDF(fn, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(PARAMS_##shape); \
    XLOPER12 *WINAPI xll_##fn(PARAMS_##shape) { \
        OUT_##shape value = {0}; Slice u = {0}; Slice v = {0}; \
        int32_t code = CALL_##shape(fn); \
        free(u.values); free(v.values); return finish_values(code, &value, sizeof(value)); \
    }
#include "udf_list.h"
#undef UDF
__declspec(dllexport) XLOPER12 *WINAPI xll_panel_energy_day(PARAMS_PD);
XLOPER12 *WINAPI xll_panel_energy_day(PARAMS_PD) {
    Slice s = {0}; Slice p = {0}; Slice k = {0};
    int32_t code = RM_SOLAR_UNKNOWN_ERROR;
    rm_solar_panel_energy_day_record out = {0};
    double values[9] = {0};
    if (read_values(site, &s) && s.count == 6 && read_values(panel, &p) && p.count == 4 && read_values(sky, &k) && k.count == 4) {
        code = RM_SOLAR_INVALID_INPUT;
        if (integer(year, INT32_MIN, INT32_MAX) && integer(month, 0, UINT32_MAX) && integer(day, 0, UINT32_MAX) && integer(steps, 0, UINT32_MAX)) {
            rm_solar_site native_site; rm_solar_panel native_panel; rm_solar_clear_sky native_sky;
            (void)memcpy(&native_site, s.values, sizeof(native_site));
            (void)memcpy(&native_panel, p.values, sizeof(native_panel));
            (void)memcpy(&native_sky, k.values, sizeof(native_sky));
            code = rm_solar_panel_energy_day((int32_t)year, (uint32_t)month, (uint32_t)day, offset, &native_site, &native_panel, &native_sky, (uint32_t)steps, &out, NULL);
            if (code == 0) {
                (void)memcpy(values, &out, sizeof(values));
                if (!out.has_peak_hour) { values[6] = 0.0; }
            }
        }
    }
    free(s.values); free(p.values); free(k.values);
    return finish_values(code, values, sizeof(values));
}

/* Excel strings have a UTF-16 length prefix, with no terminator requirement. */
static void string(XLOPER12 *value, XCHAR *buffer, const char *text) {
    size_t length = strlen(text);
    if (length > 255) { length = 255; }
    for (size_t index = 0; index < length; ++index) { buffer[index + 1] = (unsigned char)text[index]; }
    buffer[0] = (XCHAR)length;
    value->xltype = xltypeStr; value->val.str = buffer;
}
/* A _U result is one row for each output: value, std_dev, note. An unavailable output has #N/A
 * in the first two cells and the reason in the note cell. A refused call gives the error cell of
 * a plain call; an XLL error cell holds no text. */
enum { xlerrNA = 42, U_ROWS = 11, U_CELLS = 3 * U_ROWS };
static XLOPER12 *finish_measured(int32_t code, const double *value, const double *std_dev, const int32_t *note, size_t rows) {
    static _Thread_local XLOPER12 cells[U_CELLS];
    static _Thread_local XCHAR texts[U_ROWS][256];
    if (code != 0 || rows == 0 || rows > U_ROWS) { return finish(code != 0 ? code : RM_SOLAR_UNKNOWN_ERROR, 0.0); }
    for (size_t row = 0; row < rows; ++row) {
        XLOPER12 *cell = &cells[3 * row];
        const int32_t kind = note[row] & 255;
        const int unavailable = kind == RM_SOLAR_NOTE_UNAVAILABLE;
        for (size_t column = 0; column < 2; ++column) {
            cell[column].xltype = unavailable ? xltypeErr : xltypeNum;
            if (unavailable) { cell[column].val.err = xlerrNA; }
            else { cell[column].val.num = column == 0 ? value[row] : std_dev[row]; }
        }
        string(&cell[2], texts[row], note[row] == 0 ? "" : rm_solar_note_text(note[row]));
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)rows; result.val.array.columns = 3; return &result;
}
#include "udf_uncertain.h"
__declspec(dllexport) XLOPER12 *WINAPI xll_version(void);
XLOPER12 *WINAPI xll_version(void) {
    static _Thread_local XCHAR text[256];
    string(&result, text, rm_solar_version());
    return &result;
}
static int register_udf(XLOPER12 *module, const char *proc, const char *type, const char *name, const char *help) {
    const char *texts[] = {proc, type, name, "", "", "ricemath solar", "", "", help};
    XCHAR buffers[9][256];
    XLOPER12 values[9] = {0};
    XLOPER12 *args[10] = {module};
    XLOPER12 registered = {0};
    for (size_t index = 0; index < 9; ++index) {
        if (index == 4) { values[index].xltype = xltypeNum; values[index].val.num = 1.0; }
        else { string(&values[index], buffers[index], texts[index]); }
        args[index + 1] = &values[index];
    }
    return Excel12v(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype == xltypeNum;
}
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(callback) == sizeof(address), "Windows function pointers");
    (void)memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int success = 1;
    success &= register_udf(&module, "xll_version", "Q$", "SOLAR.VERSION", "C library version text");
    success &= register_udf(&module, "xll_panel_energy_day", TYPE_PD, "SOLAR.PANEL_ENERGY_DAY", HELP_PD);
#define UDF(fn, id, shape, help) success &= register_udf(&module, "xll_" #fn, TYPE_##shape, "SOLAR." #id, help);
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, type, help) success &= register_udf(&module, "xll_" #fn "_u", type, "SOLAR." #id, help);
#include "udf_uncertain_list.h"
#undef UDFU
    XLOPER12 *args[] = {&module};
    (void)Excel12v(xlFree, NULL, 1, args);
    return success;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1.0) { return finish(RM_SOLAR_UNKNOWN_ERROR, 0.0); }
    string(&result, name, "ricemath solar"); return &result;
}
