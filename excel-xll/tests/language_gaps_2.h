#ifndef RICEMATH_XLL_LANGUAGE_GAPS_2_H
#define RICEMATH_XLL_LANGUAGE_GAPS_2_H

typedef XLOPER12 *(WINAPI *GapNoArgs)(void);
typedef XLOPER12 *(WINAPI *GapOptions)(double, double, double, double, double);
static int gap2_length_row(HMODULE dll, const char *line, const char *tab, unsigned *rows) {
    const char *const lengths[] = {"dop853_work_len", "radau5_work_len", "radau5_fd_work_len"};
    for (size_t i = 0; i < 3; ++i) {
        char prefix[100]; (void)snprintf(prefix, sizeof prefix, "%s::%s(", i == 0 ? "dop853" : "radau5", lengths[i]);
        if (strncmp(line, prefix, strlen(prefix)) != 0) { continue; }
        double n = 0;
        if (gap_numbers(line + strlen(prefix), tab, &n, 1) != 1) { return 0; }
        char symbol[100]; (void)snprintf(symbol, sizeof symbol, "xll_%s", lengths[i]);
        RESOLVE(One, call, symbol);
        if (call == NULL) { return 0; }
        number(call(n), strtod(tab + 1, NULL));
        invalid(call(-1)); invalid(call(0.5)); invalid(call(16777217)); invalid(call(__builtin_nan("")));
        invalid(call(__builtin_inf())); ++rows[i];
    }
    return 1;
}
static int gap2_tableau_row(HMODULE dll, const char *line, const char *tab, unsigned *rows) {
    if (strncmp(line, "radau5::radau5_tableau::<f64>()", 29) != 0) { return 1; }
    double expected[12] = {0};
    if (gap_numbers(tab + 1, line + strlen(line), expected, 12) != 12) { return 0; }
    RESOLVE(GapNoArgs, tableau, "xll_radau5_tableau");
    if (tableau == NULL) { return 0; }
    vector_equals(tableau(), expected, 12); ++rows[3]; return 1;
}
/* Given generated plain API rows, when the UDFs run, then every result matches bit for bit. */
static int gap2_replay(HMODULE dll) {
    unsigned rows[4] = {0};
    FILE *file = fopen("tests/data/plain_api.tsv", "r");
    if (file == NULL) { return 0; }
    char line[4096]; int ok = 1;
    while (fgets(line, sizeof line, file) != NULL) {
        const char *tab = strchr(line, '\t'); if (tab == NULL) { continue; }
        if (!gap2_length_row(dll, line, tab, rows)) { ok = 0; }
        if (!gap2_tableau_row(dll, line, tab, rows)) { ok = 0; }
    }
    if (ferror(file)) { ok = 0; }
    if (fclose(file) != 0) { ok = 0; }
    for (size_t i = 0; i < 4; ++i) { if (rows[i] != 1) { ok = 0; } }
    puts(ok ? "XLL language gaps 2: 4 generated rows replayed" : "XLL language gaps 2: replay failed");
    return ok;
}
/* Given worksheet method IDs, when stages are requested, then valid IDs match C and invalid IDs fail. */
static void gap2_methods(HMODULE dll) {
    RESOLVE(One, call, "xll_method_stages"); check(call != NULL); if (call == NULL) { return; }
    for (int32_t method = 0; method <= 10; ++method) {
        size_t expected = 0; check(rm_ode_method_stages(method, &expected, NULL) == 0);
        number(call(method), (double)expected);
    }
    invalid(call(-1)); invalid(call(11)); invalid(call(0.5)); invalid(call(16777217));
    invalid(call(__builtin_nan(""))); invalid(call(__builtin_inf()));
}
/* Given scalar option fields, when validation runs, then C-valid fields return zero and bad fields give #NUM!. */
static void gap2_options(HMODULE dll) {
    RESOLVE(GapOptions, call, "xll_validate_options"); check(call != NULL); if (call == NULL) { return; }
    rm_ode_options options = {0}; check(rm_ode_default_options(&options, NULL) == 0); options.max_step = 1;
    check(rm_ode_validate_options(&options, NULL) == 0);
    number(call(options.rtol, options.atol, options.first_step, options.max_step, options.max_steps), 0);
    number(call(0, 1, 0, 1, 1), 0);
    number(call(1, 0, 0, 1, 16777216), 0);
    invalid(call(0, 0, 0, 1, 1));
    invalid(call(-1, 0, 0, 1, 1)); invalid(call(0, -1, 0, 1, 1));
    invalid(call(1, 0, -1, 1, 1)); invalid(call(1, 0, 0, 0, 1));
    invalid(call(1, 0, 0, 1, 0)); invalid(call(1, 0, 0, 1, 1.5)); invalid(call(1, 0, 0, 1, 16777217));
    double bad[] = {__builtin_nan(""), __builtin_inf(), -__builtin_inf()};
    for (size_t i = 0; i < 3; ++i) {
        invalid(call(bad[i], 0, 0, 1, 1)); invalid(call(1, bad[i], 0, 1, 1));
        invalid(call(1, 0, bad[i], 1, 1)); invalid(call(1, 0, 0, bad[i], 1));
        invalid(call(1, 0, 0, 1, bad[i]));
    }
}
/* Given the native library, when version is requested twice, then both worksheet strings equal C. */
static void gap2_version(HMODULE dll) {
    RESOLVE(GapNoArgs, call, "xll_version"); check(call != NULL); if (call == NULL) { return; }
    check(equal(call(), rm_ode_version())); check(equal(call(), rm_ode_version()));
}
#endif
