# How a ride works

The prototype splits the work between a Raspberry Pi connected to the bike sensors and a simulator on a laptop. You can record a ride on the watch with the laptop turned off, or try the simulator with a keyboard and no bike.

```mermaid
flowchart LR
    Wheel[Rear wheel] -->|One pulse per turn| Pi[Raspberry Pi]
    Crank[Crank] -->|One pulse per turn| Pi
    Pi -->|Bluetooth| Watch[Garmin watch]
    Pi -->|Wi-Fi| Laptop[Windows simulator]
    Watch --> Connect[Garmin Connect]
    Connect -->|Linked account| Strava
```

## From magnet to measurement

A spoke magnet passes a reed switch once per wheel revolution. A second magnet and switch track the crank. Separate counters let the wheel keep adding distance when the rider stops pedaling.

The first wheel pulse counts toward distance. The second gives the Pi a time interval to calculate speed. With a wheel circumference of 2,105 mm, ten turns cover 21.05 m. If each turn takes half a second, the speed is about 15.2 km/h.

Cadence uses only the crank interval. One crank revolution per second is 60 rpm, regardless of which gear the rider selects.

## Where the data goes

- **Laptop.** The Windows launcher reads the Pi's `/data` endpoint over the local network. The browser converts changes in wheel count into distance. Hills prompt the rider to adjust the trainer's resistance manually. The simulator saves ride history in the browser.
- **Watch.** The Pi sends wheel and crank counts and event times using the Bluetooth Cycling Speed and Cadence service. The watch calculates speed and distance using its own wheel circumference setting. Set it to the same value as the Pi.
- **Strava.** The watch records the indoor cycling activity. If the accounts are linked, Garmin Connect syncs the saved activity to Strava. The simulator doesn't upload a second copy.

## Hardware used in the prototype

| Component | Setup |
| --- | --- |
| Sensor computer | Raspberry Pi 4 running 64-bit Debian |
| Wheel input | Normally open reed switch on BCM 17 and a spoke magnet |
| Cadence input | Normally open reed switch on BCM 27 and a crank magnet |
| Bike | Jamis Ventura with two chainrings, eight rear sprockets and a 700 × 25C rear tire |
| Trainer | Sportneer wheel-on trainer with six manual resistance levels |
| Simulator | Windows laptop running the game in a browser |
| Activity recorder | Garmin Forerunner 265 |

The simulator needs the wheel input for live distance. The crank input adds cadence. The watch is optional for riding in the simulator.
