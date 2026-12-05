# Contributing to mdref

Thank you for considering contributing to mdref!

## Release

Releases are managed by `cargo-release`. Before running release preparation, review `## Unreleased` in [CHANGELOG.md](./CHANGELOG.md) against the previous release tag so all user-visible changes are present and follow [contribution-flow](./.agents/skills/contribution-flow/SKILL.md#changelog). Run `scripts/update_version.sh` to trigger the flow:

```bash
scripts/update_version.sh patch                   # dry-run a patch bump
scripts/update_version.sh X.Y.Z --execute         # prepare and push a release tag
```

The release pipeline (`cargo release`) automatically:

1. Bumps the version in `Cargo.toml` `[package]`.
2. Updates README installer links via `pre-release-replacements`.
3. Runs `scripts/release_prepare.sh` (pre-release hook) which executes `precheck.sh`, `record_build_size.sh`, a benchmark smoke test, promotes `## Unreleased` in `CHANGELOG.md` into `## [<version>] - <date>` (keeping `## Unreleased` at the top), and verifies `dist plan`.
4. Commits, tags, and pushes, without publishing directly to crates.io.

The tagged [release workflow](./.github/workflows/release.yml) builds all five target archives,
publishes the stable crate, and then announces the GitHub Release. Prerelease tags skip
crates.io. If crate publication succeeds but the GitHub Release fails, rerun the same
tagged workflow; it accepts an existing, non-yanked crate only if the package records
that exact commit. Do not move a published tag.

### One-time Trusted Publishing setup

1. In GitHub Settings → Environments, create `crates-io`. Allow release tags only, not
   branch deployments (use the tag pattern `[0-9]*.[0-9]*.[0-9]*`).
2. In [mdref’s crates.io settings](https://crates.io/crates/mdref/settings), add a GitHub
   Trusted Publisher: owner `StudentWeis`, repository `mdref`, workflow filename
   `release.yml`, environment `crates-io`. Use the **caller** filename, not the reusable
   `publish-crates.yml`.
3. Merge the workflow before tagging the release. No stored crates.io token is needed.

## Repository checks

Install uv, then run `./scripts/init.sh` to install the development tools and the hk pre-commit hook. If this checkout still has a prek hook, run `prek uninstall --hook-type pre-commit` before setup. With hk and uv already installed, `hk install` is sufficient.

Run `hk check --all` for read-only file checks. If the hook fixes a file, review and stage the fix before retrying the commit. The Rust checks and tests below remain separate.

## Code Style

- Follow [Clean Code](https://www.oreilly.com/library/view/clean-code-a/9780136083238/) principles
- Keep code simple (KISS) and avoid repetition (DRY)
- Use `thiserror` to define error types
- Use the pinned stable toolchain's default rustfmt rules. Run `cargo fmt --all` to format Rust code or `cargo fmt --all --check` to check without modifying it.
- Before committing code, run the check script:

   ```bash
   ./scripts/precheck.sh
   ```

## Testing

See the [Testing Documentation](./doc/TESTING.md) for guidelines on writing and running tests.

## Benchmarks

```bash
cargo bench                 # full benchmark suite
./scripts/bench.sh quick    # quick smoke test
```

## Submitting Changes

mdref follows an **Issue → Branch → PR → Rebase Merge** workflow, executed via the local `gh` CLI. The complete, copy-paste-ready SOP lives in the [`contribution-flow`](./.agents/skills/contribution-flow/SKILL.md) skill — it is the single source of truth for branch naming, commit and PR conventions, the `scripts/precheck.sh` gate, pre-merge squash-rebase, and the PR self-check. Both human and AI contributors should follow it.

## Reporting Issues

If you find a bug or have a feature suggestion, please submit it on the [Issues](https://github.com/StudentWeis/mdref/issues) page using the matching template.

Thank you for your contribution!
