# Bulk call: one C call for a whole column. See docs/guide/bulk-data.md for the rules.

#' Run a function of the bulk table on whole columns.
#'
#' `inputs` is a list of numeric vectors or data frame columns, one for each input of the
#' function, in the order of the plain function. A vector of length 1 is used for every row.
#' The result is a list with `value` (a bad row is NA) and `status` (0 ok, 1 invalid input,
#' 2 no value). One call goes to the C library.
bulk_call <- function(name, inputs) {
  inputs <- lapply(as.list(inputs), as.double)
  .Call(C_bulk_call, name, unname(inputs))
}

# Number of calls to rm_solar_bulk_call since the package loaded (for tests).
bulk_calls_made <- function() .Call(C_bulk_calls_made)
