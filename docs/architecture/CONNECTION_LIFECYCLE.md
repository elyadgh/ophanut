# Connection lifecycle and session ownership

Status: design contract. The current Rust state guard is a simplified initial implementation; it may need revision as adapters are built.

## Target state flow

    Idle → Preparing → Connecting → Verifying → Connected
                          ↑                     |
                          |                     v
                      Reconnecting ←───────────┘

Any active startup/connection state may enter Stopping or Failed. Stopping returns to Idle only after cleanup. Failed requires cleanup or an explicit report that cleanup is incomplete.

## State meaning

- Idle: no active session and no OPHANUT-owned tunnel resources.
- Preparing: profile validated; permissions/resources are prepared.
- Connecting: engine startup is in progress.
- Verifying: tunnel reports ready; reachability is checked.
- Connected: tunnel and bounded reachability checks succeeded.
- Reconnecting: bounded retry policy is active.
- Stopping: disconnect/cancellation requested; cleanup is running.
- Failed: startup or connection failed; cleanup still must be completed or reported incomplete.

## Ownership rules

- Exactly one session coordinator owns each active session.
- Every start operation has a cancellation token and deadline.
- Stop is idempotent; repeated stop requests must not leak resources.
- A new session cannot start until the previous session reaches a safe terminal state.
- Late callbacks from old sessions cannot mutate newer session state.
- Native process handles, VPN descriptors, routes, DNS changes, and temporary files have explicit owners.

## Readiness contract

A process running, socket open, or virtual interface created is not sufficient. Connected requires:
1. Engine startup success.
2. Platform tunnel/interface readiness.
3. Successful bounded reachability probe through the intended route.
4. No cancellation or session replacement during verification.

## Cleanup and rollback

As applicable:
1. Cancel pending probes and engine operations.
2. Stop/terminate engine and wait with a bounded timeout.
3. Close owned descriptors and handles.
4. Restore routes, DNS, firewall, and proxy state to saved pre-session state.
5. Remove temporary files and release locks.
6. Persist a redacted terminal result.

If rollback fails, surface a clear warning and recovery diagnostics. Never silently claim the system network state was restored.

## Retry policy

Retries must be bounded, cancellable, and use backoff. Smart Connect must not spawn unbounded parallel engines. User disconnect cancels pending retries.
