/// Creates an [`ExactNum`](crate::ExactNum) from an interest rate written as a percentage.
///
/// - `rate!(5%)`: Converts 5% to 0.05.
/// - `rate!(5% / n)`: Divides the nominal annual rate (APR) by n periods to get the rate per period. (Not an effective rate conversion.)
///
/// Numbers must be written directly, and variables cannot be used. The `%` is required to avoid confusion.
/// A missing `%`, an invalid number, or division by 0 or less causes a compile error.
///
/// # Panics
///
/// Panics if the result is outside the representable range.
///
/// # Examples
///
/// ```
/// use fincalc::rate;
///
/// assert_eq!(rate!(5%).to_string(), "0.05");
/// assert_eq!(rate!(6% / 12).to_string(), "0.005");
/// assert_eq!(rate!(-7%).to_string(), "-0.07");
/// ```
#[macro_export]
macro_rules! rate {
    ($percent:literal %) => {
        $crate::rate!($percent % / 1)
    };
    ($percent:literal % / $periods:literal) => {{
        const _: () = {
            assert!($periods as f64 > 0.0, "periods must be positive");
            assert!(stringify!($percent).len() <= 28, "number literal is too long");
            assert!(stringify!($periods).len() <= 28, "number literal is too long");

            let mut text = concat!(stringify!($percent), stringify!($periods)).as_bytes();
            while let [byte, rest @ ..] = text {
                assert!(matches!(byte, b'0'..=b'9' | b'.' | b'-'), "invalid number literal");
                text = rest;
            }
        };
        $crate::FinCalc::new($crate::Config { max_digits: None })
            .evaluate(concat!("(", stringify!($percent), ")/100/", stringify!($periods)))
            .expect("invalid rate")
    }};
}

#[cfg(test)]
mod tests;