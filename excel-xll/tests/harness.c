/* Given the XLL, check registration and bit equality against the C library. */
#include "xll_abi.h"
#include "ricemath_solar.h"
#include <stdio.h>
#include <wchar.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include <float.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <fileapi.h>
#include <stddef.h>
#include <stdint.h>
#define LOAD(target, module, name) { \
    FARPROC address = GetProcAddress(module, name); \
    _Static_assert(sizeof(target) == sizeof(address), "Windows function pointers"); \
    (void)memcpy((void *)&(target), (const void *)&address, sizeof(target)); \
}
#define UDF(fn, id, shape, help)
#include "udf_list.h"
#undef UDF
#define UDF(fn, id, shape, help) {"xll_" #fn, "SOLAR." #id, TYPE_##shape, help, 0},
typedef struct { const char *proc; const char *name; const char *type; const char *help; unsigned seen; } Row;
static Row rows[] = {
    {"xll_version", "SOLAR.VERSION", "Q$", "C library version text", 0},
    {"xll_panel_energy_day", "SOLAR.PANEL_ENERGY_DAY", TYPE_PD, HELP_PD, 0},
#include "udf_list.h"
};
#undef UDF
#define UDFU(fn, id, type, help) {"xll_" #fn "_u", "SOLAR." #id "", type, help, 0},
static Row urows[] = {
#include "udf_uncertain_list.h"
};
#undef UDFU
static unsigned failures;
static unsigned freed;
static int reject_registration;
static void check(int condition, const char *message) {
    if (!condition) { (void)fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static int equal(const XLOPER12 *value, const char *text) {
    size_t length = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != length) { return 0; }
    for (size_t index = 0; index < length; ++index) {
        if (value->val.str[index + 1] != (unsigned char)text[index]) { return 0; }
    }
    return 1;
}
static int register_row(Row *table, size_t count, XLOPER12 **args, XLOPER12 *result) {
    for (size_t index = 0; index < count; ++index) {
        if (!equal(args[1], table[index].proc)) { continue; }
        ++table[index].seen;
        check(equal(args[0], "test.xll") && equal(args[2], table[index].type) && equal(args[3], table[index].name), "registration name/type");
        check(equal(args[6], "ricemath solar") && equal(args[9], table[index].help), "registration category/help");
        check(args[5]->xltype == xltypeNum && args[5]->val.num == 1.0, "worksheet function");
        result->xltype = reject_registration ? xltypeErr : xltypeNum;
        result->val.num = 1.0; return 1;
    }
    return 0;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (function == xlGetName && count == 0 && result != NULL) {
        result->xltype = xltypeStr; result->val.str = module; return xlretSuccess;
    }
    if (function == xlFree && count == 1) { ++freed; return xlretSuccess; }
    if (function == xlCoerce && count == 2 && args != NULL && result != NULL) { *result = *args[0]; return xlretSuccess; }
    if (function != xlfRegister || count != 10 || args == NULL || result == NULL) { return 1; }
    if (register_row(rows, sizeof(rows) / sizeof(rows[0]), args, result)) { return xlretSuccess; }
    if (register_row(urows, sizeof(urows) / sizeof(urows[0]), args, result)) { return xlretSuccess; }
    check(0, "unexpected registration"); return 1;
}
static int same_bits(double left, double right) {
    uint64_t left_bits = 0;
    uint64_t right_bits = 0;
    (void)memcpy(&left_bits, &left, sizeof(left_bits));
    (void)memcpy(&right_bits, &right, sizeof(right_bits));
    return left_bits == right_bits;
}
#include "replay.h"
#include "docs.h"
#include "uncertain.h"
#include "diode.h"
#include "whole_task.h"
static void adapter_checks(HMODULE library) {
    typedef XLOPER12 *(WINAPI *Julian)(double, double, double);
    typedef XLOPER12 *(WINAPI *Sapm)(double, const XLOPER12 *);
    Julian julian; LOAD(julian, library, "xll_julian_day");
    Sapm sapm; LOAD(sapm, library, "xll_sapm_iam");
    if (julian == NULL || sapm == NULL) { check(0, "adapter exports"); return; }
    check(julian(2024.5, 1.0, 1.0)->val.err == xlerrNum, "fractional year rejected");
    check(julian(2024.0, DBL_MAX, 1.0)->val.err == xlerrNum, "month range checked before cast");
    const double coefficients[6] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0}; XLOPER12 items[6];
    XLOPER12 input = multi(items, coefficients, 6); input.val.array.rows = 2; input.val.array.columns = 3;
    double expected = 0.0; check(rm_solar_sapm_iam(30.0, coefficients, &expected, NULL) == 0, "SAPM C input");
    const XLOPER12 *actual = sapm(30.0, &input);
    check(actual->xltype == xltypeNum && same_bits(actual->val.num, expected), "row-major 2D coefficients");
    input.val.array.lparray[3].xltype = xltypeStr; actual = sapm(30.0, &input);
    check(actual->xltype == xltypeErr && actual->val.err == xlerrNum, "nonnumeric coefficient rejected");
    check(sapm(30.0, NULL)->xltype == xltypeErr, "null range rejected");
}
int main(int argc, char **argv) {
    check(rm_solar_error_kind(0) == 0, "C success kind");
    wchar_t path[1024];
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 2; }
    /* Resolve from the working directory before the DLL loader searches beside the executable. */
    wchar_t absolute[1024];
    DWORD length = GetFullPathNameW(path, 1024, absolute, NULL);
    if (length == 0 || length >= 1024) { (void)fprintf(stderr, "XLL path resolution failed\n"); return 2; }
    HMODULE library = LoadLibraryW(absolute);
    if (library == NULL) { (void)fprintf(stderr, "LoadLibraryW: %lu\n", GetLastError()); return 2; }
    typedef int (WINAPI *Lifecycle)(void);
    typedef XLOPER12 *(WINAPI *Manager)(const XLOPER12 *);
    Lifecycle open; LOAD(open, library, "xlAutoOpen");
    Lifecycle close; LOAD(close, library, "xlAutoClose");
    Manager manager; LOAD(manager, library, "xlAddInManagerInfo12");
    check(open != NULL && close != NULL && manager != NULL, "lifecycle exports");
    if (open == NULL || close == NULL || manager == NULL) { (void)FreeLibrary(library); return 2; }
    check(open() == 1 && freed == 1, "open and free module name");
    check(sizeof(rows) / sizeof(rows[0]) == 68, "all 68 worksheet exports have UDF rows");
    for (size_t index = 0; index < sizeof(rows) / sizeof(rows[0]); ++index) { check(rows[index].seen == 1, "each UDF registered once"); }
    check(argc >= 4 && replay(library, argv[2], argv[3]) == 0, "fixture replay and C export coverage");
    for (size_t index = 0; index < sizeof(urows) / sizeof(urows[0]); ++index) { check(urows[index].seen == 1, "each _U UDF registered once"); }
    check(argc >= 4 && uncertain_replay(library, argv[3]) == 0, "uncertain reference replay");
    check(argc >= 4 && diode_replay(library, argv[3]) == 0, "single-diode reference replay");
    typedef XLOPER12 *(WINAPI *Version)(void);
    Version version; LOAD(version, library, "xll_version");
    check(version != NULL, "version export");
    if (version != NULL) { check(equal(version(), rm_solar_version()), "version text matches C library"); }
    adapter_checks(library);
    panel_energy_checks(library);
    check(docs_check(library) == 0, "document function list and example");
    XLOPER12 action = {.val.num = 1.0, .xltype = xltypeNum};
    check(equal(manager(&action), "ricemath solar"), "manager name");
    action.val.num = 2.0;
    check(manager(&action)->xltype == xltypeErr && manager(&action)->val.err == xlerrValue, "manager invalid action");
    check(close() == 1, "close");
    reject_registration = 1;
    check(open() == 0, "registration failure propagated");
    check(FreeLibrary(library) != 0, "unload");
    (void)printf("XLL harness: %u UDFs, %u failures\n", (unsigned)(sizeof(rows) / sizeof(rows[0])), failures);
    return failures == 0 ? 0 : 1;
}
