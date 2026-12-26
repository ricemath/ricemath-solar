# Bulk call: one C call for a whole column. See docs/guide/bulk-data.md for the rules.

#' Run a function of the bulk table on whole columns.
#'
#' `inputs` is a list of numeric vectors or data frame columns, one for each input of the
#' function, in the order of the plain function. A vector of length 1 is used for every row.
#' The result is a list with `value` (a bad row is NA) and `status` (0 ok, 1 invalid input,
#' 2 no value). One call goes to the C library.
#'
#' Statistics are optional named arguments. They are calculated by the C library in the same
#' pass, not in R. `summary = TRUE` asks for count, failed, mean, std_dev and the smallest and
#' largest value with their row; `limits` is a numeric vector of limits (rows below and at or
#' above each); `histogram = c(low, high, bins)` gives bin counts. `first_row` is the number of
#' the first row of this call in the whole table (rows count from 0). `values = FALSE` returns
#' no value vector (`value` is NULL). With a statistics argument the result has a field `stats`
#' (a list with the fields `summary`, `limits` and `histogram`); with none, the result is the
#' same as before.
bulk_call <- function(name, inputs, summary = FALSE, limits = NULL, histogram = NULL,
                      first_row = 0, values = TRUE) {
  inputs <- lapply(as.list(inputs), as.double)
  if (!isTRUE(summary) && is.null(limits) && is.null(histogram) && isTRUE(values)) {
    return(.Call(C_bulk_call, name, unname(inputs)))
  }
  if (!is.null(limits)) limits <- as.double(limits)
  if (!is.null(histogram)) {
    histogram <- as.double(histogram)
    if (length(histogram) != 3) stop("histogram must be c(low, high, bins)")
  }
  res <- .Call(C_bulk_call_stats, name, unname(inputs), isTRUE(summary), limits, histogram,
               as.double(first_row), isTRUE(values))
  class(res$stats) <- "ricemath_bulk_stats"
  res
}

#' Add the statistics `b` to the statistics `a` (the library does the work).
#'
#' Both come from `bulk_call` with the same arguments. The result is the statistics of the
#' joined rows. Use it for chunks of a file or for parts that ran on different workers.
bulk_stats_merge <- function(a, b) {
  res <- .Call(C_bulk_stats_merge, unclass(a), unclass(b))
  class(res) <- "ricemath_bulk_stats"
  res
}

# Number of calls to rm_solar_bulk_call since the package loaded (for tests).
bulk_calls_made <- function() .Call(C_bulk_calls_made)
