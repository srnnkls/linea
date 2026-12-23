---
shell: tests/scrut/fixture
---

# Run inside hc

The terminal section shows only inside an hc terminal while the core runs: a terminal id and an existing socket.

```scrut
$ line() { linea | sed 's/\x1b\[[0-9;]*m//g'; }
```

```scrut
$ mkdir app && touch sock && echo '{"model": {"display_name": "Opus"}, "workspace": {"current_dir": "app"}}' > session.json && cat > app/linea.toml <<'TOML'
> [line]
> sections = ["model", "terminal"]
>
> [sections.model]
> icon = "M"
>
> [sections.terminal]
> icon = "T"
> TOML
```

```scrut
$ HC_TERMINAL_ID=t7 HC_TERMINAL_SOCKET="$PWD/sock" line < session.json
M Opus  T t7
```

```scrut
$ HC_TERMINAL_ID=t7 HC_TERMINAL_SOCKET="$PWD/gone" line < session.json
M Opus
```

```scrut
$ HC_TERMINAL_SOCKET="$PWD/sock" line < session.json
M Opus
```

A background session inherits another session's terminal id. Without a terminal labelled with its own id, the section stays out.

```scrut
$ CLAUDE_JOB_DIR="$PWD/jobs/3765d2d4" HC_TERMINAL_ID=t7 HC_TERMINAL_SOCKET="$PWD/sock" line < session.json
M Opus
```

`[hc]` names the variables.

```scrut
$ printf 'hc.terminal = "MY_TERMINAL"\n' > app/linea.local.toml && MY_TERMINAL=t10 HC_TERMINAL_SOCKET="$PWD/sock" line < session.json
M Opus  T t10
```
