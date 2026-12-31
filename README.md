# fincalc

> A simple Rust library for accurate financial calculations, avoiding floating-point errors.

fincalc aims to provide the features of a financial calculator while remaining easy to use. It avoids floating-point inaccuracies and reduces cumulative rounding errors during computation. <br>
It supports evaluating mathematical expressions written as strings and solving time value of money (TVM) equations.

## Installation

Run the following Cargo command in your project directory:

```sh
cargo add fincalc
```

Or add the following line to your `Cargo.toml`:

```toml
[dependencies]
fincalc = "0.2.0"
```

## Features

### Evaluate an expression given as a string and return the result

```rust
use fincalc::{FinCalc, Rounding};

let calc = FinCalc::default();

let r = 0.05;
let result = calc.evaluate(format!("1000*(1+{r})^3")).unwrap();

assert_eq!(result.to_string(), "1157.625");
assert_eq!(result.round(2, Rounding::HalfUp).to_string(), "1157.63");
```

Expressions support the following. Operator precedence follows PEMDAS.
- Integers, decimals, and negative numbers
- Basic arithmetic `+` `-` `*` `/`, exponentiation `^`, and parentheses `(` `)`
- Functions `ln` and `sqrt`, with optional parentheses (`ln 2`, `ln(2)`)

If an invalid expression is given, `CalcError` is returned. <br>
Some errors also include the byte position `pos`.

Numbers can be rounded in several ways.
- Banker's rounding `HalfEven`
- Round half away from zero `HalfUp`
- Round down, toward zero `Down`
- Round up, away from zero `Up`

### Calculate time value of money (TVM) and return the result

```rust
use fincalc::{rate, FinCalc, Tvm};

let calc = FinCalc::default();
let tvm = Tvm {
    rate: rate!(5%),
    nper: "2".parse().unwrap(),
    pv: "400".parse().unwrap(),
    ..Tvm::default()
};

assert_eq!(calc.fv(&tvm).unwrap().to_string(), "-441");
```

You can solve for any of the following variables.
- Present value (PV) `pv`
- Future value (FV) `fv`
- Regular payment per period (PMT) `pmt`
- Total number of compounding periods (N) `nper`
- Interest rate per period (r) `rate`

Leave the target variable unset; any unspecified fields default to 0.

Values follow the cash flow sign convention of standard financial calculators. <br>
Cash inflows are positive `+`, and cash outflows are negative `-`.

The time units of `rate` and `nper` must match. <br>
For example, if the interest rate is 6% per year and payments are monthly, write `rate!(6% / 12)`.

By default, PMT occurs at the end of each period. <br>
If it occurs at the beginning of each period, set `timing` to `PaymentTiming::Beginning`.

If the calculation is not possible, `CalcError` is returned.

Results can be rounded in the same ways as expression results (e.g., `round(2, Rounding::HalfUp)`).

## Caveats
- Numbers can have at most 28 to 29 digits.
- By default, results are limited to 24 digits in total. The integer part is never shortened. This can be changed or turned off with `Config`.
- With a high interest rate or many periods, overflow can occur during calculation even if the result is small.
- When calculating the interest rate, very small errors may occur due to numerical computation.
- NPV and IRR calculations are planned for a future release.

## License

[MIT License](LICENSE) — Copyright © 2026 redfox-ac