# Runs the examples of r/README.md in order in one new environment.
# An example is an ```r block that is followed by an output block. Install lines and call-only blocks are skipped.
readme_path <- function() {
  normalizePath(testthat::test_path("../../README.md"), mustWork = FALSE)
}

readme_examples <- function(lines) {
  examples <- list()
  i <- 1
  while (i <= length(lines)) {
    if (trimws(lines[i]) == "```r") {
      start <- i + 1
      end <- start
      while (end <= length(lines) && trimws(lines[end]) != "```") end <- end + 1
      code <- lines[start:(end - 1)]
      j <- end + 1
      while (j <= length(lines) && (trimws(lines[j]) == "" || trimws(lines[j]) == "Output:")) j <- j + 1
      if (j <= length(lines) && trimws(lines[j]) == "```text") {
        examples[[length(examples) + 1]] <- code
      }
      i <- end + 1
    } else {
      i <- i + 1
    }
  }
  examples
}

test_that("the examples of the R page run in order", {
  path <- readme_path()
  expect_true(file.exists(path), info = "r/README.md is missing")
  skip_if_not(file.exists(path))
  examples <- readme_examples(readLines(path, warn = FALSE))
  expect_gt(length(examples), 0)
  env <- new.env(parent = globalenv())
  for (k in seq_along(examples)) {
    code <- paste(examples[[k]], collapse = "\n")
    exprs <- parse(text = code)
    for (e in exprs) {
      err <- tryCatch({
        eval(e, envir = env)
        NULL
      }, error = function(e) conditionMessage(e))
      expect_null(err, info = paste("example", k, "stopped:", deparse(e)[1]))
      # S3 methods an example defines are dispatched from the package namespace, so register them there.
      for (nm in grep("^(Ops|Math|Summary|print|format)\\.[A-Za-z_]+$", ls(env, all.names = TRUE), value = TRUE)) {
        registerS3method(sub("\\..*$", "", nm), sub("^[^.]*\\.", "", nm), get(nm, envir = env), envir = env)
      }
    }
  }
})
