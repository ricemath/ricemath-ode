# Reads the C header and fails when a function of the C library has no R function.
header_path <- function() {
  for (p in c("../../../capi/include/ricemath_ode.h", "capi/include/ricemath_ode.h")) {
    if (file.exists(p)) return(p)
  }
  stop("ricemath_ode.h not found")
}
# C functions that R does not offer, each with its reason.
not_offered <- c(
  radau5_tableau = "constants of the method; read them from the C library",
  radau5_observe = "per-step observer with native stage values",
  bdf_observe = "per-step observer with native history arrays",
  dae_observe = "per-step observer with native history arrays, as bdf_observe",
  dop853_work_len = "the R solvers of DOP853 allocate their own work memory")

test_that("Given the C header, when R is read, then each C function is in R", {
  text <- paste(readLines(header_path()), collapse = "\n")
  found <- regmatches(text, gregexpr("rm_ode_[a-z0-9_]+\\(", text))[[1]]
  names <- unique(sub("\\($", "", sub("^rm_ode_", "", found)))
  names <- names[!grepl("_f32$", names)]
  exported <- ls(asNamespace("ricemathode"), pattern = "^ode_")
  missing <- character(0)
  for (n in names) {
    if (n %in% names(not_offered)) next
    if (!(paste0("ode_", n) %in% exported)) missing <- c(missing, n)
  }
  expect_identical(missing, character(0), info = paste(missing, collapse = " "))
})

# The shared register must preserve the reasons used by the R header coverage check.
test_that("Given excluded R calls, when coverage is read, then each reason is registered", {
  paths <- c("docs/language-coverage.md", "../../../docs/language-coverage.md")
  path <- paths[file.exists(paths)][1]
  expect_false(is.na(path))
  rows <- readLines(path)
  for (name in names(not_offered)) {
    expect_true(paste0("| r | ", name, " | ", not_offered[[name]], " |") %in% rows,
                info = name)
  }
})
