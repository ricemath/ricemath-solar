#include "xll_abi.h"
#include "ricemath_solar.h"
#include <windows.h> // NOLINT(misc-include-cleaner): Windows umbrella supplies platform prerequisites.
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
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
#define PARAMS_5 double a, double b, double c, double d, double e
#define PARAMS_6 PARAMS_5, double f
#define PARAMS_7 PARAMS_6, double g
#define ARGS_5 a, b, c, d, e
#define ARGS_6 ARGS_5, f
#define ARGS_7 ARGS_6, g
#define UDF(fn, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(PARAMS_##shape); \
    XLOPER12 *WINAPI xll_##fn(PARAMS_##shape) { \
        double value = 0.0; \
        int32_t code = rm_solar_##fn(ARGS_##shape, &value, NULL); \
        return finish(code, value); \
    }
#include "udf_list.h"
#undef UDF
/* Excel strings have a UTF-16 length prefix, with no terminator requirement. */
static void string(XLOPER12 *value, XCHAR *buffer, const char *text) {
    size_t length = strlen(text);
    if (length > 255) { length = 255; }
    for (size_t index = 0; index < length; ++index) { buffer[index + 1] = (unsigned char)text[index]; }
    buffer[0] = (XCHAR)length;
    value->xltype = xltypeStr; value->val.str = buffer;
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
#define UDF(fn, id, shape, help) success = register_udf(&module, "xll_" #fn, TYPE_##shape, "SOLAR." #id, help) && success;
#include "udf_list.h"
#undef UDF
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
