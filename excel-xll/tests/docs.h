/* Included by harness.c, after the replay code: Given the exported UDFs, When the example runs, Then it equals docs/excel-xll.md. */
#define DOC_PATH "../../docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_LINES 5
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
    Udf1 delta; LOAD(delta, library, "xll_delta_t");
    Udf3 ross; LOAD(ross, library, "xll_ross_temperature");
    if (julian == NULL || air == NULL || ross == NULL || delta == NULL) { return 1; }
    doc_value(lines[0], 160, "SOLAR.JULIAN_DAY(2024, 3, 15.5)", julian(2024.0, 3.0, 15.5));
    doc_value(lines[1], 160, "SOLAR.RELATIVE_AIR_MASS(60)", air(60.0));
    doc_value(lines[2], 160, "SOLAR.ROSS_TEMPERATURE(800, 20, 45)", ross(800.0, 20.0, 45.0));
    doc_value(lines[3], 160, "SOLAR.JULIAN_DAY(2024, 13, 1)", julian(2024.0, 13.0, 1.0));
    doc_value(lines[4], 160, "SOLAR.DELTA_T(2000)", delta(2000.0));
    return 0;
}
typedef struct { int state; size_t next; int failed; } DocScan;
static void doc_scan_line(DocScan *scan, char *line, const char *expected) {
    size_t length = strlen(line);
    while (length > 0 && (line[length - 1] == '\n' || line[length - 1] == '\r')) { line[--length] = '\0'; }
    if (scan->state == 0 && strcmp(line, DOC_MARKER) == 0) { scan->state = 1; return; }
    if (scan->state == 1 && strcmp(line, "```text") == 0) { scan->state = 2; return; }
    if (scan->state != 2) { return; }
    if (strcmp(line, "```") == 0) { scan->state = 3; return; }
    if (scan->failed) { return; }
    if (scan->next >= DOC_LINES) { (void)fprintf(stderr, "Doc example differs: extra line: %s\n", line); scan->failed = 1; return; }
    if (strcmp(line, expected) != 0) { (void)fprintf(stderr, "Doc example differs: %s\n  expected: %s\n", line, expected); scan->failed = 1; }
    ++scan->next;
}
static int doc_ids(const char *text) {
    int failed = 0;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        char id[128]; (void)snprintf(id, sizeof(id), "`%s`", rows[i].name);
        if (strstr(text, id) == NULL) { (void)fprintf(stderr, "Document lacks function: %s\n", rows[i].name); failed = 1; }
    }
    for (size_t i = 0; i < sizeof(urows) / sizeof(urows[0]); ++i) {
        char id[128]; (void)snprintf(id, sizeof(id), "`%s`", urows[i].name);
        if (strstr(text, id) == NULL) { (void)fprintf(stderr, "Document lacks function: %s\n", urows[i].name); failed = 1; }
    }
    return failed;
}
static int docs_check(HMODULE library) {
    char lines[DOC_LINES][160];
    if (doc_example(library, lines) != 0) { (void)fprintf(stderr, "Doc example: missing export\n"); return 1; }
    for (size_t i = 0; i < DOC_LINES; ++i) { (void)printf("%s\n", lines[i]); }
    FILE *file = fopen(DOC_PATH, "r");
    if (file == NULL) { (void)fprintf(stderr, "Missing document: %s\n", DOC_PATH); return 1; }
    static char text[1 << 18]; size_t used = 0; char line[1024]; DocScan scan = {0, 0, 0};
    while (fgets(line, sizeof(line), file) != NULL) {
        size_t length = strlen(line);
        if (used + length < sizeof(text)) { (void)memcpy(text + used, line, length); used += length; text[used] = '\0'; }
        doc_scan_line(&scan, line, lines[scan.next < DOC_LINES ? scan.next : 0]);
    }
    (void)fclose(file);
    if (scan.state != 3 && !scan.failed) { (void)fprintf(stderr, "Doc example block not found after the marker\n"); scan.failed = 1; }
    if (scan.state == 3 && scan.next != DOC_LINES && !scan.failed) { (void)fprintf(stderr, "Doc example differs: %u lines, expected %u\n", (unsigned)scan.next, (unsigned)DOC_LINES); scan.failed = 1; }
    return doc_ids(text) | scan.failed;
}
