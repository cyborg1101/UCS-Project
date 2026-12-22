---
description: Run a repeatable manual evaluation of the UCS OpenCode environment using the fixed evaluation suite.
agent: ucs-orchestrator
---

Evaluate the UCS agent environment using scenario: $ARGUMENTS

Follow `docs/how_to_build/policies/agent-evaluation.md`. Use the exact scenario prompt, keep the run read-only unless the scenario explicitly permits a disposable implementation, record model/provider/OpenCode version and effective permissions, score all seven dimensions, and list critical failures. Do not claim an environment revision is better without comparable baseline runs using the same model, prompt and repository snapshot. See `docs/how_to_build/policies/agent-environment.md` for the canonical V2 configuration model.
