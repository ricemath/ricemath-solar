# Uncertain scalars for the scoped functions, through the C _propagate exports.
#
# A caller value is an object of S3 class "uncertain". Its nominal value and standard deviation
# are read with the accessors nominal() and std_dev() that the caller defines (the caller's
# environment is searched first); a list element of the same names is the fallback. No package
# is imported and no dependency is added. The result is built with the caller's operators
# `+`, `-` and `*`:
#   result = value + sum(g[i] * (x[i] - nominal(x[i])))
# so every correlation that the caller class tracks survives the call. When the caller defines
# covariance(x, y), the correlation matrix given to C is built from it; without it, two inputs
# that are identical() have correlation 1 and every other pair has correlation 0.
# The plain path (no classed argument) never reaches this file.

.plain_args <- structure(list(), class = "ricemathsolar_plain")

# output field names of the functions that return several numbers
.unc_outputs <- list(
  ineichen_perez = c("ghi", "dni", "dhi"), erbs = c("ghi", "dni", "dhi"),
  boland = c("ghi", "dni", "dhi"), orgill_hollands = c("ghi", "dni", "dhi"),
  perez_components = c("isotropic", "circumsolar", "horizon"),
  tracker_surface = c("surface_tilt", "surface_azimuth"),
  spa_geocentric = c("heliocentric_longitude", "heliocentric_latitude", "radius_vector",
                     "nutation_longitude", "nutation_obliquity", "true_obliquity",
                     "apparent_longitude", "apparent_sidereal_time", "right_ascension",
                     "declination", "equation_of_time"),
  solar_position = c("hour_angle", "right_ascension", "declination", "elevation_uncorrected",
                     "elevation", "zenith", "azimuth"),
  sun_rise_transit_set = c("transit", "sunrise", "sunset"),
  analytic_sun_position = c("zenith", "azimuth"))
.unc_site <- c("latitude", "longitude", "elevation", "pressure", "temperature",
               "atmospheric_refraction")

.unc_condition <- function(message, class, ...)
  structure(class = c(class, "error", "condition"), list(message = message, call = NULL, ...))

.unc_is <- function(x) inherits(x, "uncertain")

.unc_get <- function(name, x, env) {
  f <- get0(name, envir = env, mode = "function", inherits = TRUE)
  if (!is.null(f)) return(f(x))
  unclass(x)[[name]]
}

# Flatten the arguments to real inputs in plain order; a site is spread into its six fields.
.unc_flatten <- function(fname, args) {
  items <- list(); names_ <- character()
  add <- function(n, v) { items[[length(items) + 1L]] <<- v; names_ <<- c(names_, n) }
  for (n in names(args)) {
    v <- args[[n]]
    if (n == "site") {
      if (length(v) != 6L) stop(.unc_condition("site must have six fields", "ricemathsolar_type_error"))
      for (i in 1:6) add(.unc_site[i], if (is.list(v) && !.unc_is(v)) v[[i]] else v[i])
    } else if (n == "backtrack") {
      next
    } else if (.unc_is(v)) {
      add(n, v)
    } else if (is.list(v) || (is.numeric(v) && length(v) != 1L)) {
      stop(.unc_condition(sprintf("%s: argument '%s' is an array; uncertain elements are not accepted", fname, n),
                          "ricemathsolar_type_error"))
    } else {
      add(n, v)
    }
  }
  list(items = items, names = names_)
}

.unc_corr <- function(items, sigma, env) {
  n <- length(items)
  unc <- vapply(items, .unc_is, logical(1))
  cov <- get0("covariance", envir = env, mode = "function", inherits = TRUE)
  m <- diag(1, n)
  for (i in seq_len(n)) for (j in seq_len(i - 1L)) {
    if (!(unc[i] && unc[j])) next
    r <- 0
    if (identical(items[[i]], items[[j]])) r <- 1
    else if (!is.null(cov) && sigma[i] > 0 && sigma[j] > 0) r <- cov(items[[i]], items[[j]]) / (sigma[i] * sigma[j])
    m[i, j] <- m[j, i] <- r
  }
  if (all(m[row(m) != col(m)] == 0)) NULL else as.double(m)
}

.unc_raise <- function(res, names_) {
  status <- res[[1]]
  field <- res[[3]]
  position <- if (status >= 256L) bitwShiftR(status, 8L) - 1L else NA_integer_
  if (!nzchar(field) && !is.na(position) && position >= 0L && position < length(names_)) field <- names_[position + 1L]
  kind <- res[[2]]
  reason <- res[[4]]
  msg <- sprintf("ricemathsolar %s: %s%s%s (status %d)", kind, if (nzchar(field)) field else "input",
                 if (nzchar(reason)) ": " else "", reason, status)
  stop(.unc_condition(msg, c(paste0("ricemathsolar_", gsub("[^a-z0-9]+", "_", tolower(kind))), "ricemathsolar_error"),
                      input = field))
}

.unc_note_text <- function(res, k, names_) {
  note <- res[[7]][k]
  position <- bitwShiftR(note, 8L) - 1L
  text <- if (nzchar(res[[8]][k])) res[[8]][k] else "near a limit"
  if (position >= 0L && position < length(names_)) list(text = text, input = names_[position + 1L]) else list(text = text, input = NA_character_)
}

.uncertain_call <- function(fname, args, env) {
  if (!any(vapply(args, function(a) .unc_is(a) || (is.list(a) && any(vapply(a, .unc_is, logical(1)))), logical(1))))
    return(.plain_args)
  flat <- .unc_flatten(fname, args)
  items <- flat$items; names_ <- flat$names
  n <- length(items)
  value <- vapply(items, function(v) if (.unc_is(v)) as.double(.unc_get("nominal", v, env)) else as.double(v), 0)
  sigma <- vapply(items, function(v) if (.unc_is(v)) as.double(.unc_get("std_dev", v, env)) else 0, 0)
  fields <- .unc_outputs[[fname]]
  n_out <- if (is.null(fields)) 1L else length(fields)
  res <- .Call(C_propagate, fname, value, sigma, .unc_corr(items, sigma, env),
               if (is.null(args$backtrack)) NULL else as.numeric(args$backtrack) != 0, n_out)
  if (res[[1]] != 0L) .unc_raise(res, names_)
  labels <- if (is.null(fields)) fname else fields
  out <- vector("list", n_out); reasons <- list()
  for (k in seq_len(n_out)) {
    kind <- bitwAnd(res[[7]][k], 255L)
    if (kind == 2L) {
      info <- .unc_note_text(res, k, names_)
      reasons[[labels[k]]] <- if (is.na(info$input)) info$text else sprintf("%s (input %s)", info$text, info$input)
      out[[k]] <- NA_real_
      next
    }
    if (kind == 1L) {
      info <- .unc_note_text(res, k, names_)
      warning(structure(class = c("near_limit", "warning", "condition"),
                        list(message = sprintf("%s: %s: %s%s", fname, labels[k], info$text,
                                               if (is.na(info$input)) "" else sprintf(" (input %s)", info$input)),
                             call = NULL, inputs = info$input, field = labels[k])))
    }
    total <- res[[5]][k]
    for (i in seq_len(n)) {
      if (!.unc_is(items[[i]])) next
      nom <- .unc_get("nominal", items[[i]], env)
      total <- total + res[[9]][(k - 1L) * n + i] * (items[[i]] - nom)
    }
    out[[k]] <- total
  }
  if (is.null(fields)) {
    if (length(reasons)) stop(.unc_condition(sprintf("ricemathsolar no value: %s: %s", fname, reasons[[1]]),
                                             "ricemathsolar_no_value", input = fname))
    return(out[[1]])
  }
  names(out) <- fields
  structure(out, unavailable = reasons, class = "uncertain_record")
}

#' @export
print.uncertain_record <- function(x, ...) {
  for (n in names(x)) {
    cat(n, ": ", sep = "")
    if (n %in% names(attr(x, "unavailable"))) cat("NA (unavailable: ", attr(x, "unavailable")[[n]], ")\n", sep = "")
    else { print(x[[n]], ...) }
  }
  invisible(x)
}
