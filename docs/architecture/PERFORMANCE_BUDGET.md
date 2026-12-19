# OPHANUT performance strategy

Status: proposed — numeric budgets require baseline measurements.  
Date: 2026-12-19

## 1. Performance objective

OPHANUT must be measurably more efficient than its own previous builds and, where a fair same-device comparison is possible, than the reference client. Do not claim "lighter than Aethon" based only on framework choice or binary size.

Measure three separate resource domains:
1. UI/application process.
2. Networking engine/helper processes and native libraries.
3. OS networking resources (TUN adapter, routes, descriptors, sockets, wakeups).

Report both per-process and total-session costs.

## 2. Measurement scenarios

Run Windows and Android separately under repeatable conditions:
- cold launch and warm launch;
- idle at dashboard with no active VPN;
- idle connected for 10 minutes;
- active traffic at fixed throughput and duration;
- Smart Connect scan;
- diagnostics open;
- profile/subscription refresh;
- reconnect after network change;
- disconnect and cleanup;
- sleep/resume (Windows) and background/foreground/service restart (Android).

Record device/OS/build, engine version, profile, network, traffic pattern, sample interval, and test duration.

## 3. Metrics

- App and engine RSS/private working set.
- Idle and active CPU utilization.
- Battery impact / Android power use where tooling permits.
- Startup-to-interactive and connect-to-verified-connected latency.
- Smart Connect scan duration and number of probes.
- Network throughput, latency, packet loss, and reconnect time.
- UI frame time/jank on Android.
- Process/thread count, open descriptors/handles, sockets, and wakeups.
- Memory growth over a 30-minute soak.
- Cleanup time and residual resources after disconnect.

## 4. Engineering rules

### UI
- Event-driven state updates; no tight polling loops.
- Avoid repeated full-screen rerenders and large state objects.
- Bound diagnostic history and virtualize long lists.
- Keep animations optional, short, and off during reduced-motion mode.
- Do not render live charts unless the user opens diagnostics.
- Avoid loading unused screens and heavy assets at startup.

### Session and engine
- One active engine topology per session unless a documented chain explicitly requires multiple components.
- Never start a full engine for each Smart Connect candidate.
- Bound probe concurrency, deadlines, retries, and cache size.
- Reuse validated configuration and immutable parsed profile data.
- Stop child processes and close descriptors deterministically.
- No background polling after disconnect.
- Avoid duplicate DNS/route watchers across layers.

### Rust and FFI
- Keep domain operations allocation-light and deterministic.
- Do not serialize large diagnostic payloads on every event.
- Use typed, compact event messages across FFI.
- Avoid unnecessary copies of profile/configuration buffers.
- Do not hold locks across engine I/O or callbacks.
- Keep blocking OS operations off UI threads.

### Android
- Use native VpnService lifecycle and platform callbacks.
- Keep the service foreground only as required for an active VPN.
- Respect Doze/battery policies; no periodic wakeups when disconnected.
- Use ABI-specific engine artifacts when distribution permits; universal packaging is a convenience trade-off, not automatically the smallest option.
- Measure app process and native engine memory separately.

### Windows
- Keep the Tauri frontend small and avoid unnecessary frontend dependencies.
- Do not poll process/network state at high frequency; consume events where possible.
- Keep privilege elevation narrow and avoid permanent helper daemons unless measurements and lifecycle needs justify them.
- Ensure route monitoring and recovery are bounded and event-driven.

## 5. Budget policy

Do not invent hard RAM/CPU thresholds before the first reproducible baseline. The first implementation milestone must publish:
- idle app-only budget;
- connected app + engine budget;
- peak Smart Connect budget;
- startup/connect latency budget;
- maximum diagnostics memory;
- acceptable memory growth over soak test.

After baseline, set target budgets with explicit headroom for low-end supported devices. Any regression beyond the agreed threshold requires profiling evidence or an approved exception.

## 6. Performance acceptance gate

A feature is not complete until:
- its normal and failure paths are tested;
- resource use is measured in its relevant scenario;
- no unbounded task, retry, queue, log, or cache exists;
- disconnect returns resource use close to the pre-session baseline;
- measurements are reproducible and attached to the PR.
