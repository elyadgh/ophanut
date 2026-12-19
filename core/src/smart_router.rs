//! Deterministic, platform-neutral destination routing policy.
//!
//! This module decides *which route should be used* for a destination. It does
//! not install routes, resolve DNS, inspect packets, or create a VPN tunnel.
//! Those responsibilities belong to platform and engine adapters.

use std::net::IpAddr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IpCidr {
    network: IpAddr,
    prefix: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CidrError {
    PrefixOutOfRange,
}

impl IpCidr {
    pub fn new(network: IpAddr, prefix: u8) -> Result<Self, CidrError> {
        let max_prefix = match network {
            IpAddr::V4(_) => 32,
            IpAddr::V6(_) => 128,
        };
        if prefix > max_prefix {
            return Err(CidrError::PrefixOutOfRange);
        }
        Ok(Self { network, prefix })
    }

    pub fn contains(&self, address: IpAddr) -> bool {
        match (self.network, address) {
            (IpAddr::V4(network), IpAddr::V4(address)) => {
                let mask = if self.prefix == 0 {
                    0
                } else {
                    u32::MAX << (32 - self.prefix)
                };
                u32::from(network) & mask == u32::from(address) & mask
            }
            (IpAddr::V6(network), IpAddr::V6(address)) => {
                let mask = if self.prefix == 0 {
                    0
                } else {
                    u128::MAX << (128 - self.prefix)
                };
                u128::from(network) & mask == u128::from(address) & mask
            }
            _ => false,
        }
    }

    pub fn network(&self) -> IpAddr {
        self.network
    }

    pub fn prefix(&self) -> u8 {
        self.prefix
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleMatcher {
    DestinationCidr(IpCidr),
    DomainSuffix(String),
    AppId(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteAction {
    Direct,
    Proxy { profile_id: String },
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutingRule {
    pub id: String,
    /// Higher values are evaluated first. Ties are resolved by rule ID.
    pub priority: i32,
    pub enabled: bool,
    pub matcher: RuleMatcher,
    pub action: RouteAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleValidationError {
    EmptyId,
    EmptyDomainSuffix,
    InvalidDomainSuffix,
    EmptyAppId,
    EmptyProxyProfileId,
}

impl RoutingRule {
    pub fn validate(&self) -> Result<(), RuleValidationError> {
        if self.id.trim().is_empty() {
            return Err(RuleValidationError::EmptyId);
        }

        match &self.matcher {
            RuleMatcher::DestinationCidr(_) => {}
            RuleMatcher::DomainSuffix(suffix) => {
                let suffix = suffix.trim().trim_end_matches('.');
                if suffix.is_empty() {
                    return Err(RuleValidationError::EmptyDomainSuffix);
                }
                if suffix.starts_with('.') || suffix.contains('/') || suffix.contains(' ') {
                    return Err(RuleValidationError::InvalidDomainSuffix);
                }
            }
            RuleMatcher::AppId(app_id) if app_id.trim().is_empty() => {
                return Err(RuleValidationError::EmptyAppId);
            }
            RuleMatcher::AppId(_) => {}
        }

        if let RouteAction::Proxy { profile_id } = &self.action {
            if profile_id.trim().is_empty() {
                return Err(RuleValidationError::EmptyProxyProfileId);
            }
        }

        Ok(())
    }

    fn matches(&self, destination: &DestinationContext<'_>) -> bool {
        match &self.matcher {
            RuleMatcher::DestinationCidr(cidr) => destination
                .ip
                .is_some_and(|address| cidr.contains(address)),
            RuleMatcher::DomainSuffix(suffix) => destination.domain.is_some_and(|domain| {
                let domain = domain.trim_end_matches('.').to_ascii_lowercase();
                let suffix = suffix.trim_end_matches('.').to_ascii_lowercase();
                domain == suffix
                    || domain
                        .strip_suffix(&suffix)
                        .is_some_and(|prefix| prefix.ends_with('.'))
            }),
            RuleMatcher::AppId(app_id) => destination.app_id == Some(app_id.as_str()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestinationContext<'a> {
    pub ip: Option<IpAddr>,
    pub domain: Option<&'a str>,
    pub app_id: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecisionReason {
    MatchedRule { rule_id: String },
    DefaultPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteDecision {
    pub action: RouteAction,
    pub reason: DecisionReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouterConfigError {
    InvalidRule {
        rule_id: String,
        error: RuleValidationError,
    },
    DuplicateRuleId(String),
    InvalidDefaultAction(RuleValidationError),
}

/// A pure rules engine. The caller supplies an explicit safe default action.
#[derive(Debug, Clone)]
pub struct SmartRouter {
    rules: Vec<RoutingRule>,
    default_action: RouteAction,
}

impl SmartRouter {
    pub fn new(
        mut rules: Vec<RoutingRule>,
        default_action: RouteAction,
    ) -> Result<Self, RouterConfigError> {
        if let RouteAction::Proxy { profile_id } = &default_action {
            if profile_id.trim().is_empty() {
                return Err(RouterConfigError::InvalidDefaultAction(
                    RuleValidationError::EmptyProxyProfileId,
                ));
            }
        }

        let mut seen_ids = std::collections::BTreeSet::new();
        for rule in &rules {
            rule.validate().map_err(|error| RouterConfigError::InvalidRule {
                rule_id: rule.id.clone(),
                error,
            })?;
            if !seen_ids.insert(rule.id.as_str()) {
                return Err(RouterConfigError::DuplicateRuleId(rule.id.clone()));
            }
        }

        rules.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
        Ok(Self {
            rules,
            default_action,
        })
    }

    pub fn decide(&self, destination: DestinationContext<'_>) -> RouteDecision {
        if let Some(rule) = self
            .rules
            .iter()
            .find(|rule| rule.enabled && rule.matches(&destination))
        {
            return RouteDecision {
                action: rule.action.clone(),
                reason: DecisionReason::MatchedRule {
                    rule_id: rule.id.clone(),
                },
            };
        }

        RouteDecision {
            action: self.default_action.clone(),
            reason: DecisionReason::DefaultPolicy,
        }
    }

    pub fn rules(&self) -> &[RoutingRule] {
        &self.rules
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, Ipv6Addr};

    fn cidr(address: IpAddr, prefix: u8) -> IpCidr {
        IpCidr::new(address, prefix).expect("valid test CIDR")
    }

    fn rule(id: &str, priority: i32, matcher: RuleMatcher, action: RouteAction) -> RoutingRule {
        RoutingRule {
            id: id.into(),
            priority,
            enabled: true,
            matcher,
            action,
        }
    }

    #[test]
    fn ipv4_cidr_matches_inside_and_rejects_outside() {
        let range = cidr(IpAddr::V4(Ipv4Addr::new(5, 52, 0, 0)), 16);
        assert!(range.contains(IpAddr::V4(Ipv4Addr::new(5, 52, 10, 20))));
        assert!(!range.contains(IpAddr::V4(Ipv4Addr::new(5, 53, 10, 20))));
    }

    #[test]
    fn ipv6_cidr_matches_inside_and_rejects_ipv4() {
        let range = cidr("2001:db8:abcd::".parse().unwrap(), 48);
        assert!(range.contains(IpAddr::V6("2001:db8:abcd:1::1".parse::<Ipv6Addr>().unwrap())));
        assert!(!range.contains(IpAddr::V4(Ipv4Addr::LOCALHOST)));
    }

    #[test]
    fn zero_prefix_matches_entire_address_family() {
        let v4 = cidr(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0);
        let v6 = cidr(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0);
        assert!(v4.contains(IpAddr::V4(Ipv4Addr::LOCALHOST)));
        assert!(v6.contains(IpAddr::V6(Ipv6Addr::LOCALHOST)));
    }

    #[test]
    fn rejects_prefix_outside_address_family() {
        assert_eq!(
            IpCidr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 33),
            Err(CidrError::PrefixOutOfRange)
        );
        assert_eq!(
            IpCidr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), 129),
            Err(CidrError::PrefixOutOfRange)
        );
    }

    #[test]
    fn iranian_destination_rule_can_select_direct_route() {
        let router = SmartRouter::new(
            vec![rule(
                "iran-direct",
                100,
                RuleMatcher::DestinationCidr(cidr(
                    IpAddr::V4(Ipv4Addr::new(5, 52, 0, 0)),
                    16,
                )),
                RouteAction::Direct,
            )],
            RouteAction::Proxy {
                profile_id: "default".into(),
            },
        )
        .unwrap();

        let decision = router.decide(DestinationContext {
            ip: Some(IpAddr::V4(Ipv4Addr::new(5, 52, 1, 1))),
            domain: None,
            app_id: None,
        });
        assert_eq!(decision.action, RouteAction::Direct);
        assert_eq!(
            decision.reason,
            DecisionReason::MatchedRule {
                rule_id: "iran-direct".into()
            }
        );
    }

    #[test]
    fn foreign_or_unmatched_destination_uses_proxy_default() {
        let router = SmartRouter::new(vec![], RouteAction::Proxy {
            profile_id: "global".into(),
        })
        .unwrap();
        let decision = router.decide(DestinationContext {
            ip: Some(IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1))),
            domain: None,
            app_id: None,
        });
        assert_eq!(
            decision.action,
            RouteAction::Proxy {
                profile_id: "global".into()
            }
        );
        assert_eq!(decision.reason, DecisionReason::DefaultPolicy);
    }

    #[test]
    fn higher_priority_rule_wins() {
        let router = SmartRouter::new(
            vec![
                rule(
                    "proxy-override",
                    200,
                    RuleMatcher::DestinationCidr(cidr(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0)),
                    RouteAction::Proxy {
                        profile_id: "override".into(),
                    },
                ),
                rule(
                    "iran-direct",
                    100,
                    RuleMatcher::DestinationCidr(cidr(
                        IpAddr::V4(Ipv4Addr::new(5, 52, 0, 0)),
                        16,
                    )),
                    RouteAction::Direct,
                ),
            ],
            RouteAction::Block,
        )
        .unwrap();

        let decision = router.decide(DestinationContext {
            ip: Some(IpAddr::V4(Ipv4Addr::new(5, 52, 1, 1))),
            domain: None,
            app_id: None,
        });
        assert_eq!(
            decision.action,
            RouteAction::Proxy {
                profile_id: "override".into()
            }
        );
    }

    #[test]
    fn domain_suffix_matches_domain_boundary_not_partial_label() {
        let router = SmartRouter::new(
            vec![rule(
                "example",
                10,
                RuleMatcher::DomainSuffix("example.ir".into()),
                RouteAction::Direct,
            )],
            RouteAction::Block,
        )
        .unwrap();

        let matches = router.decide(DestinationContext {
            ip: None,
            domain: Some("sub.example.ir"),
            app_id: None,
        });
        let does_not_match = router.decide(DestinationContext {
            ip: None,
            domain: Some("notexample.ir"),
            app_id: None,
        });
        assert_eq!(matches.action, RouteAction::Direct);
        assert_eq!(does_not_match.action, RouteAction::Block);
    }

    #[test]
    fn disabled_rule_is_ignored() {
        let mut disabled = rule(
            "disabled",
            10,
            RuleMatcher::AppId("browser".into()),
            RouteAction::Direct,
        );
        disabled.enabled = false;
        let router = SmartRouter::new(vec![disabled], RouteAction::Block).unwrap();
        let decision = router.decide(DestinationContext {
            ip: None,
            domain: None,
            app_id: Some("browser"),
        });
        assert_eq!(decision.action, RouteAction::Block);
    }

    #[test]
    fn rejects_duplicate_rule_ids() {
        let rules = vec![
            rule(
                "duplicate",
                1,
                RuleMatcher::AppId("app.a".into()),
                RouteAction::Direct,
            ),
            rule(
                "duplicate",
                2,
                RuleMatcher::AppId("app.b".into()),
                RouteAction::Block,
            ),
        ];
        assert_eq!(
            SmartRouter::new(rules, RouteAction::Block).unwrap_err(),
            RouterConfigError::DuplicateRuleId("duplicate".into())
        );
    }

    #[test]
    fn rejects_empty_proxy_default() {
        assert_eq!(
            SmartRouter::new(
                vec![],
                RouteAction::Proxy {
                    profile_id: " ".into()
                }
            )
            .unwrap_err(),
            RouterConfigError::InvalidDefaultAction(
                RuleValidationError::EmptyProxyProfileId
            )
        );
    }
}
