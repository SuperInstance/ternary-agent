# Changelog

## 0.2.0

- `recall` and `commit` use the newest value for a key; `commit` replaces the long-term entry.
- `ranked` puts NaN fitness last and breaks ties by id; `ids` is sorted.
- `decay` with a NaN or negative argument no longer wipes long-term memory.
- `AgentPool::add` returns the agent it replaces.
- New `TernaryState::try_from_trit`.
