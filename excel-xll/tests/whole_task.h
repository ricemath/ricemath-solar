/* Given worked days and polar night, When the UDF runs, Then cells match native C bits. */
static void panel_energy_checks(HMODULE library) {
    typedef XLOPER12 *(WINAPI *PanelDay)(PARAMS_PD);
    PanelDay call; LOAD(call, library, "xll_panel_energy_day");
    check(call != NULL, "panel energy export");
    if (call == NULL) { return; }
    const double seasons[4][5] = {{6, 30, 3, 1440, 48}, {12, 60, 2.5, 1440, 48}, {6, 30, 3, 288, 48}, {12, 30, 3, 1440, 85}};
    for (size_t row = 0; row < 4; ++row) {
        const double *a = seasons[row];
        rm_solar_site site = {a[4], 11, 500, 954.6, 12, 0.5667};
        rm_solar_panel panel = {a[1], 180, 10, 0.2};
        rm_solar_clear_sky sky = {a[2], 0.2, 1361, 69.2};
        double s[6]; double p[4]; double k[4];
        (void)memcpy(s, &site, sizeof(s)); (void)memcpy(p, &panel, sizeof(p)); (void)memcpy(k, &sky, sizeof(k));
        XLOPER12 items[14]; XLOPER12 sr = multi(items, s, 6);
        XLOPER12 pr = multi(items + 6, p, 4); XLOPER12 kr = multi(items + 10, k, 4);
        rm_solar_panel_energy_day_record expected = {0};
        check(rm_solar_panel_energy_day(2026, (uint32_t)a[0], 21, 1, &site, &panel, &sky, (uint32_t)a[3], &expected, NULL) == 0, "panel energy native record");
        double values[9]; (void)memcpy(values, &expected, sizeof(values));
        if (!expected.has_peak_hour) { values[6] = 0.0; }
        const XLOPER12 *actual = call(2026, a[0], 21, 1, &sr, &pr, &kr, a[3]);
        check(actual != NULL && actual->xltype == xltypeMulti && actual->val.array.rows == 1 && actual->val.array.columns == 9, "panel energy nine cells");
        if (actual == NULL || actual->xltype != xltypeMulti || actual->val.array.lparray == NULL) { continue; }
        for (size_t i = 0; i < 9; ++i) {
            const XLOPER12 *cell = &actual->val.array.lparray[i];
            check(cell->xltype == xltypeNum && same_bits(cell->val.num, values[i]), "panel energy native bits");
        }
        actual = call(2026.5, a[0], 21, 1, &sr, &pr, &kr, a[3]);
        check(actual->xltype == xltypeErr && actual->val.err == xlerrNum, "panel energy fractional year");
        actual = call(2026, a[0], 21, 1, NULL, &pr, &kr, a[3]);
        check(actual->xltype == xltypeErr && actual->val.err == xlerrValue, "panel energy null range");
        pr.val.array.columns = 3;
        actual = call(2026, a[0], 21, 1, &sr, &pr, &kr, a[3]);
        check(actual->xltype == xltypeErr && actual->val.err == xlerrValue, "panel energy range size");
        pr.val.array.columns = 4; items[6].val.num = -1;
        actual = call(2026, a[0], 21, 1, &sr, &pr, &kr, a[3]);
        check(actual->xltype == xltypeErr && actual->val.err == xlerrNum, "panel energy invalid tilt");
    }
}
