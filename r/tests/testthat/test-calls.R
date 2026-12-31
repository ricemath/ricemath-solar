# Direct calls: values, struct results, vectors in, and errors that do not stop R.
site <- c(40, -105, 1600, 840, 11, 0.5667)

test_that("a scalar function returns a number", {
  expect_equal(haurwitz_ghi(30), 888.271335, tolerance = 1e-8)
  expect_equal(julian_day(2024, 6, 21.5), 2460483, tolerance = 1e-12)
  expect_type(ricemath_version(), "character")
})

test_that("a struct function returns a named vector", {
  r <- erbs(800, 30, 1367)
  expect_named(r, c("ghi", "dni", "dhi"))
  expect_equal(unname(r[["ghi"]]), 800)
  s <- solar_position(2460483, 69, site)
  expect_named(s, c("hour_angle", "right_ascension", "declination", "elevation_uncorrected",
                    "elevation", "zenith", "azimuth"))
  g <- spa_geocentric(2460483, 69)
  expect_length(g, 11)
  t <- spa_topocentric(g, site)
  expect_equal(t[["zenith"]], s[["zenith"]])
})

test_that("array arguments work", {
  expect_true(is.finite(sapm_iam(45, c(1, -0.002, 0.0003, -0.00001, 0, 0))))
  expect_equal(table_iam(30, c(0, 60, 90), c(1, 0.9, 0)), 0.95)
})

test_that("bad input gives an R error and R keeps running", {
  expect_error(relative_air_mass(-1), "zenith")
  expect_error(haurwitz_ghi(NaN))
  expect_error(haurwitz_ghi("a"), "one number")
  expect_error(haurwitz_ghi(c(1, 2)), "one number")
  expect_error(solar_position(2460483, 69, c(1, 2)), "numeric vector")
  expect_error(table_iam(30, c(0, 60), c(1)))
  expect_equal(haurwitz_ghi(30), 888.271335, tolerance = 1e-8)
})

test_that("panel_energy_day transports every field of native records", {
  manifest <- testthat::test_path("..", "..", "..", "Cargo.toml")
  skip_if_not(file.exists(manifest), "transport records require a repository checkout")
  records <- system2("nice", c("-n", "10", "cargo", "run", "--offline", "--locked", "-j", "2", "--quiet",
                               "--manifest-path", shQuote(manifest), "--example", "panel_energy_day_records"), stdout = TRUE)
  expect_null(attr(records, "status"))
  expect_length(records, 4)
  fields <- c("beam", "sky_diffuse", "ground_reflected", "plane_energy", "horizontal_energy",
              "peak_irradiance", "peak_hour", "sun_hours", "output_kwh", "has_peak_hour")
  for (line in records) {
    words <- strsplit(trimws(line), " +")[[1]]
    bytes <- as.raw(strtoi(substring(paste0(words, collapse = ""),
                                     seq(1, 29 * 16, 2), seq(2, 29 * 16, 2)), 16))
    v <- readBin(bytes, "double", n = 29, size = 8, endian = "big")
    day <- panel_energy_day(v[1], v[2], v[3], v[4], v[5:10], v[11:14], v[15:18], v[19])
    expect_named(day, fields)
    expected <- v[20:29]
    if (expected[10] == 0) {
      expect_true(is.na(day[["peak_hour"]]))
      expected[7] <- NA_real_
    }
    expect_identical(unname(day), expected)
  }
})

test_that("panel_energy_day rejects malformed dates and integer inputs", {
  site <- c(48, 11, 500, 954.6, 12, 0.5667)
  panel <- c(30, 180, 10, 0.2)
  sky <- c(3, 0.2, 1361, 69.2)
  for (steps in c(1, 24.5, NaN, Inf, -1, 2^32)) {
    expect_error(panel_energy_day(2026, 6, 21, 1, site, panel, sky, steps), "steps")
  }
  expect_error(panel_energy_day(2026, 2, 30, 1, site, panel, sky, 24), "day")
  expect_error(panel_energy_day(2026.5, 6, 21, 1, site, panel, sky, 24), "year")
  expect_error(panel_energy_day(2026, 6, 21, 1, c(1, 2), panel, sky, 24), "numeric vector")
})
