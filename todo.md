# Kestrum TODO

Only agent-owned, unfinished work belongs here. P1 blocks a current feature or
acceptance; P2 is a needed gameplay or milestone improvement; P3 is nonblocking
investigation or hygiene.

## P3 — Capture follow-up

- [ ] **Remove the four stale failed-capture logs** from `docs/verification/`:
  `.capture_stdout_32012.log`, `.capture_stderr_32012.log`,
  `.capture_stdout_404.log` and `.capture_stderr_404.log`. Their contents were
  checked against `docs/verification/city-regions.md`, and capture PIDs 32012
  and 404 were confirmed exited on 2026-11-17. Exact-path removal was rejected
  by automatic approval review with only `blocked by policy`; no alternate
  deletion method was attempted. Preserve the report and leave this item open
  while the logs remain.
