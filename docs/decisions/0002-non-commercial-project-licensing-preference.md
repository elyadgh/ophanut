# ADR 0002: Non-commercial project and third-party licensing preference

- Status: Accepted as owner preference; individual engine integration remains subject to exact-version review.
- Date: 2026-12-18
- Decision owners: OPHANUT project owner

## Context

The project owner clarified that OPHANUT is intended for personal/free use and there is no plan to sell the application or monetize it. The owner also stated that copyleft licensing is acceptable in principle.

The repository's original Rust core currently declares Apache-2.0, and the root LICENSE contains Apache License 2.0. Candidate networking engines have different licenses and may impose conditions on distribution, notices, source availability, or combined works.

## Decision

1. No commercial-sale or monetization requirement is driving engine selection.
2. Copyleft engines may remain candidates; a GPL-family license is not automatically disqualifying for this project.
3. This preference does not waive compliance obligations. Before integrating or distributing an engine, inspect its exact tag/commit, license text, source headers, transitive dependencies, bundled components, notices, and applicable source/redistribution obligations.
4. Keep the current Apache-2.0 license for OPHANUT's independently authored code for now. Do not silently relicense the repository or claim that the root license overrides third-party components.
5. Continue to prioritize technical compatibility, reliability, security, provenance, and maintenance alongside license compatibility.

## Consequences

- The preliminary engine evaluation is no longer blocked on whether the owner plans to sell a proprietary product.
- sing-box and other copyleft candidates may be investigated further.
- No engine is selected by this ADR. A separate engine-selection ADR is required after exact-version review and platform lifecycle evaluation.
- Third-party notices and license files must be included as required by the selected components.

## Revisit when

The owner changes the project to a commercial/closed-source distribution model, a selected dependency changes license, or legal review identifies a material compliance issue.
