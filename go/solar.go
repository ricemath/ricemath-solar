package solar

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.2"

// Float permits the floating-point types supported by the models.
type Float interface{ ~float32 | ~float64 }
