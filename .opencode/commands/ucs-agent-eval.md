---
description: Run a repeatable manual evaluation of the UCS OpenCode environment using the fixed evaluation suite.
agent: ucs-orchestrator
---

Evaluate the UCS agent environment using scenario: $ARGUMENTS

Follow `docs/how_to_build/guidelines/agent-evaluation.md`. Use the exact scenario prompt, keep the run read-only unless the scenario explicitly permits a disposable implementation, record model/provider/OpenCode version and permissions, score all seven dimensions, and list critical failures. Do not claim V2 is better without comparable baseline runs using the same model, prompt and repository snapshot.
