//! The macro that writes the `_u` and `_propagate` functions of a function with one output.

/// Writes the `_u` and `_propagate` functions of a function with one output, with their docs.
/// `$with` is the private function `(values, std_devs, correlation, strict)` that does the work.
macro_rules! single_forms {
    ($m:ident, $plain:ident, $u:ident, $prop:ident, $with:ident, $n:literal,
     [$(($arg:ident, $val:literal, $sd:literal)),+], $usage:literal) => {
        #[doc = concat!("Calculates `", stringify!($plain), "` for numbers with an uncertainty. Pass one [`Measured`] for each input, in the order of the plain function.")]
        ///
        /// # Usage
        ///
        #[doc = $usage]
        ///
        /// # Errors
        ///
        #[doc = concat!("Returns [`UncertainError::Plain`] for the errors of [`", stringify!($plain), "`], [`UncertainError::InvalidStdDev`] for a bad `std_dev`, and [`UncertainError::Unavailable`] when the output is a jump or has no slope.")]
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_solar::", stringify!($m), "::", stringify!($plain), ";")]
        #[doc = concat!("use ricemath_solar::", stringify!($m), "::", stringify!($u), ";")]
        /// use ricemath_solar::uncertain::Measured;
        #[doc = concat!("let p: f64 = ", stringify!($plain), "(", $(stringify!($val), ", ",)+ ")?;")]
        #[doc = concat!("let r = ", stringify!($u), "(", $("Measured::new(", stringify!($val), ", ", stringify!($sd), ")?, ",)+ ")?;")]
        /// assert_eq!(f64::to_bits(r.value), p.to_bits());
        /// assert!(r.std_dev > 0.0);
        /// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("[`", stringify!($plain), "`] is the plain call; [`", stringify!($prop), "`] is the other uncertain form.")]
        pub fn $u<T: Float>($($arg: Measured<T>),+) -> Result<Uncertain<T>, UncertainError> {
            $with(
                &[$($arg.value()),+],
                &[$($arg.std_dev()),+],
                None,
                false,
            )
            .map(Propagated::into_uncertain)
        }

        #[doc = concat!("Calculates `", stringify!($plain), "` from arrays of values and standard deviations, with an optional correlation matrix, and gives the full gradient.")]
        ///
        /// # Usage
        ///
        /// Pass arrays in the order of the plain function. The gradient holds the partial derivative
        /// of every input, also of an exact input.
        ///
        /// # Errors
        ///
        /// Returns [`UncertainError::InvalidCorrelation`] for a bad matrix, [`UncertainError::InvalidStdDev`]
        #[doc = concat!("for a bad `std_dev`, [`UncertainError::Plain`] for the errors of [`", stringify!($plain), "`] and [`UncertainError::Unavailable`] for a jump or no slope.")]
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_solar::", stringify!($m), "::", stringify!($prop), ";")]
        #[doc = concat!("let r = ", stringify!($prop), "(&[", $(stringify!($val), ", ",)+ "], &[", $(stringify!($sd), ", ",)+ "], None)?;")]
        /// assert!(r.std_dev > 0.0);
        /// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("[`", stringify!($plain), "`] is the plain call; [`", stringify!($u), "`] is the other uncertain form.")]
        pub fn $prop<T: Float>(
            values: &[T; $n],
            std_devs: &[T; $n],
            correlation: Correlation<'_, T, $n>,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            $with(values, std_devs, correlation, true)
        }
    };
}
pub(crate) use single_forms;

/// Writes the result structs of a function with several named outputs: one with `Output` fields
/// (for `_u`) and one with `OutputP` fields (for `_propagate`).
macro_rules! output_structs {
    ($u:ident, $p:ident, $m:literal, $call:literal, [$(($f:ident, $doc:literal)),+]) => {
        /// The outputs of the `_u` form: each is available or has a reason.
        #[must_use]
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $u {
            $(
                #[doc = $doc]
                pub $f: $crate::uncertain::Output<f64>,
            )+
        }

        /// The outputs of the `_propagate` form: each is available with its gradient, or has a reason.
        #[must_use]
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $p<const N: usize> {
            $(
                #[doc = $doc]
                pub $f: $crate::uncertain::OutputP<f64, N>,
            )+
        }

        impl<const N: usize> $p<N> {
            pub(crate) fn from_array(a: [$crate::uncertain::OutputP<f64, N>; $m]) -> Self {
                let [$($f),+] = a;
                Self { $($f),+ }
            }

            /// Drops the gradients.
            ///
            /// # Usage
            ///
            /// Use it to get the `_u` result struct from the `_propagate` result struct.
            ///
            /// # Examples
            ///
            /// ```
            #[doc = $call]
            /// let _ = r.into_outputs();
            /// # Ok::<(), ricemath_solar::uncertain::UncertainError>(())
            /// ```
            ///
            /// # See also
            ///
            /// The `_u` and `_propagate` functions that give these structs.
            pub fn into_outputs(self) -> $u {
                $u { $($f: self.$f.into_output()),+ }
            }
        }
    };
}
pub(crate) use output_structs;
