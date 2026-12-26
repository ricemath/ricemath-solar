# Bulk statistics: the library calculates them; here they are compared with a second pass in R
# over the stored results (the same check as the Python tests of the rows of BULK-4).
ghi_col <- function() c(seq(100, 1099, length.out = 40), -1, 5000, NA_real_)

second_pass <- function(r) {
  ok <- r$status == 0L
  list(count = sum(ok), failed = sum(!ok), v = r$value[ok], rows = which(ok) - 1)
}

test_that("summary, limits and histogram agree with a second pass over the results", {
  col <- ghi_col()
  r <- bulk_call("ross_temperature", list(col, 20, 45), summary = TRUE, limits = c(25, 40),
                 histogram = c(20, 60, 8))
  full <- bulk_call("ross_temperature", list(col, 20, 45))
  expect_identical(r$value, full$value)
  expect_identical(r$status, full$status)
  p <- second_pass(full)
  s <- r$stats$summary
  expect_equal(s$count, p$count)
  expect_equal(s$failed, p$failed)
  expect_equal(s$mean, mean(p$v), tolerance = 1e-12)
  expect_equal(s$std_dev, sd(p$v), tolerance = 1e-12)
  expect_identical(s$min, min(p$v))
  expect_identical(s$max, max(p$v))
  expect_equal(s$min_row, p$rows[which.min(p$v)])
  expect_equal(s$max_row, p$rows[which.max(p$v)])
  l <- r$stats$limits
  expect_equal(l$below, vapply(c(25, 40), function(x) sum(p$v < x), 0))
  expect_equal(l$at_or_above, vapply(c(25, 40), function(x) sum(p$v >= x), 0))
  h <- r$stats$histogram
  expect_equal(h$below, sum(p$v < 20))
  expect_equal(h$above, sum(p$v >= 60))
  expect_equal(sum(h$counts) + h$below + h$above, p$count)
})

test_that("statistics only: no value vector, same statistics", {
  col <- ghi_col()
  a <- bulk_call("ross_temperature", list(col, 20, 45), summary = TRUE)
  b <- bulk_call("ross_temperature", list(col, 20, 45), summary = TRUE, values = FALSE)
  expect_null(b$value)
  expect_identical(a$stats$summary[1:8], b$stats$summary[1:8])
})

test_that("a call with no statistics argument has the fields it had before", {
  r <- bulk_call("ross_temperature", list(c(800, 600), 20, 45))
  expect_identical(names(r), c("value", "status"))
})

test_that("chunks keep the row numbers of the whole table", {
  col <- ghi_col()
  whole <- bulk_call("ross_temperature", list(col, 20, 45), summary = TRUE)
  n <- 20
  b <- bulk_call("ross_temperature", list(col[(n + 1):length(col)], 20, 45), summary = TRUE,
                 first_row = n)
  expect_true(b$stats$summary$max_row >= n)
  expect_equal(b$stats$summary$max, whole$stats$summary$max)
  expect_equal(b$stats$summary$max_row, whole$stats$summary$max_row)
})

test_that("merge of two parts equals the statistics of the joined rows", {
  col <- ghi_col()
  args <- list(summary = TRUE, limits = c(25, 40), histogram = c(20, 60, 8))
  whole <- do.call(bulk_call, c(list("ross_temperature", list(col, 20, 45)), args))
  n <- 17
  a <- do.call(bulk_call, c(list("ross_temperature", list(col[1:n], 20, 45)), args))
  b <- do.call(bulk_call, c(list("ross_temperature", list(col[(n + 1):length(col)], 20, 45)),
                            args, first_row = n))
  m <- bulk_stats_merge(a$stats, b$stats)
  w <- whole$stats
  expect_equal(m$summary$count, w$summary$count)
  expect_equal(m$summary$failed, w$summary$failed)
  expect_equal(m$summary$min, w$summary$min)
  expect_equal(m$summary$max, w$summary$max)
  expect_equal(m$summary$min_row, w$summary$min_row)
  expect_equal(m$summary$max_row, w$summary$max_row)
  expect_equal(m$summary$mean, w$summary$mean, tolerance = 1e-12)
  expect_equal(m$summary$std_dev, w$summary$std_dev, tolerance = 1e-12)
  expect_equal(m$limits, w$limits)
  expect_equal(m$histogram$counts, w$histogram$counts)
  expect_equal(m$histogram$below, w$histogram$below)
})

test_that("zero rows and all rows failed", {
  z <- bulk_call("ross_temperature", list(numeric(0), numeric(0), numeric(0)), summary = TRUE)
  expect_equal(z$stats$summary$count, 0)
  expect_equal(z$stats$summary$failed, 0)
  f <- bulk_call("ross_temperature", list(c(-1, -2, -3), 20, 45), summary = TRUE)
  expect_equal(f$stats$summary$count, 0)
  expect_equal(f$stats$summary$failed, 3)
})

test_that("bad statistics arguments are R errors", {
  expect_error(bulk_call("ross_temperature", list(1, 20, 45), histogram = c(1, 2)))
})
