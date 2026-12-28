/* Test helper: read one decimal text of a reference file into a double with rounding to nearest. */
#include <stdlib.h>

/* The text ends with a space or a NUL. GnuCOBOL NUMVAL-F truncates, which moves an input by one ulp. */
int rmparse_double(const char *text, double *out);

int rmparse_double(const char *text, double *out)
{
    *out = strtod(text, NULL);
    return 0;
}
