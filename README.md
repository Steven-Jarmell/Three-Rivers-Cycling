# Three Rivers Cycling

Three Rivers Cycling is an indoor cycling project inspired by Pittsburgh's riverfront trails and bridges. A road bike on a stationary trainer controls a virtual ride. When you pedal faster, the rider moves faster.

The project has two parts.

- A Raspberry Pi counts rear wheel and crank revolutions and sends speed and cadence to a bike computer or watch.
- A browser on the laptop turns wheel revolutions into distance, draws the course and suggests when to shift or adjust resistance.

We're bringing the working prototype into this repository in small steps, starting with the wheel sensor.

## How it works

See [How a ride works](docs/architecture.md) for the hardware setup, how the Pi calculates speed and cadence, and how a ride reaches Strava.

## Development

The [sensor crate](sensor) is a Rust library. You can build and test it on a laptop without connecting a Raspberry Pi.

Install [rustup](https://rustup.rs/), then run these commands from the repository root. Rustup reads `rust-toolchain.toml` and installs Rust 1.88.0 and rustfmt on first use.

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
```

GitHub Actions runs the same checks on pull requests and pushes to `main`.

## Wheel counter

With one magnet on the wheel, each pass counts as one revolution. The [wheel counter](sensor/src/wheel.rs) uses timestamps from the same clock to measure the time between passes.

| Pulse time | Turns counted | Latest revolution time |
| --- | --- | --- |
| 100 ms | 1 | Unknown |
| 600 ms | 2 | 500 ms |
| 900 ms | 3 | 300 ms |

The counter ignores duplicate and out-of-order timestamps. It accepts any later timestamp, so filtering rapid pulses from switch bounce is still a separate step.

Run `cargo test -p trc-sensor wheel` to check the counter with simulated timestamps.
