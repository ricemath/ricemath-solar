# Replays tests/data/disc.tsv through the R package and tests one invalid input.
disc_path <- function() {
  here <- normalizePath(testthat::test_path("."), mustWork = FALSE)
  file.path(dirname(dirname(dirname(here))), "tests", "data", "disc.tsv")
}

test_that("the DISC reference rows agree with the R package", {
  path <- disc_path()
  skip_if_not(file.exists(path), "reference file not found outside a checkout")
  rows <- read.delim(path, comment.char = "#", colClasses = "character",
                     na.strings = character(0), check.names = FALSE)
  checked <- 0
  errors <- 0
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    a <- unlist(r[paste0("a", 1:10)])
    a <- as.numeric(a[a != "-"])
    if (r$error != "-") {
      expect_error(do.call(r[["function"]], as.list(a)), info = paste(i))
      errors <- errors + 1
      next
    }
    got <- do.call(r[["function"]], as.list(a))
    tol <- as.numeric(r$k) * 2^-52 * as.numeric(r$scale)
    expect_lte(abs(got - as.numeric(r$o)), tol, label = paste(r[["function"]], i))
    checked <- checked + 1
  }
  expect_gt(checked, 100)
  expect_gt(errors, 0)
})

test_that("a zenith of 90 degrees is an error", {
  expect_error(disc(500, 90, 1361, 1), "zenith")
})
