/* Own declarations for the 64-bit Windows Excel C interface; no SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union { double num; XCHAR *str; int32_t err; int32_t w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The largest union member occupies 24 bytes, aligned to 8; the 4-byte tag
 * follows at 24, and trailing alignment rounds 28 to 32 bytes on Win64. */
_Static_assert(sizeof(XLOPER12) == 32, "Win64 XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Win64 XLOPER12 tag");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
    xltypeInt = 2048, xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
    xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial + 2,
    xlGetName = xlSpecial + 9, xlfRegister = 149 };
/* MdCallBack12 takes count and argument array before its result pointer. */
typedef int (WINAPI *ExcelCallback12)(int, int, XLOPER12 **, XLOPER12 *);
#endif
