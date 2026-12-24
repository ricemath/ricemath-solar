# Uncertain scalars: an offline caller class "uncertain" with first-order terms on independent atoms.
# Scenarios of tests/features/solar_r_uncertainty.feature.
.atom_count <- 0L
atom <- function(x, s) {
  .atom_count <<- .atom_count + 1L
  id <- paste0("a", .atom_count)
  structure(list(nominal = x, coef = setNames(1, id), sig = setNames(s, id)), class = "uncertain")
}
nominal <- function(x) x$nominal
std_dev <- function(x) if (any(is.nan(x$sig) | x$sig < 0)) x$sig[[1]] else sqrt(sum((x$coef * x$sig)^2))
lin <- function(x, y, sign, nom, ky = 1) {
  cx <- if (inherits(x, "uncertain")) x$coef else numeric()
  cy <- if (inherits(y, "uncertain")) y$coef * sign else numeric()
  sx <- if (inherits(x, "uncertain")) x$sig else numeric()
  sy <- if (inherits(y, "uncertain")) y$sig else numeric()
  ids <- union(names(cx), names(cy))
  coef <- setNames(numeric(length(ids)), ids); sig <- coef
  coef[names(cx)] <- cx; coef[names(cy)] <- coef[names(cy)] + cy
  sig[names(sx)] <- sx; sig[names(sy)] <- sy
  structure(list(nominal = nom, coef = coef, sig = sig), class = "uncertain")
}
nom_of <- function(v) if (inherits(v, "uncertain")) v$nominal else v
`+.uncertain` <- function(e1, e2) lin(e1, e2, 1, nom_of(e1) + nom_of(e2))
`-.uncertain` <- function(e1, e2) lin(e1, e2, -1, nom_of(e1) - nom_of(e2))
`*.uncertain` <- function(e1, e2) {
  k <- if (inherits(e1, "uncertain")) e2 else e1
  u <- if (inherits(e1, "uncertain")) e1 else e2
  structure(list(nominal = u$nominal * k, coef = u$coef * k, sig = u$sig), class = "uncertain")
}
registerS3method("+", "uncertain", `+.uncertain`)
registerS3method("-", "uncertain", `-.uncertain`)
registerS3method("*", "uncertain", `*.uncertain`)
bits <- function(x) paste(writeBin(as.double(x), raw()), collapse = "")

reference_rows <- function() {
  lines <- readLines(file.path("..", "..", "..", "tests", "data", "uncertain_reference.tsv"))[-1]
  lapply(strsplit(lines, "\t", fixed = TRUE), function(c) {
    parts <- strsplit(c[1], ".", fixed = TRUE)[[1]]
    list(name = parts[1], field = if (length(parts) > 1) parts[2] else "",
         v = as.numeric(c[3:9][c[3:9] != "-"]), u = as.numeric(c[10:16][c[10:16] != "-"]),
         expected = as.numeric(c[length(c)]), id = paste0(c[1], c[2]))
  })
}
field_of <- function(r, f, name = "") {
  if (f == "") return(r)
  if (name == "tracker_surface") f <- c(tilt = "surface_tilt", azimuth = "surface_azimuth")[[f]]
  r[[f]]
}

test_that("Plain R compatibility", {
  expect_false(grepl("Imports", paste(readLines(system.file("DESCRIPTION", package = "ricemathsolar")), collapse = "\n")))
  expect_equal(names(formals(erbs)), c("ghi", "zenith", "dni_extra"))
  r <- faiman_temperature(800, 25, 2, 25, 6)
  expect_type(r, "double")
  expect_error(relative_air_mass(-1), "zenith")
  expect_error(haurwitz_ghi("a"), "one number")
  expect_named(erbs(800, 30, 1367), c("ghi", "dni", "dhi"))
})

test_that("R scalar propagation", {
  for (row in reference_rows()) {
    if (!exists(row$name)) next  # delta_t has no R function
    tail <- if (row$name == "tracker_rotation") list(1) else list()
    f <- get(row$name)
    plain <- field_of(do.call(f, c(as.list(row$v), tail)), row$field, row$name)
    atoms <- Map(atom, row$v, row$u)
    got <- suppressWarnings(field_of(do.call(f, c(atoms, tail)), row$field, row$name))
    expect_identical(bits(got$nominal), bits(plain), info = row$id)
    expect_equal(std_dev(got), row$expected, tolerance = 1e-9, info = row$id)
    mixed <- suppressWarnings(field_of(do.call(f, c(c(list(atoms[[1]]), as.list(row$v[-1])), tail)), row$field, row$name))
    expect_identical(bits(mixed$nominal), bits(plain), info = row$id)
  }
  expect_error(faiman_temperature(atom(800, -1), 25, 2, 25, 6), "std_dev")
  expect_error(faiman_temperature(atom(800, NaN), 25, 2, 25, 6), "std_dev")
})

test_that("R correlation across calls", {
  x <- atom(800, 5)
  a <- faiman_temperature(x, 25, 2, 25, 6)
  b <- faiman_temperature(x * 2, 25, 2, 25, 6)
  g <- 1 / 37
  expect_equal(std_dev(a - a), 0)
  expect_equal(std_dev(a - b), 5 * g, tolerance = 1e-9)
  expect_equal(std_dev(a + a), 2 * g * 5, tolerance = 1e-9)
  expect_equal(std_dev(a - (x - x$nominal) * g), 0, tolerance = 1e-9)
})

test_that("R diagnostics", {
  w <- tryCatch(schlick_iam(atom(179, 1)), warning = function(w) w)
  expect_s3_class(w, "near_limit")
  expect_identical(w$inputs, "aoi")
  expect_error(relative_air_mass(atom(120, 1)), "zenith")
  err <- tryCatch(relative_air_mass(atom(120, 1)), error = function(e) e)
  expect_s3_class(err, "ricemathsolar_error")
  e2 <- tryCatch(erbs(list(atom(800, 5), atom(800, 5)), 30, 1367), error = function(e) e)
  expect_s3_class(e2, "ricemathsolar_type_error")
  expect_match(conditionMessage(e2), "array")
  e3 <- tryCatch(haurwitz_ghi(list(atom(30, 1), atom(31, 1))), error = function(e) e)
  expect_s3_class(e3, "ricemathsolar_type_error")
  # a jump makes an output unavailable: NA with a reason; a function with one output gives an error
  r <- tracker_surface(atom(0.2, 1), 10, 180)
  expect_true(is.na(r$surface_azimuth))
  expect_match(attr(r, "unavailable")$surface_azimuth, "unavailable")
  expect_output(print(r), "surface_azimuth: NA \\(unavailable")
  e4 <- tryCatch(erbs_diffuse_fraction(atom(0.22, 0.01)), error = function(e) e)
  expect_s3_class(e4, "ricemathsolar_no_value")
  # a record with an unavailable field prints the reason
  rec <- structure(list(a = 1, b = NA_real_), unavailable = list(b = "jump (input zenith)"), class = "uncertain_record")
  expect_output(print(rec), "unavailable: jump \\(input zenith\\)")
  res <- suppressWarnings(erbs(atom(500, 5), atom(87, 1), 1361))
  expect_s3_class(res, "uncertain_record")
  expect_setequal(names(res), c("ghi", "dni", "dhi"))
})
