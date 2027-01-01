# Three Rivers Cycling

Three Rivers Cycling is an indoor cycling project inspired by Pittsburgh's riverfront trails and bridges. A road bike on a stationary trainer controls a virtual ride. When you pedal faster, the rider moves faster.

The project has two parts.

- A Raspberry Pi counts rear wheel and crank revolutions and sends speed and cadence to a bike computer or watch.
- A browser on the laptop turns wheel revolutions into distance, draws the course and suggests when to shift or adjust resistance.

We're bringing the working prototype into this repository in small steps, starting with the wheel sensor.

## How it works

See [How a ride works](docs/architecture.md) for the hardware setup, how the Pi calculates speed and cadence, and how a ride reaches Strava.
