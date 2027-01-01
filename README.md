# Minimal abstraction over STM32 Peripheral Access Crates

This repository provides additional traits that help to write generic code (or HALs) using `stm32xxxx` crates

## Using this Crate

In your own project's `Cargo.toml`:
```toml
[dependencies.stm32-repac]
version = "0.1.0"
features = ["f411"]
```

```rust
pub use stm32_repac::pac_crate;
pub use stm32_repac::pac;

let mut peripherals = pac_crate::Peripherals::take().unwrap();
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
