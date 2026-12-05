#ifndef RICEMATH_XLL_TEST_DOCS_H
#define RICEMATH_XLL_TEST_DOCS_H

/* Included after the harness helpers: keep the guide tied to registered names and UDF results. */
static int docs_example(HMODULE dll, char lines[4][160]) {
    /* Native argument vectors are translated to Excel ranges by invoke. */
    XLOPER12 cells[6] = {0};
    const size_t ids[] = {0, 22, 24, 4};
    const char *const labels[] = {"ERROR_NORM", "MATRIX_NORM1", "ROSENBROCK23_WORK_LEN", "WORK_LEN"};
    const double inputs[4][6] = {
        {0.1, 0.01, 1, 0.2, 2, 2}, {2, 1, 2, 3, 4, 0}, {2, 0, 0, 0, 0, 0}, {-1, 2, 0, 0, 0, 0}
    };
    for (size_t i = 0; i < 4; ++i) {
        for (size_t j = 0; j < 6; ++j) { cells[j].xltype = xltypeNum; cells[j].val.num = inputs[i][j]; }
        XLOPER12 value = invoke(dll, ids[i], cells, 6);
        if (i == 3) {
            if (value.xltype != xltypeErr || value.val.err != xlerrNum) { return 0; }
            (void)snprintf(lines[i], 160, "ODE.%s: #NUM!", labels[i]);
        } else {
            if (value.xltype != xltypeNum) { return 0; }
            (void)snprintf(lines[i], 160, "ODE.%s: %.12g", labels[i], value.val.num);
        }
    }
    for (size_t i = 0; i < 4; ++i) { puts(lines[i]); }
    return 1;
}
static int docs_line(FILE *file, const char *expected, size_t line_number) {
    char actual[2048];
    if (fgets(actual, sizeof actual, file) == NULL) {
        fprintf(stderr, "XLL documentation line %llu: expected '%s', found end of file\n", (unsigned long long)line_number, expected);
        return 0;
    }
    actual[strcspn(actual, "\r\n")] = '\0';
    if (strcmp(actual, expected) == 0) { return 1; }
    fprintf(stderr, "XLL documentation line %llu: expected '%s', found '%s'\n", (unsigned long long)line_number, expected, actual);
    return 0;
}
static int docs_names(const char *line, unsigned *documented) {
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        char row[128]; (void)snprintf(row, sizeof row, "| `%s` |", names[i]);
        if (strncmp(line, row, strlen(row)) == 0) { ++documented[i]; return 1; }
    }
    if (strncmp(line, "| `ODE.", 7) != 0) { return 1; }
    fprintf(stderr, "XLL documentation: unregistered function row: %s", line);
    return 0;
}
static int docs_check(HMODULE dll, const char *path) {
    char example[4][160];
    if (!docs_example(dll, example)) { fprintf(stderr, "XLL documentation example UDF failed\n"); return 0; }
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "XLL documentation: cannot open %s\n", path); return 0; }
    unsigned documented[sizeof names / sizeof names[0]] = {0};
    char line[2048]; size_t line_number = 0; int example_count = 0; int ok = 1;
    while (fgets(line, sizeof line, file) != NULL) {
        ++line_number;
        if (!docs_names(line, documented)) { ok = 0; break; }
        line[strcspn(line, "\r\n")] = '\0';
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") != 0) { continue; }
        ++example_count;
        ok = docs_line(file, "```text", ++line_number);
        for (size_t i = 0; i < 4 && ok; ++i) { ok = docs_line(file, example[i], ++line_number); }
        if (ok) { ok = docs_line(file, "```", ++line_number); }
        if (!ok) { break; }
    }
    if (ferror(file)) { fprintf(stderr, "XLL documentation: read failed\n"); ok = 0; }
    if (fclose(file) != 0) { ok = 0; }
    if (example_count != 1) { fprintf(stderr, "XLL documentation: expected one example marker, found %d\n", example_count); ok = 0; }
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (documented[i] != 1) { fprintf(stderr, "XLL documentation: expected one function row for %s, found %u\n", names[i], documented[i]); ok = 0; }
    }
    return ok;
}

#endif
