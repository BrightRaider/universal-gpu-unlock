# Roadmap & Deferred Ideas

Tracked notes for changes I deliberately held back until active issues settle or real hardware reports arrive.

## Trigger: After Issue #45 is confirmed
- Merge `feat/v2.5.1-issue-45` into `main`, tag `v2.6.0`, build the public release archive, publish a new GitHub Release (never overwrite an existing release asset), and remove the temporary `origin/test/issue-45` branch. Note in the release notes that `v2.6.0` includes all `#45` fixes tested in `Issue45_DXE_Safety_Test_v2.5.1.zip`.
- If Issue `#41` supplies the working USB `[P]` `RUN*.TXT` and reveals a clear fix first, fold that fix into `v2.6.0` before tagging.

## Trigger: Right after the public `v2.6.0` release
- **30-second demo GIF / short walkthrough video:** Capture a real reboot (`Setup.bat` -> `[U]`/`[I]` -> `Check-GPU-Unlock.bat` `RESULT: UNLOCKED` + simplified Dashboard with the *Advanced* toggle) and embed it in `README.md` and `docs/index.html`.

## Trigger: `v2.7.0` (only after `#41` and `#45` are closed)
- **Modular split of `src/s3_facs.c` (~3,200 lines):** Separate ACPI table scanning, shadow chain construction, trampoline emission, and telemetry diagnostics into smaller files once active S3 debugging finishes.

## Trigger: Only with real tester hardware & logs
- **Additional PCI IDs (`GTX 16` / `TU11x` or unlisted variants):** Never enable untested device IDs blindly; require a confirmed user hardware report and full `RUN*.TXT` capture first.
