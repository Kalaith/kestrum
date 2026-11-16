# Kestrum TODO

Only agent-owned, unfinished work belongs here. P1 blocks a current feature or
acceptance; P2 is a needed gameplay or milestone improvement; P3 is nonblocking
investigation or hygiene.

## P3 — Capture follow-up

- [ ] **Remove the four stale failed-capture logs** from `docs/verification/`:
  `.capture_stdout_32012.log`, `.capture_stderr_32012.log`,
  `.capture_stdout_404.log` and `.capture_stderr_404.log`. First confirm their
  contents are only failure diagnostics already summarized in
  `docs/verification/city-regions.md` and that the capture processes exited;
  preserve that written report.
