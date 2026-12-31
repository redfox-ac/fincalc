use super::*;
use crate::Rounding;

fn flows(cash_flows: &[(&str, &str)]) -> Vec<CashFlow> {
    cash_flows.iter()
        .map(|(t, cf)| CashFlow { cf: cf.parse().unwrap(), t: t.parse().unwrap() })
        .collect()
}

fn check(cash_flows: &[(&str, &str)], places: u32, want: &[&str]) {
    let got: Vec<ExactNum> = solve_rate(&flows(cash_flows)).unwrap().into_iter()
        .map(|rate| rate.round(places, Rounding::HalfEven))
        .collect();
    let want: Vec<ExactNum> = want.iter().map(|rate| rate.parse().unwrap()).collect();
    assert_eq!(got, want, "cash flows: {cash_flows:?}");
}

#[test]
fn one_rate() {
    check(&[("0", "-100"), ("1", "110")], 20, &["0.1"]);
    check(&[("0", "100"), ("1", "-80")], 20, &["-0.2"]);
    check(&[("0", "-100"), ("2", "121")], 20, &["0.1"]);
    check(&[("0", "-100"), ("1", "100")], 20, &["0"]);
    check(&[("0", "-1000"), ("1", "300"), ("2", "400"), ("3", "500")], 20, &["0.08896339469334993532"]);
}

#[test]
fn fractional_times() {
    check(&[("0", "-100"), ("0.5", "110")], 20, &["0.21"]);
    check(&[("0", "-1000"), ("0.25", "300"), ("1.5", "900")], 18, &["0.169596332839981925"]);
}

#[test]
fn several_rates_in_ascending_order() {
    check(&[("0", "1"), ("1", "-2.3"), ("2", "1.32")], 20, &["0.1", "0.2"]);
    check(&[("0", "1"), ("1", "-2.5"), ("2", "1")], 20, &["-0.5", "1"]);
    check(&[("0", "1"), ("1", "-3.8"), ("2", "4.77"), ("3", "-1.98")], 20, &["0.1", "0.2", "0.5"]);
    check(&[("0", "1"), ("1", "-3.3"), ("2", "3.32"), ("3", "-1.02")], 20, &["-0.4", "0", "0.7"]);
}

#[test]
fn repeated_rate_appears_once() {
    check(&[("0", "1"), ("1", "-2.2"), ("2", "1.21")], 10, &["0.1"]);
    check(&[("0", "1"), ("1", "-1.6"), ("2", "0.64")], 10, &["-0.2"]);
    check(&[("0", "1"), ("1", "-3.3"), ("2", "3.63"), ("3", "-1.331")], 10, &["0.1"]);
    check(&[("0", "1"), ("1", "-3.7"), ("2", "4.51"), ("3", "-1.815")], 10, &["0.1", "0.5"]);
}

#[test]
fn cash_flows_at_the_same_time_are_merged() {
    check(&[("0", "-60"), ("0", "-40"), ("1", "200"), ("1", "-90")], 20, &["0.1"]);
    check(&[("0", "-100"), ("1", "50"), ("1", "-50"), ("2", "121")], 20, &["0.1"]);
}

#[test]
fn zero_amounts_and_start_time_do_not_matter() {
    check(&[("0", "0"), ("1", "-100"), ("2", "0"), ("3", "121"), ("4", "0")], 20, &["0.1"]);
    check(&[("-5", "-100"), ("-3", "121")], 20, &["0.1"]);
}

#[test]
fn size_of_amounts_does_not_matter() {
    check(&[("0", "-0.000001"), ("1", "0.0000011")], 20, &["0.1"]);
    check(&[("0", "-1000000000000000"), ("1", "1100000000000000")], 20, &["0.1"]);
}

#[test]
fn no_rate() {
    check(&[("0", "100"), ("1", "110")], 20, &[]);
    check(&[("0", "100")], 20, &[]);
    check(&[("0", "1"), ("1", "-2"), ("2", "1.5")], 20, &[]);
    check(&[("0", "0"), ("1", "0")], 20, &[]);
    check(&[("0", "100"), ("0", "-100")], 20, &[]);
}

#[test]
#[should_panic(expected = "cash flows must not be empty")]
fn empty_cash_flows_panic() {
    let _ = solve_rate(&[]);
}

#[test]
#[should_panic(expected = "not sorted cash flows")]
fn unsorted_cash_flows_panic() {
    let _ = solve_rate(&flows(&[("1", "110"), ("0", "-100")]));
}
