#ifndef RICEMATH_XLL_LANGUAGE_GAPS_H
#define RICEMATH_XLL_LANGUAGE_GAPS_H
#include <errno.h>
/* Replay the task's worksheet-compatible functions from generated plain API data. */
typedef XLOPER12 *(WINAPI *DopNorm)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double);
static const char *const gap_lengths[] = {
    "bdf_band_work_len", "bdf_fd_work_len", "bdf_work_len", "dae_band_work_len",
    "dae_consistent_start_fd_work_len", "dae_consistent_start_work_len", "dae_fd_work_len", "dae_work_len"
};
static size_t gap_numbers(const char *text, const char *end, double *values, size_t capacity) {
    size_t n = 0;
    while (text < end) {
        text += strcspn(text, "0123456789+-.\t");
        if (text >= end || n == capacity) { break; }
        char *next = NULL; errno = 0;
        double value = strtod(text, &next);
        if (next == text || errno != 0) { return 0; }
        values[n] = value; ++n; text = next;
    }
    return n;
}
static void gap_length_checks(Calls call, int band, const double *v, double expected) {
    number(band ? call.three(v[0], v[1], v[2]) : call.one(v[0]), expected);
    invalid(band ? call.three(-1, v[1], v[2]) : call.one(-1));
    invalid(band ? call.three(1.5, v[1], v[2]) : call.one(1.5));
    invalid(band ? call.three(16777217, v[1], v[2]) : call.one(16777217));
    invalid(band ? call.three(__builtin_nan(""), v[1], v[2]) : call.one(__builtin_nan("")));
    if (band) { invalid(call.three(v[0], -1, v[2])); invalid(call.three(v[0], v[1], 0.5)); }
}
static int gap_length_row(HMODULE dll, const char *line, const char *tab, unsigned *seen_rows) {
    for (size_t i = 0; i < sizeof gap_lengths / sizeof gap_lengths[0]; ++i) {
        char prefix[100];
        const char *module = i < 3 ? "bdf" : "dae";
        (void)snprintf(prefix, sizeof prefix, "%s::%s(", module, gap_lengths[i]);
        if (strncmp(line, prefix, strlen(prefix)) != 0) { continue; }
        int band = i == 0 || i == 3; double values[3] = {0};
        size_t count = gap_numbers(line + strlen(prefix), tab, values, 3);
        if (count != (band ? 3U : 1U)) { return 0; }
        char symbol[100]; (void)snprintf(symbol, sizeof symbol, "xll_%s", gap_lengths[i]);
        Calls call = {.address = GetProcAddress(dll, symbol)};
        if (call.address == NULL) { fprintf(stderr, "XLL missing export: %s\n", symbol); return 0; }
        gap_length_checks(call, band, values, strtod(tab + 1, NULL));
        ++seen_rows[i]; return 1;
    }
    return 1;
}
static int gap_norm_row(HMODULE dll, const char *line, const char *tab) {
    double values[10] = {0}; const char *args = strchr(line, '(');
    if (args == NULL || gap_numbers(args + 1, tab, values, 10) != 10) { return 0; }
    double atol = values[8]; double rtol = values[9];
    XLOPER12 cells[8] = {0};
    for (size_t i = 0; i < 8; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    XLOPER12 e5 = make_range(cells, 2); XLOPER12 e3 = make_range(cells + 2, 2);
    XLOPER12 y0 = make_range(cells + 4, 2); XLOPER12 y1 = make_range(cells + 6, 2);
    RESOLVE(DopNorm, call, "xll_dop853_error_norm");
    if (call == NULL) { fprintf(stderr, "XLL missing export: xll_dop853_error_norm\n"); return 0; }
    number(call(&e5, &e3, &y0, &y1, atol, rtol), strtod(tab + 1, NULL));
    invalid(call(&e5, &e3, &y0, &y1, -1, rtol));
    invalid(call(&e5, &e3, &y0, &y1, atol, __builtin_nan("")));
    e3.val.array.columns = 1; invalid(call(&e5, &e3, &y0, &y1, atol, rtol)); e3.val.array.columns = 2;
    y0.val.array.columns = 1; invalid(call(&e5, &e3, &y0, &y1, atol, rtol)); y0.val.array.columns = 2;
    y1.val.array.columns = 1; invalid(call(&e5, &e3, &y0, &y1, atol, rtol)); y1.val.array.columns = 2;
    XLOPER12 text = {.xltype = xltypeStr}; XLOPER12 bad = make_range(&text, 1);
    invalid(call(&bad, &e3, &y0, &y1, atol, rtol));
    XLOPER12 nan_cell = {.xltype = xltypeNum, .val.num = __builtin_nan("")};
    XLOPER12 nan_range = make_range(&nan_cell, 1);
    invalid(call(&nan_range, &e3, &y0, &y1, atol, rtol));
    return 1;
}
/* Given generated reference rows, every new UDF must replay them and reject invalid inputs. */
static int gap_replay(HMODULE dll) {
    FILE *file = fopen("tests/data/plain_api.tsv", "r");
    if (file == NULL) { return 0; }
    char line[4096]; unsigned seen_rows[8] = {0}; unsigned norms = 0; int ok = 1;
    while (fgets(line, sizeof line, file) != NULL) {
        const char *tab = strchr(line, '\t'); if (tab == NULL) { continue; }
        if (!gap_length_row(dll, line, tab, seen_rows)) { ok = 0; }
        if (strncmp(line, "dop853::dop853_error_norm(", 26) == 0) {
            if (!gap_norm_row(dll, line, tab)) { ok = 0; } ++norms;
        }
    }
    if (ferror(file)) { ok = 0; }
    if (fclose(file) != 0) { ok = 0; }
    for (size_t i = 0; i < 8; ++i) { if (seen_rows[i] != 1) { ok = 0; } }
    if (norms != 1) { ok = 0; }
    rm_ode_options defaults = {0};
    if (rm_ode_default_options(&defaults, NULL) != 0 || defaults.max_step != __builtin_inf()) { ok = 0; }
    puts(ok ? "XLL language gaps: 9 generated rows replayed" : "XLL language gaps: replay failed");
    return ok;
}
#endif
