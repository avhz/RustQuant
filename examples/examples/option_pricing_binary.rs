// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
// RustQuant: A Rust library for quantitative finance tools.
// Copyright (C) 2023-2024 https://github.com/avhz
// Dual licensed under Apache 2.0 and MIT.
// See:
//      - LICENSE-APACHE.md
//      - LICENSE-MIT.md
// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

use time::macros::date;
use RustQuant::instruments::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ANCHOR: option_definition
    // A cash-or-nothing call: pays 10 if the underlying finishes above 100.
    let option = BinaryOption::new(
        OptionContract {
            type_flag: TypeFlag::Call,
            exercise_flag: ExerciseFlag::European {
                expiry: date!(2030 - 12 - 31),
            },
            strike_flag: None,
            settlement_flag: Some(SettlementFlag::Cash),
        },
        100.0, // Strike.
        10.0,  // Cash payout.
        BinaryType::CashOrNothing,
    );
    // ANCHOR_END: option_definition

    // ANCHOR: option_pricing
    // Digital options work with any generalised Black-Scholes-Merton model.
    let pricer = AnalyticOptionPricer::new(option, BlackScholes73::new(100., 0.05, 0.2));

    pricer.report();
    // ANCHOR_END: option_pricing

    // ANCHOR: output
    // Model: BlackScholes73 { s: 100.0, r: 0.05, v: 0.2 }
    // Option: BinaryOption { contract: OptionContract { type_flag: Call, exercise_flag: European { expiry: 2030-12-31 }, strike_flag: None, settlement_flag: Some(Cash) }, strike: 100.0, payout: 10.0, binary_type: CashOrNothing }
    // {
    //     "price": 5.054559333958548,
    //     "delta": 0.0775885653017892,
    //     "vega": -10.951618026375748,
    //     "gamma": -0.0013577998927813111,
    // }
    //
    // Note: `today()` is read inside the pricer, so these numbers depend on the
    // date the example is run. Pick a far-future expiry to keep the year
    // fraction positive.
    // ANCHOR_END: output

    Ok(())
}
