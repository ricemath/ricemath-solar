# Replays the cases of the repository fixture tests/fixtures/values.tsv through the R package.
fixture_path <- function() {
  env <- Sys.getenv("RICEMATH_SOLAR_FIXTURES", "")
  if (nzchar(env)) return(env)
  here <- normalizePath(testthat::test_path("."), mustWork = FALSE)
  file.path(dirname(dirname(dirname(here))), "tests", "fixtures", "values.tsv")
}

call_row <- function(fn, variant, a) {
  if (fn == "julian_day") {
    ym <- as.numeric(strsplit(variant, "/", fixed = TRUE)[[1]])
    return(julian_day(ym[1], ym[2], a[1]))
  }
  if (fn == "solar_position") {
    return(solar_position(a[1], a[2], a[3:8]))
  }
  do.call(fn, as.list(a))
}

test_that("the fixture rows agree with the R package", {
  path <- fixture_path()
  skip_if_not(file.exists(path), "fixture file not found outside a checkout")
  rows <- read.delim(path, comment.char = "#", colClasses = "character",
                     na.strings = character(0), check.names = FALSE)
  rows <- rows[rows[["function"]] != "spa_topocentric", , drop = FALSE]
  checked <- 0
  errors <- 0
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    fn <- r[["function"]]
    if (!exists(fn, mode = "function")) next
    a <- unlist(r[paste0("a", 1:10)])
    a <- as.numeric(a[a != "-"])
    if (r$error != "-") {
      field <- sub("^InvalidInput:", "", r$error)
      msg <- tryCatch({ call_row(fn, r$variant, a); "" }, error = function(e) conditionMessage(e))
      expect_true(nzchar(msg), info = paste(fn, i))
      if (r$error != "NoValue") expect_match(msg, field, fixed = TRUE, info = paste(fn, i))
      errors <- errors + 1
      next
    }
    got <- call_row(fn, r$variant, a)
    if (length(got) > 1) got <- got[[r$variant]]
    want <- as.numeric(r$o)
    scale <- suppressWarnings(as.numeric(r$scale))
    if (is.na(scale)) scale <- max(abs(want), 1)
    tol <- as.numeric(r$k) * 2^-52 * scale
    expect_lte(abs(got - want), tol, label = paste(fn, r$variant, i))
    checked <- checked + 1
  }
  expect_gt(checked, 1000)
  expect_gt(errors, 10)
})
