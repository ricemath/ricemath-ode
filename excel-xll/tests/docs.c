/* Included by harness.c: keep the guide tied to registered names and UDF results. */
static int docs_example(HMODULE dll, char lines[4][160]) {
    RESOLVE(Norm, norm, "xll_error_norm");
    RESOLVE(MatrixNorm, matrixnorm, "xll_matrix_norm1");
    RESOLVE(One, workspace, "xll_rosenbrock23_work_len");
    RESOLVE(Length, length, "xll_work_len");
    if (norm == NULL || matrixnorm == NULL || workspace == NULL || length == NULL) { return 0; }
    XLOPER12 cells[] = {
        {.val.num = 0.2, .xltype = xltypeNum},
        {.val.num = 2, .xltype = xltypeNum},
        {.val.num = 1, .xltype = xltypeNum},
        {.val.num = 2, .xltype = xltypeNum},
        {.val.num = 3, .xltype = xltypeNum},
        {.val.num = 4, .xltype = xltypeNum}
    };
    XLOPER12 err = make_range(cells, 1);
    XLOPER12 state = make_range(cells + 1, 1);
    XLOPER12 matrix = make_range(cells + 2, 4);
    XLOPER12 value = snapshot(norm(&err, &state, &state, 0.1, 0.01));
    if (value.xltype != xltypeNum) { return 0; }
    (void)snprintf(lines[0], 160, "ODE.ERROR_NORM: %.12g", value.val.num);
    value = snapshot(matrixnorm(&matrix, 2));
    if (value.xltype != xltypeNum) { return 0; }
    (void)snprintf(lines[1], 160, "ODE.MATRIX_NORM1: %.12g", value.val.num);
    value = snapshot(workspace(2));
    if (value.xltype != xltypeNum) { return 0; }
    (void)snprintf(lines[2], 160, "ODE.ROSENBROCK23_WORK_LEN: %.12g", value.val.num);
    value = snapshot(length(-1, 2));
    if (value.xltype != xltypeErr || value.val.err != xlerrNum) { return 0; }
    (void)snprintf(lines[3], 160, "ODE.WORK_LEN: #NUM!");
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
