let loqui = import loqui in
{
  gens = "0.5.1",
  registries = {
    loqui = {
      git = "github:srnnkls/loqui",
      version = "0.6",
    },
  },
}
& loqui.common
& loqui.agents
& {
  # The package only lints; it sets up no harness.
  henia.harnesses = [],
  satz.reading-paths.project = ["AGENTS.md"],
}
& {
  license.terms = 'Mit { holder = "Sören Nikolaus", year = "2026" },
  hk.hooks.check.steps.scrut = {
    glob = ["src/**/*.rs", "assets/**", "tests/scrut/*", "Cargo.toml", "Cargo.lock"],
    check = "mise run test:scrut",
  },
}
& loqui.ci
& {
  github-actions.workflow.jobs.gate.strategy.matrix.os = ["ubuntu-latest", "mini"],
  arbitre.self-hosted-runner.labels = ["mini"],
}
& loqui.rust
& {
  cargo.package.repository = "https://github.com/srnnkls/linea",
  cargo-deny.licenses.allow = loqui.rust.cargo-deny.licenses.allow @ ["MPL-2.0", "Zlib"],
}
& loqui.cli
& {
  # Empty, which linea reads as unset, so the caller's session reaches no document.
  scrut.environment = {
    CLAUDE_CODE_EFFORT_LEVEL = "",
    CLAUDE_CONFIG_DIR = "",
    CLAUDE_JOB_DIR = "",
    HC_TERMINAL_ID = "",
    HC_TERMINAL_SOCKET = "",
    LINEA_CONFIG = "",
  },
}
