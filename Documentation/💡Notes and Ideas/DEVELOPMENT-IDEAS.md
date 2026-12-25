# Design ideas and directions — CLOCK.Heartbeat

← [Wiki home](../README.md)

Ideas that the code, its comments and its history show. Roadmap items live only in the root `Documentation/🛣Roadmap/roadmap.htm`.

- **A clock that tells other things when.** The hour is the unit of the mission; 100 beats and 100 subs give decimal time that all tiers share.
- **Subscribe to the rate you can bear.** One topic per tier, so no reader must decimate 1 kHz.
- **One authority per table.** The retained `Tiers` document lets the OS drum kit take periods from the daemon.
- **Its own lifetime, its own repository.** It left the portal image (1.73 GB for one binary) under PLAN-3314.01, and builds from `SRC/` with a pinned SDK tag (audit 2026-10-30).
- **A process that answers its own self test.** No plugin runner hosts it, so it repeats the runner's steps as a pure function (BM-07).
