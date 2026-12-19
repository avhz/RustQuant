// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
// RustQuant: A Rust library for quantitative finance tools.
// Copyright (C) 2023 https://github.com/avhz
// Dual licensed under Apache 2.0 and MIT.
// See:
//      - LICENSE-APACHE.md
//      - LICENSE-MIT.md
// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
// IMPORTS
// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

use super::{
    Asay82, BinaryType, Black76, BlackScholes73, GarmanKohlhagen83, Merton73, OptionContract,
    TypeFlag,
};
use crate::options::option_models::bsm;
use crate::AnalyticOptionPricer;
use crate::Payoff;
use RustQuant_time::{today, year_fraction};

// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
// STRUCTS
// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

/// Binary (digital) option.
///
/// Two flavours are supported, selected by [`BinaryOption::binary_type`]:
///
/// * [`BinaryType::CashOrNothing`] pays the fixed amount
///   [`BinaryOption::payout`] if the option finishes in-the-money.
/// * [`BinaryType::AssetOrNothing`] pays the terminal underlying price if the
///   option finishes in-the-money.
///
/// The strike price is the level the underlying is compared against, and is
/// distinct from the cash payout. Confusing the two is a common mistake: a
/// cash-or-nothing call on a strike of $80 that pays $10 is **not** the same
/// contract as one that pays $80.
#[derive(Debug, Clone)]
pub struct BinaryOption {
    /// The option contract (carries the call/put flag and the expiry date).
    pub contract: OptionContract,

    /// Strike price of the option (the level the terminal price is compared to).
    pub strike: f64,

    /// Cash amount paid by a [`BinaryType::CashOrNothing`] option.
    /// Ignored by [`BinaryType::AssetOrNothing`] options, which pay the
    /// terminal underlying price instead.
    pub payout: f64,

    /// Type of binary option.
    pub binary_type: BinaryType,
}

// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
// IMPLEMENTATIONS
// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

impl BinaryOption {
    /// Create a new binary option.
    pub fn new(
        contract: OptionContract,
        strike: f64,
        payout: f64,
        binary_type: BinaryType,
    ) -> Self {
        Self {
            contract,
            strike,
            payout,
            binary_type,
        }
    }
}

impl Payoff for BinaryOption {
    type Underlying = f64;

    fn payoff(&self, underlying: Self::Underlying) -> f64 {
        // Whether the option finishes in-the-money.
        let in_the_money = match self.contract.type_flag {
            TypeFlag::Call => underlying > self.strike,
            TypeFlag::Put => underlying < self.strike,
        };

        if !in_the_money {
            return 0.0;
        }

        match self.binary_type {
            BinaryType::CashOrNothing => self.payout,
            BinaryType::AssetOrNothing => underlying,
        }
    }
}

/// Implements `AnalyticOptionPricer<BinaryOption, M>` for a generalised
/// Black-Scholes-Merton model.
///
/// Mirrors `european_vanilla_option_gbsm!` in `options/vanilla.rs`: the pricer
/// only forwards the model parameters, all of the mathematics lives in the
/// crate-private `bsm` formulas next to `GeneralisedBlackScholesMerton`.
///
/// The digital formulas are deliberately **not** part of
/// `GeneralisedBlackScholesMerton`, which stays focused on European vanilla
/// options and their Greeks.
macro_rules! binary_option_gbsm {
    ($gbsm_variant:ident) => {
        impl AnalyticOptionPricer<BinaryOption, $gbsm_variant> {
            /// Print a report of the option price and greeks.
            pub fn report(&self) {
                use std::collections::HashMap;

                let map = HashMap::from([
                    ("price", self.price()),
                    ("delta", self.delta()),
                    ("gamma", self.gamma()),
                    ("vega", self.vega()),
                ]);

                println!("Model: {:?}", self.model);
                println!("Option: {:?}", self.option);
                println!("{:#?}", map);
                println!();
            }

            /// Calculate the price of the option.
            pub fn price(&self) -> f64 {
                let (k, t) = (self.option.strike, self.time_to_expiry());
                let payout = self.option.payout;
                let call = matches!(self.option.contract.type_flag, TypeFlag::Call);

                match self.option.binary_type {
                    BinaryType::CashOrNothing => {
                        bsm::cash_or_nothing(&self.model, k, t, payout, call)
                    }
                    BinaryType::AssetOrNothing => bsm::asset_or_nothing(&self.model, k, t, call),
                }
            }

            /// Calculate the delta of the option.
            pub fn delta(&self) -> f64 {
                let (k, t) = (self.option.strike, self.time_to_expiry());
                let payout = self.option.payout;
                let call = matches!(self.option.contract.type_flag, TypeFlag::Call);

                match self.option.binary_type {
                    BinaryType::CashOrNothing => {
                        bsm::cash_or_nothing_delta(&self.model, k, t, payout, call)
                    }
                    BinaryType::AssetOrNothing => {
                        bsm::asset_or_nothing_delta(&self.model, k, t, call)
                    }
                }
            }

            /// Calculate the gamma of the option.
            pub fn gamma(&self) -> f64 {
                let (k, t) = (self.option.strike, self.time_to_expiry());
                let payout = self.option.payout;
                let call = matches!(self.option.contract.type_flag, TypeFlag::Call);

                match self.option.binary_type {
                    BinaryType::CashOrNothing => {
                        bsm::cash_or_nothing_gamma(&self.model, k, t, payout, call)
                    }
                    BinaryType::AssetOrNothing => {
                        bsm::asset_or_nothing_gamma(&self.model, k, t, call)
                    }
                }
            }

            /// Calculate the vega of the option.
            pub fn vega(&self) -> f64 {
                let (k, t) = (self.option.strike, self.time_to_expiry());
                let payout = self.option.payout;
                let call = matches!(self.option.contract.type_flag, TypeFlag::Call);

                match self.option.binary_type {
                    BinaryType::CashOrNothing => {
                        bsm::cash_or_nothing_vega(&self.model, k, t, payout, call)
                    }
                    BinaryType::AssetOrNothing => {
                        bsm::asset_or_nothing_vega(&self.model, k, t, call)
                    }
                }
            }

            /// Time to expiry in years, taken from the contract's exercise flag.
            fn time_to_expiry(&self) -> f64 {
                let expiry = self.option.contract.exercise_flag.expiry();

                year_fraction(today(), expiry)
            }
        }
    };
}

binary_option_gbsm!(BlackScholes73);
binary_option_gbsm!(Merton73);
binary_option_gbsm!(Black76);
binary_option_gbsm!(Asay82);
binary_option_gbsm!(GarmanKohlhagen83);

// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
// TESTS
// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::GeneralisedBlackScholesMerton;
    use crate::ExerciseFlag;
    use time::macros::date;
    use time::Date;
    use RustQuant_utils::assert_approx_equal;

    /// Build a European contract expiring on the given date.
    fn european(type_flag: TypeFlag, expiry: Date) -> OptionContract {
        OptionContract {
            type_flag,
            exercise_flag: ExerciseFlag::European { expiry },
            strike_flag: None,
            settlement_flag: None,
        }
    }

    // ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    // FORMULA LEVEL TESTS (exact, independent of the calendar)
    //
    // The digital formulas live in the crate-private `bsm` module next to the
    // vanilla ones, so these tests exercise them directly and leave the
    // pricer-level plumbing to the option x model tests below.
    // ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

    /// The cash-or-nothing put benchmark from Haug's *Complete Guide to Option
    /// Pricing Formulas* (section 4.2.5).
    #[test]
    fn test_cash_or_nothing_put_haug() {
        // `Merton73` with `q = r` reproduces `b = r - q = 0`.
        let model = Merton73::new(100.0, 0.06, 0.06, 0.35);

        let put = bsm::cash_or_nothing(&model, 80.0, 0.75, 10.0, false);

        assert_approx_equal!(put, 2.671_045_684_461_347, 1e-10);
    }

    /// Put-call parity for cash-or-nothing options:
    /// `call + put = K * exp(-r * T)`.
    #[test]
    fn test_cash_or_nothing_parity() {
        let model = BlackScholes73::new(100.0, 0.05, 0.2);

        let (k, t, payout, r) = (100.0, 1.0, 10.0, 0.05);

        let call = bsm::cash_or_nothing(&model, k, t, payout, true);
        let put = bsm::cash_or_nothing(&model, k, t, payout, false);

        assert_approx_equal!(call + put, payout * (-r * t).exp(), 1e-12);
    }

    /// Asset-or-nothing put-call parity: `call + put = S * exp((b - r) * T)`.
    #[test]
    fn test_asset_or_nothing_parity() {
        let model = Merton73::new(100.0, 0.05, 0.02, 0.2);

        let (k, t) = (100.0, 1.0);

        let call = bsm::asset_or_nothing(&model, k, t, true);
        let put = bsm::asset_or_nothing(&model, k, t, false);

        // `Merton73::new(100.0, 0.05, 0.02, ..)` has `b = r - q = 0.03`.
        let forward = 100.0 * ((0.03 - 0.05) * t).exp();

        assert_approx_equal!(call + put, forward, 1e-12);
    }

    /// A vanilla call decomposes into a long asset-or-nothing call and a short
    /// `K` cash-or-nothing calls:
    ///
    /// `C = AON_call - K * CON_call(payout = 1)`.
    ///
    /// This ties the digital prices to the vanilla prices, which are already
    /// covered by the `option_models` test suite.
    #[test]
    fn test_digital_vanilla_decomposition() {
        let model = Merton73::new(100.0, 0.05, 0.02, 0.25);

        let (k, t) = (95.0, 1.5);

        let vanilla_call = model.price(k, t, TypeFlag::Call);
        let vanilla_put = model.price(k, t, TypeFlag::Put);

        let aon_call = bsm::asset_or_nothing(&model, k, t, true);
        let aon_put = bsm::asset_or_nothing(&model, k, t, false);
        let con_call = bsm::cash_or_nothing(&model, k, t, 1.0, true);
        let con_put = bsm::cash_or_nothing(&model, k, t, 1.0, false);

        assert_approx_equal!(vanilla_call, aon_call - k * con_call, 1e-12);
        assert_approx_equal!(vanilla_put, k * con_put - aon_put, 1e-12);
    }

    // ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    // GREEKS: FINITE DIFFERENCE CHECKS
    // ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

    /// Delta, gamma and vega of the cash-or-nothing price against central
    /// finite differences of the price with respect to `S` and `v`.
    #[test]
    fn test_cash_or_nothing_greeks_vs_finite_difference() {
        // The Black-Scholes (1973) case of the generalised model: `b = r`.
        let (s, k, t, r, v, payout) = (100.0, 95.0, 1.0, 0.05, 0.25, 10.0);

        for call in [true, false] {
            let h = 1e-4;

            let price = |s: f64, v: f64| {
                bsm::cash_or_nothing(&BlackScholes73::new(s, r, v), k, t, payout, call)
            };

            let fd_delta = (price(s + h, v) - price(s - h, v)) / (2.0 * h);
            let fd_gamma = (price(s + h, v) - 2.0 * price(s, v) + price(s - h, v)) / (h * h);
            // Vega is reported per unit of volatility, so no scaling by 0.01.
            let fd_vega = (price(s, v + h) - price(s, v - h)) / (2.0 * h);

            let model = || BlackScholes73::new(s, r, v);

            assert_approx_equal!(
                bsm::cash_or_nothing_delta(&model(), k, t, payout, call),
                fd_delta,
                1e-6
            );
            assert_approx_equal!(
                bsm::cash_or_nothing_gamma(&model(), k, t, payout, call),
                fd_gamma,
                1e-4
            );
            assert_approx_equal!(
                bsm::cash_or_nothing_vega(&model(), k, t, payout, call),
                fd_vega,
                1e-6
            );
        }
    }

    /// Delta, gamma and vega of the asset-or-nothing price against central
    /// finite differences.
    #[test]
    fn test_asset_or_nothing_greeks_vs_finite_difference() {
        let (s, k, t, r, v) = (100.0, 95.0, 1.0, 0.05, 0.25);

        for call in [true, false] {
            let h = 1e-4;

            let price =
                |s: f64, v: f64| bsm::asset_or_nothing(&BlackScholes73::new(s, r, v), k, t, call);

            let fd_delta = (price(s + h, v) - price(s - h, v)) / (2.0 * h);
            let fd_gamma = (price(s + h, v) - 2.0 * price(s, v) + price(s - h, v)) / (h * h);
            let fd_vega = (price(s, v + h) - price(s, v - h)) / (2.0 * h);

            let model = || BlackScholes73::new(s, r, v);

            assert_approx_equal!(
                bsm::asset_or_nothing_delta(&model(), k, t, call),
                fd_delta,
                1e-6
            );
            assert_approx_equal!(
                bsm::asset_or_nothing_gamma(&model(), k, t, call),
                fd_gamma,
                1e-4
            );
            assert_approx_equal!(
                bsm::asset_or_nothing_vega(&model(), k, t, call),
                fd_vega,
                1e-5
            );
        }
    }

    // ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    // OPTION x MODEL TESTS
    // ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

    /// The pricer-level API must agree with the formulas, for every
    /// generalised Black-Scholes-Merton variant.
    ///
    /// The expected values are computed from a freshly built model of each
    /// variant rather than the one handed to the pricer, so a mistake in the
    /// pricer's plumbing shows up as a mismatch.
    #[test]
    fn test_pricer_matches_formulas() {
        let expiry = today() + time::Duration::days(365);
        let t = year_fraction(today(), expiry);

        let contract = european(TypeFlag::Call, expiry);

        let option = BinaryOption::new(contract.clone(), 100.0, 10.0, BinaryType::CashOrNothing);

        let models: [(&str, f64); 5] = [
            (
                "bs73",
                bsm::cash_or_nothing(&BlackScholes73::new(100.0, 0.05, 0.2), 100.0, t, 10.0, true),
            ),
            (
                "m73",
                bsm::cash_or_nothing(&Merton73::new(100.0, 0.05, 0.02, 0.2), 100.0, t, 10.0, true),
            ),
            (
                "b76",
                bsm::cash_or_nothing(&Black76::new(100.0, 0.05, 0.2), 100.0, t, 10.0, true),
            ),
            (
                "a82",
                bsm::cash_or_nothing(&Asay82::new(100.0, 0.2), 100.0, t, 10.0, true),
            ),
            (
                "gk83",
                bsm::cash_or_nothing(
                    &GarmanKohlhagen83::new(100.0, 0.05, 0.02, 0.2),
                    100.0,
                    t,
                    10.0,
                    true,
                ),
            ),
        ];

        let priced = [
            AnalyticOptionPricer::new(option.clone(), BlackScholes73::new(100.0, 0.05, 0.2))
                .price(),
            AnalyticOptionPricer::new(option.clone(), Merton73::new(100.0, 0.05, 0.02, 0.2))
                .price(),
            AnalyticOptionPricer::new(option.clone(), Black76::new(100.0, 0.05, 0.2)).price(),
            AnalyticOptionPricer::new(option.clone(), Asay82::new(100.0, 0.2)).price(),
            AnalyticOptionPricer::new(
                option.clone(),
                GarmanKohlhagen83::new(100.0, 0.05, 0.02, 0.2),
            )
            .price(),
        ];

        for ((name, expected), actual) in models.iter().zip(priced.iter()) {
            assert!(
                (expected - actual).abs() < 1e-12,
                "pricer disagrees with model for {name}: {expected} vs {actual}"
            );
        }
    }

    /// The pricer must read the expiry from the contract's exercise flag.
    /// Moving the expiry far into the future must change the price.
    #[test]
    fn test_pricer_uses_contract_expiry() {
        let model = BlackScholes73::new(100.0, 0.05, 0.2);

        let near = BinaryOption::new(
            european(TypeFlag::Call, today() + time::Duration::days(30)),
            100.0,
            1.0,
            BinaryType::CashOrNothing,
        );
        let far = BinaryOption::new(
            european(TypeFlag::Call, today() + time::Duration::days(3650)),
            100.0,
            1.0,
            BinaryType::CashOrNothing,
        );

        let near_price = AnalyticOptionPricer::new(near, model.clone()).price();
        let far_price = AnalyticOptionPricer::new(far, model).price();

        // Deep time value makes the digital cheap: `exp(-r*T) * N(d2)` decays.
        assert!(near_price > far_price);
    }

    // ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    // PAYOFF TESTS
    // ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

    /// The payoff must use the cash payout, not the strike price.
    #[test]
    fn test_cash_or_nothing_payoff_uses_payout() {
        let expiry = date!(2025 - 12 - 31);

        let option = BinaryOption::new(
            european(TypeFlag::Call, expiry),
            80.0,
            10.0,
            BinaryType::CashOrNothing,
        );

        assert_approx_equal!(option.payoff(90.0), 10.0, 0.0);
        assert_approx_equal!(option.payoff(70.0), 0.0, 0.0);

        let put = BinaryOption::new(
            european(TypeFlag::Put, expiry),
            80.0,
            10.0,
            BinaryType::CashOrNothing,
        );

        assert_approx_equal!(put.payoff(70.0), 10.0, 0.0);
        assert_approx_equal!(put.payoff(90.0), 0.0, 0.0);
    }

    /// Asset-or-nothing pays the underlying itself, ignoring `payout`.
    #[test]
    fn test_asset_or_nothing_payoff() {
        let expiry = date!(2025 - 12 - 31);

        let option = BinaryOption::new(
            european(TypeFlag::Call, expiry),
            80.0,
            999.0,
            BinaryType::AssetOrNothing,
        );

        assert_approx_equal!(option.payoff(90.0), 90.0, 0.0);
        assert_approx_equal!(option.payoff(70.0), 0.0, 0.0);

        let put = BinaryOption::new(
            european(TypeFlag::Put, expiry),
            80.0,
            999.0,
            BinaryType::AssetOrNothing,
        );

        assert_approx_equal!(put.payoff(70.0), 70.0, 0.0);
        assert_approx_equal!(put.payoff(90.0), 0.0, 0.0);
    }
}
