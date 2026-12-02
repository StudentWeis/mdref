<!--
PR title follows the commit rules in .agents/skills/contribution-flow/SKILL.md:
imperative observable outcome, no Conventional Commits type: prefix, ~70 chars max.
Example: Resolve nested relative references on Windows
-->

## Summary

<!-- One or two sentences explaining what this PR does and why. -->

## Linked Issue

Closes #

<!-- For trivial changes (typo, deps bump, formatting, CI tweak) write "N/A — trivial change" instead. -->

## Changes

<!-- Bullet list of the concrete changes made. -->
-
-

## Testing

<!-- How did you verify the change? Commands, manual steps, etc. -->
- [ ] `scripts/precheck.sh` passes locally
- [ ] New / updated tests cover the change

## Self-Check

- [ ] PR title describes the observable outcome and follows repository commit rules
- [ ] Branch is rebased onto latest `origin/main` and intermediate commits are squashed into clean, atomic commit(s) before merge
- [ ] Errors defined with `thiserror` (no manual `impl Display/Error`)
- [ ] `CHANGELOG.md` updated under `## Unreleased` for user-visible changes (or N/A)
- [ ] No unrelated changes mixed in
