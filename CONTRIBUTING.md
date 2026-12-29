# Contributing to RUSTY-MIC

Contributions are welcome, in English or French, written by hand or with AI agents. You answer for what you send: read it, run it, and say what you did not test.

## Before you start

1. Read [GUARDRAILS.md](GUARDRAILS.md): what must never happen to the sound or the presets of a user.
2. Check "Out of scope" in [ROADMAP.md](ROADMAP.md), and search the open issues and pull requests.
3. For a large feature, open an issue first, so that nobody works for nothing: RUSTY-MIC stays small, and most features do not fit. A fix needs none.
4. Look at the [decisions](docs/decisions/README.md) for the part you touch.

The build is described in the [README](README.md#build-from-source). The everyday commands and the map of the code are in [AGENTS.md](AGENTS.md).

## Pull requests

- One topic per pull request. No unrelated refactoring or formatting.
- Title: `type(scope): message`. The type is one of `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `chore`, `ci`, `build`; the scope is lowercase, often a crate.
- The title becomes the squash commit and a line of the release notes. Write it as a user would read it: `fix(audio): the sound comes back when the microphone does`.
- **No real data**, also in screenshots: no names, addresses, file paths or devices of yours. Use `--demo`.
- Rebase on `main` rather than merging it in.

## When a PR is ready for review

The `PR gate` check reads the pull requests of contributors once they are not drafts. If something is missing, the check fails, and its page lists what to add. Edit the description or push, and it runs again. The rules:

| Gate | Rule |
|---|---|
| Title | `type(scope): message` |
| Summary | What changes and why. Link the issue if there is one |
| Tests | What you ran and what you could not run, e.g. without VB-CABLE |
| Screenshot | A change of the code in `crates/ui/` shows the changed area with demo data, or ticks "No visible change" and says why |

You can run it yourself with `python .github/scripts/pr_gate.py --dry-run <PR number>`. Only maintainers set `gate: no visual` and `gate: skip`.

A draft runs no Rust jobs in CI. They start when you mark it ready.

## Labels

| Label | Meaning |
|---|---|
| `status: needs info` | The PR gate waits for the author |
| `status: needs review` | The PR passed the gate and waits for a maintainer |
| `gate: no visual`, `gate: skip` | Maintainers only: no screenshot needed, no gate at all |
| `stale` | The PR has waited on its author for 14 days: a conflict, a failing check or requested changes. It is closed 14 days later unless the author pushes or comments |
| `closed: stale` | Closed for that reason. It can be reopened any time |
| `keep open` | The stale check leaves this PR alone |
| `dependencies` | An update by Dependabot |

## Dependencies

A new crate comes from crates.io and has a license from the `allow` list of [deny.toml](deny.toml). The Dependencies workflow checks this and the known vulnerabilities.

It also fails when a crate has no license text for `THIRD_PARTY_LICENSES`. In that case add the text to `.github/licenses/`. `python .github/scripts/third_party_licenses.py --check` names the crate.

GPUI is pinned to an exact version. Update it alone in a pull request, with a look at the whole interface. `windows-core` has to be the version that `wasapi` uses.

## Release (maintainers)

1. Set the version in the root `Cargo.toml`, run `cargo check` to update `Cargo.lock`, and merge that as `chore(release): 0.2.0`. Lines that start with `- ` in the commit body become the highlights of the release.
2. Tag that commit `v0.2.0` and push the tag. A tag with a dash, such as `v0.2.0-rc.1`, gives a pre-release.
3. The Build workflow checks that the version and the key of the updates are the right ones, builds the program, and publishes it with its signature, notes, licenses, checksums and attestations. If a step fails before that, nothing is published.

After the first stable release, a nightly pre-release is published for every day with changes on `main`.

### The key of the updates

The program installs an update only when it is signed. RUSTY-MIC has a key of its own, never that of another project. This is how it is set up:

1. Make the key on a computer you trust, outside of the repository: `openssl genpkey -algorithm ed25519 -out key.pem`. Keep a copy offline. Never commit it.
2. Its public half: `openssl pkey -in key.pem -pubout -outform DER | tail -c 32 | base64`. Put it in `PUBLIC_KEY` in `crates/updater/src/lib.rs`, and in the repository variable `RELEASE_PUBLIC_KEY`.
3. Make the environment `release`, allow only tags `v*` in it, and put the content of `key.pem` in its secret `RELEASE_SIGNING_KEY`.

Without the variable, the secret or the same key in the source, the Build workflow publishes no release. If the key is lost or replaced, everybody installs the next version by hand, once.
