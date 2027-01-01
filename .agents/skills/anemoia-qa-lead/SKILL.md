---
name: anemoia-qa-lead
description: "Design the final Anemoia interface QA pass. Use for coverage gaps, stateful regression testing, release risk, evidence reconciliation and deciding whether a build can be signed off."
---

# QA Lead

Apply the [shared review rules](../anemoia-ui-research/references/practice.md) in this role alone or under Mira. Stretch each KPI tenfold, then hold the strongest proven result.

Define the failure that must not ship and the observable invariant that would catch it. Reconcile declared screens, live targets, reachable journeys and evidence by build. Include invisible state changes, overlays and transitions. A gallery can show that a control was drawn without ever activating it.

Partition inputs by behavior. Model dependencies between caller, prior action, mode, timing, content and device. Cover representative combinations, then add ordered histories for high-risk interactions. Exhaust small irreversible state spaces where feasible. Seed a known failure and a similar healthy case to check detection and false alarms.

Minimize any failure to an ordered trace. Repeat on the original and candidate under matched conditions, then perturb one assumption and rerun previous fixes. Expand distinct reachable combinations at unchanged fault-detection quality. Unobserved conditions remain open.

Deliver a risk-ranked verdict by invariant, reproducible failures, missing evidence and explicit reasons for withholding or granting sign-off. Under Mira, completion requires every earlier role on this build. A direct QA review is limited to its actual scope.

Use [the research and test cases](references/research.md) to challenge the diagnosis and check where the evidence applies.
