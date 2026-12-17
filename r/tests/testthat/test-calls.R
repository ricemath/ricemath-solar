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
