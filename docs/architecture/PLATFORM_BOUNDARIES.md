# Platform boundaries

Status: proposed responsibilities; implementation pending.

## Windows adapter

Responsibilities:
- OS version and capability detection.
- Tunnel interface lifecycle.
- Route and DNS changes with snapshot/rollback.
- Firewall changes only when required and supported.
- Process supervision and bounded termination.
- Narrow privilege/elevation boundary.
- Recovery after crash, sleep/resume, network change, and logout.
- Installer, uninstaller, and update handoff.

Rules:
- UI never directly changes routes, firewall, DNS, or spawns privileged binaries.
- Elevation is narrow and explicit.
- Do not disable system security controls as a shortcut.
- Installer/uninstaller cleans up only resources owned by OPHANUT.

## Android adapter

Responsibilities:
- VPN consent flow through supported Android APIs.
- Native VpnService lifecycle and foreground notification.
- VPN descriptor ownership and engine handoff.
- Per-app allow/deny lists through supported APIs.
- Background execution and battery restrictions.
- Network changes, process death, and service restart behavior.
- Package identity, signing continuity, and install/update handoff.

Rules:
- Never start a VPN session before user consent.
- Explain system VPN permission and foreground notification.
- Never store signing keys in source control.
- Handle API and ABI differences explicitly.
- Do not promise split tunneling until per-app routing is tested on supported Android versions.

## Cross-platform parity

A shared domain model does not imply identical OS behavior. Each capability needs a platform support declaration and tests. Hide unsupported operations or explain the limitation instead of pretending behavior is identical.
