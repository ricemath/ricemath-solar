# Replays tests/data/single_diode.tsv in place (double rows) with the tolerance of the Rust test.
data_path <- function(name) {
  here <- normalizePath(testthat::test_path("."), mustWork = FALSE)
  file.path(dirname(dirname(dirname(here))), "tests", "data", name)
}

test_that("the single-diode reference rows agree with the R package", {
  path <- data_path("single_diode.tsv")
  skip_if_not(file.exists(path), "reference file not found outside a checkout")
  rows <- read.delim(path, comment.char = "#", colClasses = "character",
                     na.strings = character(0), check.names = FALSE)
  counts <- c(desoto_parameters = 10, current_at_voltage = 6, voltage_at_current = 6,
              open_circuit_voltage = 5, short_circuit_current = 5, max_power_point = 5)
  seen <- character(0)
  valid <- 0
  invalid <- 0
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    fn <- r[["function"]]
    a <- as.list(as.numeric(unlist(r[paste0("a", seq_len(counts[[fn]]))])))
    field <- r[["field"]]
    call <- function() {
      out <- do.call(fn, a)
      if (field == "-") out else out[[field]]
    }
    if (r[["error"]] == "-") {
      y <- unname(call())
      o <- as.numeric(r[["o"]])
      tol <- as.numeric(r[["tol"]])
      expect_lte(abs(y - o), tol)
      if (r[["x"]] != "-") {
        x <- as.numeric(r[["x"]])
        expect_lte(abs(y - x), tol + abs(x - o))
      }
      seen <- union(seen, fn)
      valid <- valid + 1
    } else {
      expect_error(call(), sub("^InvalidInput:", "", r[["error"]]), fixed = TRUE)
      invalid <- invalid + 1
    }
  }
  expect_setequal(seen, names(counts))
  expect_gt(valid, 150)
  expect_gt(invalid, 0)
})

test_that("a bad input is an R error and not a crash", {
  expect_error(open_circuit_voltage(-1, 1e-10, 1.8, 0.3, 300), "il")
  expect_error(current_at_voltage(NaN, 6, 1e-10, 1.8, 0.3, 300))
  expect_equal(names(max_power_point(6, 1e-10, 1.8, 0.3, 300)),
               c("v_mp", "i_mp", "p_mp", "i_sc", "v_oc", "fill_factor"))
  expect_equal(names(desoto_parameters(1000, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677)),
               c("il", "i0", "a", "rs", "rsh"))
})
