# Bulk call: the fixture rows through one C call, with the bad rows marked NA and a status code.
fixture_path <- function() {
  env <- Sys.getenv("RICEMATH_SOLAR_FIXTURES", "")
  if (nzchar(env)) return(env)
  here <- normalizePath(testthat::test_path("."), mustWork = FALSE)
  file.path(dirname(dirname(dirname(here))), "tests", "fixtures", "values.tsv")
}

read_rows <- function() {
  path <- fixture_path()
  skip_if_not(file.exists(path), "fixture file not found outside a checkout")
  read.delim(path, comment.char = "#", colClasses = "character",
             na.strings = character(0), check.names = FALSE)
}

in_table <- function(fn) {
  r <- tryCatch(bulk_call(fn, list(1)), error = function(e) conditionMessage(e))
  !(is.character(r) && grepl("no function of the table", r))
}

args_of <- function(r) {
  a <- unlist(r[paste0("a", 1:10)])
  as.numeric(a[a != "-"])
}

test_that("fixture rows agree with the plain call and a bad row is NA with its code", {
  rows <- read_rows()
  rows <- rows[rows[["variant"]] == "-", , drop = FALSE]
  checked <- 0
  bad <- 0
  for (fn in unique(rows[["function"]])) {
    if (!exists(fn, mode = "function") || !in_table(fn)) next
    part <- rows[rows[["function"]] == fn, , drop = FALSE]
    good <- part[part$error == "-", , drop = FALSE]
    fail <- part[part$error != "-", , drop = FALSE]
    n <- if (nrow(good) > 0) length(args_of(good[1, ])) else 0
    if (n == 0) next
    good <- good[vapply(seq_len(nrow(good)), function(i) length(args_of(good[i, ])) == n, TRUE), , drop = FALSE]
    mat <- t(vapply(seq_len(nrow(good)), function(i) args_of(good[i, ]), numeric(n)))
    if (n == 1) mat <- matrix(mat, ncol = 1)
    if (nrow(fail) > 0 && length(args_of(fail[1, ])) == n) {
      mat <- rbind(mat, args_of(fail[1, ]))
      bad <- bad + 1
    }
    got <- bulk_call(fn, as.data.frame(mat))
    last <- nrow(mat)
    for (i in seq_len(nrow(good))) {
      want <- do.call(fn, as.list(mat[i, ]))
      expect_identical(got$value[i], want, label = paste(fn, i))
      expect_identical(got$status[i], 0L)
    }
    if (nrow(mat) > nrow(good)) {
      expect_true(is.na(got$value[last]), label = fn)
      expect_true(got$status[last] %in% c(1L, 2L), label = fn)
    }
    checked <- checked + 1
  }
  expect_gt(checked, 10)
  expect_gt(bad, 3)
})

test_that("one C call is made for a column of 1000 rows", {
  ghi <- seq(100, 1099, length.out = 1000)
  before <- ricemathsolar:::bulk_calls_made()
  r <- bulk_call("ross_temperature", list(ghi, 20, 45))
  expect_equal(ricemathsolar:::bulk_calls_made() - before, 1L)
  expect_length(r$value, 1000)
})

test_that("an input of length 1 is used for every row", {
  ghi <- c(800, 600, 400)
  r <- bulk_call("ross_temperature", list(ghi, 20, 45))
  expect_identical(r$status, c(0L, 0L, 0L))
  expect_identical(r$value, vapply(ghi, ross_temperature, 0, 20, 45))
  r2 <- bulk_call("ross_temperature", list(ghi, rep(20, 3), rep(45, 3)))
  expect_identical(r2$value, r$value)
})

test_that("a failed row is NA, the others are not changed", {
  r <- bulk_call("ross_temperature", data.frame(ghi = c(800, -1, 400), t = 20, n = 45))
  expect_identical(r$status, c(0L, 1L, 0L))
  expect_true(is.na(r$value[2]))
  expect_identical(r$value[3], ross_temperature(400, 20, 45))
})

test_that("call errors are R errors", {
  expect_error(bulk_call("no_such_function", list(1)), "no function of the table")
  expect_error(bulk_call("ross_temperature", list(c(1, 2, 3), c(1, 2))))
  expect_error(bulk_call("ross_temperature", list(1, 2)))
  expect_length(bulk_call("ross_temperature", list(numeric(0), numeric(0), numeric(0)))$value, 0)
})
