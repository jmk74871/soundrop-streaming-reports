# Plan: Fix Open GitHub Issues (#2, #3, #4)

## Goal
Resolve the three outstanding technical-debt issues identified during the test-hardening PR:
- **#2** Fix clippy `len_zero` warnings in `tests/integration_tests.rs`
- **#3** Remove stale reference to non-existent `src/test_data_generator.rs` from README
- **#4** Add a `Default` implementation for `StreamMetrics` to silence clippy

## Current Context
All three issues were filed during the last PR and are pure clean-up with **no functional changes**.

- `tests/integration_tests.rs` contains 6 occurrences of `assert!(x.len() >= 1)` which clippy flags as `len_zero`.
- `README.md` line 97 lists `test_data_generator.rs` under "Project Structure", but the file was never created.
- `src/models.rs` defines `StreamMetrics::new()` returning `Self { total_streams: 0, total_revenue: Decimal::ZERO }`; clippy recommends `impl Default`.

The repo is on branch `feat/harden-pdf-tests` and PR #1 is open. The cleanest workflow is to branch off `main`, fix these issues, and open a separate focused PR that closes #2, #3, and #4.

## Proposed Approach
1. Branch off `main` named `fix/cleanup-issues-2-4`.
2. Apply the three fixes mechanically (find-and-replace, small README edit, derive/impl block).
3. Run `cargo test` and `cargo clippy --all-targets --all-features` to verify the warnings disappear.
4. Commit with a `chore:` or `refactor:` conventional-commit prefix.
5. Push and open PR #2, adding:
   - `Closes #2`, `Closes #3`, `Closes #4` in the PR body so they auto-close on merge.

## Step-by-step Plan

### Phase 1: Branch & Isolate
| # | Command / Action |
|---|------------------|
| 1 | `git checkout main` |
| 2 | `git pull origin main` |
| 3 | `git checkout -b fix/cleanup-issues-2-4` |

### Phase 2: Fix #2 — `len_zero` warnings
**File:** `tests/integration_tests.rs`
- Replace `assert!(top_songs.len() >= 1);` with `assert!(!top_songs.is_empty());`
- Replace `assert!(top_platforms.len() >= 1);` with `assert!(!top_platforms.is_empty());`
- Replace `assert!(top_countries.len() >= 1);` with `assert!(!top_countries.is_empty());`

All 6 occurrences are on lines 146, 157, 167, 178, 188, 199.

**Alternative:** `cargo clippy --fix --test integration_tests -p soundrop-streaming-reports` can auto-apply these, but verify the result before committing.

### Phase 3: Fix #3 — README stale reference
**File:** `README.md`
- Remove the line `└── test_data_generator.rs  # Test data generation` (line 97).

Rationale: The file never existed. There is no point in creating it just to match the README. Other utilities already generate fixtures on-the-fly in tests.

### Phase 4: Fix #4 — `Default` for `StreamMetrics`
**File:** `src/models.rs`
- After `impl StreamMetrics { ... }`, add:

```rust
impl Default for StreamMetrics {
    fn default() -> Self {
        Self::new()
    }
}
```

- Optionally add `#[derive(Debug, Clone, Default)]` to `StreamMetrics` **and** change `new()` to call `Self::default()` if the codebase prefers derive-first. Either approach silences clippy; pick the one already used by the project (manual impl elsewhere, but `new()` returning constants is simple enough for `Default`).

### Phase 5: Validate
| # | Command | Expected Result |
|---|---------|-----------------|
| 5 | `cargo test` | All 40 tests pass |
| 6 | `cargo clippy --all-targets --all-features` | No `len_zero` or `new_without_default` warnings |

### Phase 6: Commit, Push, PR
| # | Action |
|---|--------|
| 7 | `git add -A` |
| 8 | `git commit -m "chore: resolve clippy warnings and stale README reference (#2, #3, #4)"` |
| 9 | `git push -u origin fix/cleanup-issues-2-4` |
| 10 | Open PR via `gh pr create --base main --title "chore: resolve clippy warnings and stale README reference" --body "Closes #2, closes #3, closes #4"` |

## Files Likely to Change
- `tests/integration_tests.rs` — 6 lines changed
- `README.md` — 1 line removed
- `src/models.rs` — ~4 lines added (`impl Default`)

## Tests / Validation
- `cargo test` → zero failures
- `cargo clippy --all-targets --all-features` → zero `len_zero`, `new_without_default`, or `useless_format` warnings in the touched files
- `cargo fmt -- --check` → should pass (or run `cargo fmt` before committing)

## Risks, Tradeoffs, and Open Questions
- **Risk:** A `Default` derive instead of manual impl may conflict with crate-level `#![deny(clippy::new_without_default)]` if later fields change. Manual `impl Default` is safer long-term and keeps explicit `new()` behavior unchanged.
- **Tradeoff:** Auto-fixing with `cargo clippy --fix` is faster but may touch unrelated warnings. Prefer targeted edits in a PR that only addresses the three issues.
- **Open question:** Should the fixes target `main` directly, or be appended to the existing `feat/harden-pdf-tests` branch? Recommendation: **branch off `main`** so the PR is focused and reviewable independently; the existing `feat/harden-pdf-tests` PR already has its own scope.
