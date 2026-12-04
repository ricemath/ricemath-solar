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
static struct { const char *proc; const char *name; const char *type; const char *help; unsigned seen; } rows[] = {
#include "udf_list.h"
};
#undef UDF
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
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (function == xlGetName && count == 0 && result != NULL) {
        result->xltype = xltypeStr; result->val.str = module; return xlretSuccess;
    }
    if (function == xlFree && count == 1) { ++freed; return xlretSuccess; }
    if (function == xlCoerce && count == 2 && args != NULL && result != NULL) { *result = *args[0]; return xlretSuccess; }
    if (function != xlfRegister || count != 10 || args == NULL || result == NULL) { return 1; }
    for (size_t index = 0; index < sizeof(rows) / sizeof(rows[0]); ++index) {
        if (!equal(args[1], rows[index].proc)) { continue; }
        ++rows[index].seen;
        check(equal(args[0], "test.xll") && equal(args[2], rows[index].type) && equal(args[3], rows[index].name), "registration name/type");
        check(equal(args[6], "ricemath solar") && equal(args[9], rows[index].help), "registration category/help");
        check(args[5]->xltype == xltypeNum && args[5]->val.num == 1.0, "worksheet function");
        result->xltype = reject_registration ? xltypeErr : xltypeNum;
        result->val.num = 1.0; return xlretSuccess;
    }
    check(0, "unexpected registration"); return 1;
}
static int same_bits(double left, double right) {
    uint64_t left_bits = 0;
    uint64_t right_bits = 0;
    (void)memcpy(&left_bits, &left, sizeof(left_bits));
    (void)memcpy(&right_bits, &right, sizeof(right_bits));
    return left_bits == right_bits;
}
// NOLINTNEXTLINE(bugprone-suspicious-include): The fixed gate compiles harness.c alone; replay is part of this translation unit.
#include "replay.c"
int main(int argc, char **argv) {
    check(rm_solar_error_kind(0) == 0, "C success kind");
    wchar_t path[1024];
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { (void)fprintf(stderr, "LoadLibraryW: %lu\n", GetLastError()); return 2; }
    typedef int (WINAPI *Lifecycle)(void);
    typedef XLOPER12 *(WINAPI *Manager)(const XLOPER12 *);
    Lifecycle open; LOAD(open, library, "xlAutoOpen");
    Lifecycle close; LOAD(close, library, "xlAutoClose");
    Manager manager; LOAD(manager, library, "xlAddInManagerInfo12");
    check(open != NULL && close != NULL && manager != NULL, "lifecycle exports");
    if (open == NULL || close == NULL || manager == NULL) { (void)FreeLibrary(library); return 2; }
    check(open() == 1 && freed == 1, "open and free module name");
    check(sizeof(rows) / sizeof(rows[0]) == 54, "all 54 C exports have UDF rows");
    for (size_t index = 0; index < sizeof(rows) / sizeof(rows[0]); ++index) { check(rows[index].seen == 1, "each UDF registered once"); }
    check(argc >= 4 && replay(library, argv[2], argv[3]) == 0, "fixture replay and C export coverage");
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
