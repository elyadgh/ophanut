//! Platform-neutral OPHANUT domain primitives.
//!
//! This crate intentionally contains no operating-system APIs, networking,
//! persistence, telemetry transport, or third-party engine integration.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Android,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Vless,
    Vmess,
    Shadowsocks,
    Trojan,
    WireGuard,
    Hysteria2,
    Tuic,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    Tcp,
    WebSocket,
    HttpUpgrade,
    Http2,
    Http3,
    Quic,
    Grpc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Idle,
    Preparing,
    Connecting,
    Verifying,
    Connected,
    Reconnecting,
    Stopping,
    Failed,
}

impl ConnectionState {
    /// Domain guard only. Platform adapters must still enforce cleanup and
    /// prove tunnel readiness before reporting a connection as established.
    pub fn can_transition_to(self, next: Self) -> bool {
        use ConnectionState::*;

        matches!(
            (self, next),
            (Idle, Preparing)
                | (Preparing, Connecting | Stopping | Failed)
                | (Connecting, Verifying | Stopping | Failed)
                | (Verifying, Connected | Stopping | Failed)
                | (Connected, Reconnecting | Stopping)
                | (Reconnecting, Verifying | Stopping | Failed)
                | (Stopping, Idle)
                | (Failed, Idle | Preparing)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionProfile {
    pub id: String,
    pub name: String,
    pub protocol: Protocol,
    pub transport: Transport,
    pub enabled: bool,
    pub priority: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileValidationError {
    EmptyId,
    EmptyName,
}

impl ConnectionProfile {
    pub fn validate(&self) -> Result<(), ProfileValidationError> {
        if self.id.trim().is_empty() {
            return Err(ProfileValidationError::EmptyId);
        }

        if self.name.trim().is_empty() {
            return Err(ProfileValidationError::EmptyName);
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatencyMeasurement {
    pub rtt_ms: u32,
    pub reachable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TrafficCounters {
    pub received_bytes: u64,
    pub sent_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateScore {
    pub profile_id: String,
    pub supported_on_platform: bool,
    pub reachable: bool,
    pub latency_ms: Option<u32>,
    pub user_priority: u16,
}

/// Lower ordering is better; unsupported or unreachable candidates rank last.
pub fn compare_candidates(a: &CandidateScore, b: &CandidateScore) -> std::cmp::Ordering {
    let rank = |candidate: &CandidateScore| {
        (
            !candidate.supported_on_platform,
            !candidate.reachable,
            candidate.latency_ms.unwrap_or(u32::MAX),
            candidate.user_priority,
            candidate.profile_id.as_str(),
        )
    };

    rank(a).cmp(&rank(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cannot_skip_verification() {
        assert!(!ConnectionState::Connecting.can_transition_to(ConnectionState::Connected));
        assert!(ConnectionState::Connecting.can_transition_to(ConnectionState::Verifying));
        assert!(ConnectionState::Verifying.can_transition_to(ConnectionState::Connected));
    }

    #[test]
    fn stop_returns_to_idle() {
        assert!(ConnectionState::Connected.can_transition_to(ConnectionState::Stopping));
        assert!(ConnectionState::Stopping.can_transition_to(ConnectionState::Idle));
    }

    #[test]
    fn profile_rejects_blank_id() {
        let profile = ConnectionProfile {
            id: " ".into(),
            name: "Primary".into(),
            protocol: Protocol::Vless,
            transport: Transport::Tcp,
            enabled: true,
            priority: 1,
        };

        assert_eq!(
            profile.validate(),
            Err(ProfileValidationError::EmptyId)
        );
    }

    #[test]
    fn profile_rejects_blank_name() {
        let profile = ConnectionProfile {
            id: "primary".into(),
            name: "  ".into(),
            protocol: Protocol::Vless,
            transport: Transport::Tcp,
            enabled: true,
            priority: 1,
        };

        assert_eq!(
            profile.validate(),
            Err(ProfileValidationError::EmptyName)
        );
    }

    #[test]
    fn smart_connect_prefers_supported_reachable_low_latency() {
        let fast = CandidateScore {
            profile_id: "fast".into(),
            supported_on_platform: true,
            reachable: true,
            latency_ms: Some(45),
            user_priority: 10,
        };
        let slow = CandidateScore {
            profile_id: "slow".into(),
            supported_on_platform: true,
            reachable: true,
            latency_ms: Some(120),
            user_priority: 1,
        };

        assert_eq!(
            compare_candidates(&fast, &slow),
            std::cmp::Ordering::Less
        );
    }

    #[test]
    fn unsupported_candidate_ranks_last() {
        let supported = CandidateScore {
            profile_id: "supported".into(),
            supported_on_platform: true,
            reachable: true,
            latency_ms: Some(300),
            user_priority: 10,
        };
        let unsupported = CandidateScore {
            profile_id: "unsupported".into(),
            supported_on_platform: false,
            reachable: true,
            latency_ms: Some(1),
            user_priority: 0,
        };

        assert_eq!(
            compare_candidates(&supported, &unsupported),
            std::cmp::Ordering::Less
        );
    }

    #[test]
    fn unreachable_candidate_ranks_after_reachable_candidate() {
        let reachable = CandidateScore {
            profile_id: "reachable".into(),
            supported_on_platform: true,
            reachable: true,
            latency_ms: Some(900),
            user_priority: 10,
        };
        let unreachable = CandidateScore {
            profile_id: "unreachable".into(),
            supported_on_platform: true,
            reachable: false,
            latency_ms: Some(1),
            user_priority: 0,
        };

        assert_eq!(
            compare_candidates(&reachable, &unreachable),
            std::cmp::Ordering::Less
        );
    }
}
