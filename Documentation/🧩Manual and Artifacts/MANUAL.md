# CLOCK.Heartbeat — manual

← [Wiki home](../README.md)

## Purpose

The heartbeat is the metronome of the bench. It does not tell the time. It tells other programs when to act. It divides one hour into 100 beats and one beat into 100 sub-beats. It also marks each second, minute and hour.

Each rate has its own MQTT topic. A program subscribes to the rate that it can use. The container name is `Portal-Heartbeat`.

## Before you start

- You need Docker.
- You need the MQTT broker of the portal.
- You need the `apk-audio-logs` volume.
- If the broker uses passwords, you need `APK_MQTT_USERNAME` and `APK_MQTT_PASSWORD` in your shell.

## Start the clock

The portal broker file includes this stack. The clock starts with the broker.

1. Go to the root of the APK.audio repository.
2. Start the broker stack:

```bash
docker compose -f 'PODS/POD.databus/DATABUS.Broker.MQTT/Docker/docker-compose.portal-broker.yml' up -d
```

To start only the clock:

```bash
docker compose -f 'PODS/POD.THICK/CLOCK.Heartbeat/Docker/docker-compose.yml' up -d --build
```

## The rates

The picture shows the tier table from `SRC/tiers.json`.

![Eight tiers with period, count per hour, default state and meaning](../📸Shots/tier-table.png)

## Turn a rate on or off

1. Choose a tier name from the table.
2. Publish `1` or `0`, retained, to `APK.audio/System/Missions/Timer/Heartbeat/Enable/<Tier>`.
3. Read `.../Status` and check the `enabled` value of the tier.

The clock keeps a retained switch. It reads the switch again after a restart.

The `Milli`, `Centi` and `Frame` tiers are off by default.

## Read the beats

1. Subscribe to `APK.audio/System/Missions/Timer/Heartbeat/<Tier>`.
2. Read the message `GO:<edge>:<microseconds>`.
3. Use `<edge>` to stay in step. It is the number of the edge in the hour.
4. Compare the time value with your clock to find the delay of the bus.

## Run the program without Docker

1. Go to `SRC/`.
2. Run the tests:

```bash
cargo test --locked
```

3. Start the program:

```bash
cargo run -- --host 127.0.0.1 --on Milli
```

## Troubleshooting

| Problem | Cause | Action |
|---|---|---|
| No beats arrive | The tier is off | Publish `1` to its `Enable` topic |
| `Status` shows `offline` | The clock stopped or lost the broker | Check the container log |
| The log shows `broker:` errors each 3 seconds | The broker is down or refuses the login | Start the broker. Set the user name and password |
| The panels do not see the beats | The topic root is outside `APK.audio/System/` or `APK.audio/Gui/` | Use the default root |
| In host network mode the name `broker` does not resolve | Only one of the two services moved to the host network | Use both host overlay files |

## Limits

- The service sends each beat one time only. A subscriber that is offline loses them.
- A program that is very late joins the grid at the next edge. It does not send the lost beats.
- The accuracy depends on the clock of the host.
- The program writes its messages to standard output. Read them with `docker logs Portal-Heartbeat`.
