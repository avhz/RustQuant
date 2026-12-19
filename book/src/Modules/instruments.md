# `instruments`


## European Vanilla Options

To price a vanilla European option, we begin by defining the option itself:

```rust,noplayground
{{#include ../../../examples/examples/option_pricing_vanilla.rs:option_definition}}
```

Then we need to define a model to price the option with:

```rust,noplayground
{{#include ../../../examples/examples/option_pricing_vanilla.rs:model_definitions}}
```

Lastly, we construct an `AnalyticOptionPricer`, from which we can generate a report.
The report simply prints the option, model, price, and Greeks.

```rust,noplayground
{{#include ../../../examples/examples/option_pricing_vanilla.rs:option_pricing}}
```

The output will look something like this:

```rust,noplayground
{{#include ../../../examples/examples/option_pricing_vanilla.rs:output}}
```

## Binary (Digital) Options

Binary options pay a fixed lump sum when the option finishes in-the-money:
`BinaryType::CashOrNothing` pays `BinaryOption::payout`, while
`BinaryType::AssetOrNothing` pays the terminal underlying price.
The `strike` is the level the underlying is compared against, and is distinct
from the cash `payout`.

```rust,noplayground
{{#include ../../../examples/examples/option_pricing_binary.rs:option_definition}}
```

Digital options work with any generalised Black-Scholes-Merton model:

```rust,noplayground
{{#include ../../../examples/examples/option_pricing_binary.rs:option_pricing}}
```

The output will look something like this:

```rust,noplayground
{{#include ../../../examples/examples/option_pricing_binary.rs:output}}
```