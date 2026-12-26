# Skip macOS in fork partial releases while Apple Silicon runners are unavailable

## Status

Accepted on 2026-12-26 for the `RohnTimeMagic/pebrel` fork.

## Context

The fork's `release.yml` matrix requires macOS arm64 and x86_64 packages and
native validation. During v2.7.1/v2.7.2, all Windows, Linux, Android and Intel
macOS jobs completed, but Apple Silicon macOS jobs stayed `queued` with an empty
runner and were cancelled. `macos-15` showed the same provisioning failure.

The maintainer requested a temporary policy change: rerun the workflow without
macOS and produce the remaining packages instead of blocking the whole release
indefinitely.

## Evidence

- `scripts/ci_plan.py` plans `macos-26` and `macos-26-intel` from `PLATFORMS`.
- `scripts/stable_release.py` requires a fixed full asset set, including two
  macOS DMGs, and `scripts/preview_release.py` requires macOS conformance and
  LaunchServices evidence.
- Actions run `51909393179` succeeded for Windows, Linux, Android and Intel
  macOS, while `Native tests (macos-26)` and `macOS aarch64 stable package`
  remained unassigned and were cancelled.

## Decision

Add an explicit `skip_macos` boolean input to `release.yml` and `linux-lua.yml`
(default false). When true:

- `ci_plan.py` excludes macOS rows from native/release matrices.
- The macOS package job is skipped; macOS evidence and launch checks are
  omitted in `preview_release.py`.
- `stable_release.py` accepts the non-macOS asset subset via `--skip-macos`,
  including release notes and CHANGELOG validation.
- Aggregate validation and publication run with the partial asset set; the
  Release creation omits `*.dmg` and verification uses the same subset.

The default remains the complete cross-platform release contract. A partial
release must explicitly pass `skip_macos=true` and is documented in its notes.

## Rejected alternatives

- Keeping the full contract and waiting indefinitely: blocks all non-macOS
  packages while GitHub runner provisioning is broken.
- Manually creating a Release from artifacts: bypasses checksum, notes and
  asset verification with no reproducible workflow path.
- Moving/deleting existing version tags: violates the immutable tag rule.

## Consequences

- A `skip_macos=true` release intentionally lacks macOS packages; users on
  macOS must wait for a later complete release.
- The partial mode is a fork-specific emergency path and is not enabled by
  default; upstream retains its full release contract.
- Release notes and CHANGELOG for a partial version list only the assets that
  were actually built.

## Validation

- `python -m unittest scripts.tests.test_ci_plan scripts.tests.test_stable_release scripts.tests.test_ci_native_tests scripts.tests.test_preview_release`.
- `python scripts/check_architecture.py` and `python scripts/check_platform_cfg.py`.

## Supersedes

None.

## Revisit when

Apple Silicon GitHub-hosted runners recover, or the fork adopts a self-hosted
macOS runner with the required SDK.
