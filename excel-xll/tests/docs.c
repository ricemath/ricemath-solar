/* Included by harness.c: Given the exported UDFs, When the example runs, Then it equals docs/excel-xll.md. */
#define DOC_PATH "../../docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_LINES 4
typedef XLOPER12 *(WINAPI *Udf1)(double);
typedef XLOPER12 *(WINAPI *Udf2)(double, double);
typedef XLOPER12 *(WINAPI *Udf3)(double, double, double);
static void doc_value(char *out, size_t size, const char *label, const XLOPER12 *value) {
    if (value != NULL && value->xltype == xltypeNum) { (void)snprintf(out, size, "%s = %.12g", label, value->val.num); }
    else if (value != NULL && value->xltype == xltypeErr) { (void)snprintf(out, size, "%s = %s", label, value->val.err == xlerrNum ? "#NUM!" : "#VALUE!"); }
    else { (void)snprintf(out, size, "%s = no result", label); }
}
static int doc_example(HMODULE library, char lines[DOC_LINES][160]) {
    Udf3 julian; LOAD(julian, library, "xll_julian_day");
    Udf1 air; LOAD(air, library, "xll_relative_air_mass");
    Udf3 ross; LOAD(ross, library, "xll_ross_temperature");
    if (julian == NULL || air == NULL || ross == NULL) { return 1; }
    doc_value(lines[0], 160, "SOLAR.JULIAN_DAY(2024, 3, 15.5)", julian(2024.0, 3.0, 15.5));
    doc_value(lines[1], 160, "SOLAR.RELATIVE_AIR_MASS(60)", air(60.0));
    doc_value(lines[2], 160, "SOLAR.ROSS_TEMPERATURE(800, 20, 45)", ross(800.0, 20.0, 45.0));
    doc_value(lines[3], 160, "SOLAR.JULIAN_DAY(2024, 13, 1)", julian(2024.0, 13.0, 1.0));
    return 0;
}
static int docs_check(HMODULE library) {
    char lines[DOC_LINES][160];
    if (doc_example(library, lines) != 0) { (void)fprintf(stderr, "Doc example: missing export\n"); return 1; }
    for (size_t i = 0; i < DOC_LINES; ++i) { (void)printf("%s\n", lines[i]); }
    FILE *file = fopen(DOC_PATH, "r");
    if (file == NULL) { (void)fprintf(stderr, "Missing document: %s\n", DOC_PATH); return 1; }
    char line[1024]; int failed = 0; int state = 0; size_t next = 0;
    static char text[1 << 18]; size_t used = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        size_t length = strlen(line);
        if (used + length < sizeof(text)) { (void)memcpy(text + used, line, length); used += length; text[used] = '\0'; }
        while (length > 0 && (line[length - 1] == '\n' || line[length - 1] == '\r')) { line[--length] = '\0'; }
        if (state == 0 && strcmp(line, DOC_MARKER) == 0) { state = 1; }
        else if (state == 1 && strcmp(line, "```text") == 0) { state = 2; }
        else if (state == 2 && next < DOC_LINES && !failed) {
            if (strcmp(line, lines[next]) != 0) { (void)fprintf(stderr, "Doc example differs: %s\n  expected: %s\n", line, lines[next]); failed = 1; }
            ++next;
        } else if (state == 2 && strcmp(line, "```") == 0) { state = 3; }
        else if (state == 2 && !failed) { (void)fprintf(stderr, "Doc example differs: extra line: %s\n", line); failed = 1; }
    }
    (void)fclose(file);
    if (state != 3 && !failed) { (void)fprintf(stderr, "Doc example block not found after the marker\n"); failed = 1; }
    if (state == 3 && next != DOC_LINES && !failed) { (void)fprintf(stderr, "Doc example differs: %zu lines, expected %d\n", next, DOC_LINES); failed = 1; }
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        char id[128]; (void)snprintf(id, sizeof(id), "`%s`", rows[i].name);
        if (strstr(text, id) == NULL) { (void)fprintf(stderr, "Document lacks function: %s\n", rows[i].name); failed = 1; }
    }
    return failed;
}
