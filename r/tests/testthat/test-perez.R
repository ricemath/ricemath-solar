# Replays tests/data/perez_sky_diffuse.tsv in place (double rows) with the tolerance of the Rust test.
data_path <- function(name) {
  here <- normalizePath(testthat::test_path("."), mustWork = FALSE)
  file.path(dirname(dirname(dirname(here))), "tests", "data", name)
}

test_that("the Perez reference rows agree with the R package", {
  path <- data_path("perez_sky_diffuse.tsv")
  skip_if_not(file.exists(path), "reference file not found outside a checkout")
  rows <- read.delim(path, comment.char = "#", colClasses = "character",
                     na.strings = character(0), check.names = FALSE)
  eps <- 2^-52
  valid <- 0
  invalid <- 0
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    a <- as.list(as.numeric(unlist(r[paste0("a", 1:8)])))
    part <- r[["part"]]
    call <- function() {
      if (part == "-") return(do.call(perez_sky_diffuse, a))
      do.call(perez_components, a)[[as.integer(part) + 1L]]
    }
    if (r[["error"]] == "-") {
      y <- unname(call())
      bound <- as.numeric(r[["k"]]) * eps * as.numeric(r[["scale"]])
      expect_lte(abs(y - as.numeric(r[["o"]])), bound)
      valid <- valid + 1
    } else {
      expect_error(call())
      invalid <- invalid + 1
    }
  }
  expect_gt(valid, 200)
  expect_gt(invalid, 0)
})

test_that("a bad tilt is an error that names the input", {
  expect_error(perez_sky_diffuse(200, 180, 40, 150, 800, 100, 1361, 1.3), "surface_tilt")
  parts <- perez_components(20, 180, 30, 170, 700, 100, 1367, 1.5)
  expect_equal(names(parts), c("isotropic", "circumsolar", "horizon"))
})
