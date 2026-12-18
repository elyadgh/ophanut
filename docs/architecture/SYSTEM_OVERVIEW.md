# System overview

Status: proposed architecture; components are not all implemented.

## Logical layers

| Layer | Responsibility | Examples |
|---|---|---|
| Presentation | Render state and collect user intent | Windows UI, Android UI |
| Application | Coordinate workflows | Profile service, session coordinator, update coordinator |
| Domain | Pure product rules | Profile, connection state, Smart Connect policy |
| Platform adapters | Operating-system capabilities | Android VPN service, Windows tunnel/route adapter |
| Engine adapter | Isolate selected networking engine | Validate, start, stop, readiness, diagnostics |
| Infrastructure | Persistence and secure operations | Encrypted storage, subscription fetcher, update verifier |

## Intended module layout

The following names describe target modules, not necessarily existing folders. Update PROJECT_STATUS.md when they are created.

    core/
      domain/
        profile
        protocol_capability
        connection_state
        smart_connect
        diagnostics
      application/
        session_coordinator
        profile_use_cases
        update_use_cases
      ports/
        engine_port
        platform_tunnel_port
        profile_repository
        clock
        reachability_probe

    desktop/                  # planned Windows client
      ui/
      application_adapter/
      platform_windows/
      installer/

    android/                  # planned native Android client
      app/
      vpn_service/
      platform_android/

    adapters/                 # optional shared adapters, if justified
      engine/
      persistence/
      subscription/

## Connection data flow

1. User selects a profile or Smart Connect.
2. Application validates profile and platform capability.
3. Session coordinator creates a session ID and owns cancellation.
4. Platform adapter prepares permissions and tunnel resources.
5. Engine adapter validates and starts the engine.
6. Platform adapter reports tunnel readiness.
7. Bounded reachability probe verifies actual connectivity.
8. Only then may state become Connected.
9. Stop/failure/cancel flows through cleanup and route rollback.

## Dependency direction

Presentation → Application → Domain.  
Platform, engine, and infrastructure adapters implement inward-facing ports.  
Domain must not import UI frameworks, Android SDK, Windows APIs, engine SDKs, or persistence libraries.

## Observability

Use structured event names and session correlation IDs. Never log credentials, private keys, full subscription URLs, access tokens, or raw user configuration. Diagnostics should be bounded and preferably user-triggered.
