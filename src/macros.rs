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

/// Creates an [`ExactNum`](crate::ExactNum) from a number written in scientific notation.
///
/// - `scientific!(2e3)`: `2 * 10^3`.
/// - `scientific!(2.1E-3)`: `2.1 * 10^(-3)`.
///
/// The literal must have the form `mantissa + E/e + sign (+/-) + exponent`, and the sign can be omitted if it is `+`.
///
/// Digits beyond 28 decimal places are rounded using banker's rounding ([`Rounding::HalfEven`](crate::Rounding::HalfEven)).
///
/// # Panics
///
/// Panics if the result is outside the representable range.
///
/// # Examples
///
/// ```
/// use fincalc::scientific;
///
/// assert_eq!(scientific!(2e3).to_string(), "2000");
/// assert_eq!(scientific!(2.1E-3).to_string(), "0.0021");
/// assert_eq!(scientific!(-3E2).to_string(), "-300");
/// ```
#[macro_export]
macro_rules! scientific {
    ($value:literal) => {{
        const _: () = {
            let mut text = stringify!($value).as_bytes();
            let mut mantissa_len = 0;
            let mut has_exponent = false;
            let mut exponent = 0;

            while let [byte, rest @ ..] = text {
                match byte {
                    b'e' | b'E' if !has_exponent => has_exponent = true,
                    b'0'..=b'9' if has_exponent => exponent = exponent * 10 + (*byte - b'0') as i32,
                    b'-' | b'+' if has_exponent => {}
                    b'0'..=b'9' | b'.' | b'-' if !has_exponent => mantissa_len += 1,
                    _ => panic!("invalid number literal"),
                }
                text = rest;
            }
            assert!(has_exponent, "exponent is required");
            assert!(exponent <= 28, "exponent must be between -28 and 28");
            assert!(mantissa_len <= 28, "number literal is too long");
        };
        let (mantissa, exponent) = stringify!($value).split_once(['e', 'E']).expect("invalid number");
        $crate::FinCalc::new($crate::Config { max_digits: None })
            .evaluate(format!("({mantissa})*10^({})", exponent.trim_start_matches('+')))
            .expect("invalid number")
    }};
}

#[cfg(test)]
mod tests;