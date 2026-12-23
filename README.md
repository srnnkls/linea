# linea

*līnea • a line, a thread*

> From Latin *līnea* ("linen thread, string; a line"), from *līnum* ("flax, linen")
>
> Pronunciation: /ˈliː.ne.a/

## About

A status line for Claude Code: model, effort, project, branch, hc terminal, session time, prompt cache and context use, fitted to the terminal width.

<img src="docs/preview/dark.png" alt="linea in a dark terminal" width="872">
<img src="docs/preview/light.png" alt="linea in a light terminal" width="872">

On a narrow terminal the lower-ranked sections give way and the branch is cut short:

<img src="docs/preview/narrow.png" alt="linea in a narrow terminal" width="553">

## Install

```sh
mise use -g github:srnnkls/linea
```

The default icons are [Nerd Fonts](https://www.nerdfonts.com) v3 glyphs: the terminal needs a Nerd Font, or every icon draws as a box. Without one, set the icons to plain Unicode or leave them empty (see [Sections](#sections) and [Icons](#icons)).

Then point Claude Code at it in `settings.json`:

```json
"statusLine": { "type": "command", "command": "linea" }
```

## Configuration

linea starts from its [built-in defaults](assets/config/default.toml) (`linea defaults` prints them) and merges these files over them, later ones winning:

1. `linea/linea.toml` under `XDG_CONFIG_HOME`, else `~/.config/linea/linea.toml` (on macOS too), or the file `LINEA_CONFIG` names
2. `linea.toml`, then `linea.local.toml`, in every directory from `/` down to the session's working directory

Tables merge key by key; any other value, arrays included, replaces the one beneath it. A broken configuration shows its error in place of the line.

```toml
[line]
sections = ["model", "effort", "project", "branch", "weather", "context"]
separator = "  "

[appearance]
mode = "auto"            # auto follows the desktop; dark or light pins a palette

[palette.dark]
teal = "#4db5bd"

[sections.effort]
enabled = false

[sections.branch]
colour = "teal"
fit = { rank = 3, grow = true, min = 16, requires = "project" }

[sections.cache]
format = "%H:%M"
```

`auto` reads the system's preference: the macOS appearance, or on Linux the freedesktop settings portal (`org.freedesktop.appearance` `color-scheme`, which GNOME, KDE and most portal backends provide). Where neither answers, as over SSH, it falls back to the terminal's `COLORFGBG`, then to light.

A colour name has to exist in both palettes. A key that does not apply to its section, such as `format` outside `cache` or `fit.min` on a section that does not grow, is an error rather than ignored.

### Sections

The built-in sections are `model`, `effort`, `project`, `branch`, `terminal`, `duration`, `cache`, `cache_misses` and `context`. Each takes:

| Key | Meaning |
| --- | --- |
| `icon` | Drawn before the text: a fixed string, or picked by a state (below); empty draws the text alone |
| `colour` | A palette name or a literal `#rrggbb` |
| `fit` | `"always"`, a rank, or `{ rank, grow, min, requires }` |
| `enabled` | `false` leaves the section out |
| `format` | strftime format for `cache` |
| `template` | A template that takes the place of the section's text |
| `run` | A hook command; see below |
| `emit` | `true` sends an [event](docs/events.md) when the section's text changes |

Sections that `fit = "always"` take their columns first. Ranked sections then claim theirs from the lowest rank up while they fit. One section may `grow`: it holds up to `min` columns at its rank and takes whatever is left once every rank is placed, cut short with an ellipsis. `requires` draws a section only when another one is drawn.

### Icons

An icon can follow a state instead of being fixed. `state` names a value by its path in the status JSON or under `linea` (the same names a template sees); `at` picks the icon of the highest threshold at or below a numeric state, `match` the icon for an exact value. `default` covers a state that is missing or matches no rule.

```toml
[sections.context.icon]
state = "context_window.used_percentage"
default = "○"
at = { 0 = "○", 25 = "◔", 50 = "◑", 75 = "◕", 100 = "●" }

[sections.effort.icon]
state = "linea.effort"
match = { low = "▁", medium = "▄", high = "█" }
default = "?"
```

### Templates

`template` is a [minijinja](https://docs.rs/minijinja) template (Jinja2 syntax) over the [status JSON](https://code.claude.com/docs/en/statusline#available-data) Claude Code sends. A section with only `template` can take any name; a result that is empty after trimming leaves the section out.

```toml
[sections.cost]
template = "${{ cost.total_cost_usd | round(2) }}"
icon = "\uF155"
colour = "green"
fit = 7

[sections.pr]
template = "{% if pr %}#{{ pr.number }} {{ pr.review_state }}{% endif %}"
colour = "blue"
fit = 8

[sections.limit]
template = "{% if rate_limits.five_hour %}{{ rate_limits.five_hour.used_percentage | round }}% until {{ rate_limits.five_hour.resets_at | time }}{% endif %}"
colour = "grey"
fit = 9
```

Besides the status fields, a template sees:

| Name | Value |
| --- | --- |
| `linea.<section>` | A built-in section's text, such as `linea.project` or `linea.branch` |
| `env.<NAME>` | An environment variable |
| `output` | The hook's output, in a section that also has `run` |

and three filters beside minijinja's own: `tokens` (`45200` → `45k`), `duration` (milliseconds → `HH:MM`) and `time` (epoch seconds → local time, `time("%d %b %H:%M")` for another format). A missing field renders empty, as do these three filters applied to one. A template that fails to render, such as minijinja's `round` applied to a missing field, leaves its section out; a template that does not parse shows its error in place of the line.

### Hooks

A section with `run` is a hook: a shell command whose first line of output is the section's text.

```toml
[sections.weather]
run = "curl -s 'wttr.in/?format=%t'"
icon = "\U000F0590"
colour = "grey"
fit = 6
refresh = "10m"
timeout = "3s"
```

The command runs through `sh -c` in the session's working directory, with Claude Code's status JSON on stdin and `LINEA_SECTION` set to the section's name. The line never waits on it: linea shows the output it last cached for the session and starts a detached refresh once that output is older than `refresh` (30 seconds unless set). A command that fails, or outlasts `timeout` (5 seconds unless set), hides the section until its next refresh. Output is cached under `linea/hooks` in `XDG_CACHE_HOME`, else in the platform's cache directory (`~/Library/Caches` on macOS, `~/.cache` on Linux).

With `template` beside `run`, the template formats the hook's output:

```toml
[sections.weather]
run = "curl -s 'wttr.in/?format=%t'"
template = "{{ output | replace('+', '') }}"
```

### Events

Events are off by default. Enabled, sections with `emit = true` send an event when their text changes: `events.body`, rendered as a template, goes to `events.command` on stdin, and the command acknowledges it by a marker in its output or by its exit status. [docs/events.md](docs/events.md) describes the protocol (when an event goes out, what the command receives, how acknowledgement and retries work) and a configuration that sends the model and effort to limen.

### Integrations

```toml
# The terminal section shows only inside an hc terminal while the core runs.
[hc]
enabled = true
terminal = "HC_TERMINAL_ID"
socket = "HC_TERMINAL_SOCKET"
job = "CLAUDE_JOB_DIR"   # set in a background session, which inherits another session's terminal id
label = "session.id"     # so its terminal is the one hc labels with its id; limen sets the label

# Where the effort level comes from when the session reports none.
[claude]
effort = "CLAUDE_CODE_EFFORT_LEVEL"
settings = "~/.claude/settings.json"   # unset follows CLAUDE_CONFIG_DIR
```

## Development

```sh
hk check --all     # clippy, rustfmt, cargo-deny, unit and scrut tests
mise run preview   # re-render docs/preview (needs ImageMagick); LINEA_PREVIEW_FONT and LINEA_PREVIEW_FAMILY pick the font
```
