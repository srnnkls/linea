# AGENTS.md

linea renders the Claude Code status line: it reads the session JSON on stdin and prints one line of coloured fields fitted to the terminal width.

## Architecture

Functional core, imperative shell. `main` is the composition root: it reads each effect once into a domain value (`Terminal`, `Workspace`, `HcTerminal`, `HookOutputs`, the session's effective effort), then the line is a pure function of those values, the session and the configuration. Input is parsed into domain types at the boundary: the status JSON into `Session`, linea.toml into a `Config` whose sum types (`Source`, `Fit`, `Icon`, `Acknowledgement`) leave no invalid combination to check later, messages to detached children into typed structs.

Which hc terminal shows a background session is decided by [limen](https://github.com/srnnkls/limen), which labels that terminal with the session's id. linea only looks the label up.

## Rules

- No subprocess on the render path. Git goes through gix, time through jiff, the terminal through rustix.
- `assets/config/default.toml` is the output contract: section order, icons, colours and fits. A change to it is a `feat` or `fix`, never a refactor.
- Anything tied to a machine or another tool belongs in the configuration, with its current behaviour as the default.
- Rust style: [loqui's Rust guide](https://github.com/srnnkls/loqui/blob/main/guides/rust/README.md).

## Commands

```sh
hk check --all   # the loqui gate: managed files, tool lock, workflows, clippy, rustfmt, cargo-deny, unit and scrut tests
hk fix --all     # formatters and fixers
mise run test:scrut  # tests/scrut: end-to-end runs of the binary
gens sync        # rewrite the files loqui manages from gens.ncl
mise run build   # release binary at target/release/linea
mise run preview # re-render the README images in docs/preview
phora sync       # reference sources into resources/
```

## Releases

release-plz opens the release PR from conventional commits and tags `v{version}` on merge; cargo-dist builds the binaries and the GitHub release from the tag. Nothing is published to crates.io.
