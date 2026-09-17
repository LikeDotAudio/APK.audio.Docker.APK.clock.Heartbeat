# APK:clock:Heartbeat

The bench metronome (`apkaudio-heartbeat`) as its own container: `Portal-Heartbeat`, image
`portal-heartbeat:local`.

| | |
|---|---|
| **Recipe** | `Docker/Dockerfile`, `Docker/docker-compose.yml`, `Docker/docker-compose.host.yml` (host-networking overlay) |
| **Source** | `APK:BareMetal/SRC/Core/CLOCK:metronome:HEARTBEAT` + `<repo>/contracts` (not copied here: other builds use them too) |
| **Build context** | repo root — trimmed by `<repo>/.dockerignore`, the one ignore file both compose's BuildKit and a plain `docker build` read |
| **Talks to** | the broker only (`broker:1883` on `apk-audio_default`) |
| **Publishes** | no ports |

Started with the WebPortal, which `include:`s this file. PLAN-3314.01 moved it out of the portal image,
which compiled the whole Core workspace and copied 2.2 GB of Softapps to run this one binary.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*
