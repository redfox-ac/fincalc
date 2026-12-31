# fincalc

> A simple Rust library for accurate financial calculations, avoiding floating-point errors.

It aims to meet the requirements of a financial calculator. <br>
It also aims for ease of use by evaluating expressions written as strings.

It was developed to be suitable for financial calculations, taking into account floating-point errors and the errors that accumulate from rounding during calculation.

## Installation

```sh
cargo add fincalc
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

If an invalid expression is given, `CalcError` is returned.

Numbers can be rounded in several ways.
- Banker's rounding `HalfEven`
- Round half away from zero `HalfUp`
- Round down, toward zero `Down`
- Round up, away from zero `Up`

## Caveats
- Numbers can have at most 28 to 29 digits.
- By default, results are limited to 24 digits in total. The integer part is never shortened. This can be changed or turned off with `Config`.
- Financial functions are under development.

## License

[MIT License](LICENSE) — Copyright © 2026 redfox-ac