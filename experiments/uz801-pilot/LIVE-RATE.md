# Riverbend live rate (isolated native observer)

No public route or socket; this change does not publish, change world rules,
or grant any new operator access. Without the optional `--rate-file`, the
existing `--tps` CLI remains a fixed 5–30 cap. In an opted-in service, that
same integer is the fallback until the first valid value is read. The default
total-tick ceiling allows the maximum supported 30 TPS, with the same
`--seconds` wall clock and any explicit `--ticks` hard limit still enforced.
The operator’s request is a cap, not a guarantee of the hardware’s throughput.

### After the one-time native binary update

* The local authenticated operator installs the root-owned helper
  `riverbend-set-tps.py` as `/usr/local/sbin/riverbend-set-tps` (0755). Do not
  create a new sudo policy or give the observer permission to write it.
* Set up `/etc/dot-riverbend-observer` as root:root 0755 and initialize it to the
  incumbent pace with `sudo riverbend-set-tps 15`. The observer's existing
  read-only system sandbox remains in force. The app receives
  `--tps 15 --rate-file /etc/dot-riverbend-observer/tps` in addition to its
  existing state and bounded deadline arguments.
* `sudo riverbend-set-tps 28` changes the running process cap at its next
  one-second local polling cycle. The helper cannot itself confirm
  application: check `rate_changed` in the exact service invocation journal.
  `sudo riverbend-set-tps 15` reverts the request in place. Rate changes do
  not restart the process, reopen or relocate state, or extend its deadline.
* The full absolute path must be unambiguous. Every directory on the path
  must be a root-owned, non-symlink directory and must not be group/other
  writable. The file must be a single-link root-owned, regular non-symlink
  file not writable by group or other; its entire content is an ASCII
  integer from 5 through 30 followed by one LF. The helper replaces it
  atomically; use it rather than editing the live file in place.
* Bad, missing, unreadable or insecure data leaves the last good cap intact.
  With no good rate at startup the CLI fallback is used. The valid operator
  file persists separately across restarts. Deleting it while running does
  not reset pace; explicitly write the fallback to revert.
* Each change schedules the next step after a full new interval, so there
  is no catch-up. Updating the request during a resource/operator hold
  neither clears nor shortens the hold; normal resume schedules a fresh full
  interval. The memory, PSI, temperature, signals and final-checkpoint guards
  are unchanged.
* `rate_control`, `rate_changed`, `rate_file_issue` and `rate_final` apply only
  when opted in. Inspect the update event's PID, tick, previous and requested
  TPS, and `paused`; this is not an effective-steps/second metric.

GitHub Actions tests run only on the isolated ARM branch. Tests compare
same-tick checkpoints against the pinned earlier ARM binary and also separately
test invalid inputs, same-PID pacing, hold/resume, and the original deadline.
Cloud ARM tests do not establish actual UZ801 throughput or approve a cutover.
