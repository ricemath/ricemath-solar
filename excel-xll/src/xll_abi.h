/* Own declarations of Excel C API interface facts; 64-bit Windows only.
 * No Microsoft SDK header is used. XCHAR is one UTF-16 code unit.
 * The largest union member is a single reference: 2-byte count, 2-byte
 * alignment, four 4-byte coordinates = 20 bytes, rounded to 24 for 8-byte
 * pointer/double alignment. xltype follows at 24; tail alignment makes 32.
 */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#if !defined(_WIN64)
#error "The XLL requires 64-bit Windows"
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t xbool;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 ABI");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeErr = 16,
       xltypeMulti = 64, xltypeInt = 2048, xlerrValue = 15, xlerrNum = 36,
       xlretSuccess = 0, xlSpecial = 0x4000, xlFree = xlSpecial,
       xlCoerce = xlSpecial + 2, xlGetName = xlSpecial + 9, xlfRegister = 149 };
#define TYPE_5 "QBBBBB$"
#define TYPE_6 "QBBBBBB$"
#define TYPE_7 "QBBBBBBB$"
#endif
