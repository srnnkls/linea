---
shell: tests/scrut/fixture
---

# Send events

Events are off unless configured. Enabled, a change in the text of a section marked `emit` renders `events.body` and hands it to `events.command` on stdin, once per change.

A stand-in for limen logs what it reads and acknowledges with limen's marker.

```scrut
$ mkdir bin && cat > bin/limen <<'SH'
> #!/bin/sh
> cat >> "$HOME/events"
> echo '{"received":true}'
> SH
> chmod +x bin/limen && export PATH="$PWD/bin:$PATH"
```

```scrut
$ mkdir app && cat > session.json <<'JSON'
> {
>   "model": {"display_name": "Opus", "id": "claude-opus"},
>   "session_id": "s1",
>   "transcript_path": "/t.jsonl",
>   "effort": {"level": "high"},
>   "workspace": {"current_dir": "app"}
> }
> JSON
```

With the defaults, nothing is sent.

```scrut
$ HC_TERMINAL_ID=t1 linea < session.json > /dev/null; sleep 0.3; ls "$TMPDIR" | grep linea-events
[1]
```

The global config sends the model and the effort to limen as a StatusLine hook event, while `HC_TERMINAL_ID` is set.

```scrut
$ mkdir -p "$XDG_CONFIG_HOME/linea" && cat > "$XDG_CONFIG_HOME/linea/linea.toml" <<'TOML'
> sections.model.emit = true
> sections.effort.emit = true
>
> [events]
> enabled = true
> command = ["limen", "hook", "claude"]
> body = '''{"hook_event_name":"StatusLine","model":{{ model.id | default("") | tojson }},"effort":{{ ("" if linea.effort == "default" else linea.effort) | tojson }},"session_id":{{ session_id | default(none) | tojson }},"transcript_path":{{ transcript_path | default(none) | tojson }},"cwd":{{ cwd | default(none) | tojson }}}'''
> acknowledge = { marker = '"received":true' }
> requires = "HC_TERMINAL_ID"
> TOML
```

The first render sends the state; the record holds it once acknowledged.

```scrut
$ HC_TERMINAL_ID=t1 linea < session.json > /dev/null; until grep -qs ' ok$' "$TMPDIR/linea-events.s1"; do sleep 0.1; done; cat "$TMPDIR/linea-events.s1" "$HOME/events"
Opus/high ok
{"hook_event_name":"StatusLine","model":"claude-opus","effort":"high","session_id":"s1","transcript_path":"/t.jsonl","cwd":null}
```

The same state is not sent again; a changed one is.

```scrut
$ HC_TERMINAL_ID=t1 linea < session.json > /dev/null; sleep 0.3; wc -l < "$HOME/events" | tr -d ' '
1
```

```scrut
$ jq '.effort.level = "low"' session.json | HC_TERMINAL_ID=t1 linea > /dev/null; until grep -qs '^Opus/low ok$' "$TMPDIR/linea-events.s1"; do sleep 0.1; done; tail -n 1 "$HOME/events" | jq -r .effort
low
```

Without the required variable, or with events disabled, nothing is sent.

```scrut
$ jq '.session_id = "s2"' session.json | linea > /dev/null; sleep 0.3; ls "$TMPDIR" | grep linea-events
linea-events.s1
```

```scrut
$ printf 'events.enabled = false\n' > app/linea.local.toml && jq '.session_id = "s3"' session.json | HC_TERMINAL_ID=t1 linea > /dev/null; sleep 0.3; ls "$TMPDIR" | grep linea-events
linea-events.s1
```

Any section can emit, to any command with any body. Acknowledged by exit status, a command that fails is retried after `retry`.

```scrut
$ cat > bin/notify <<'SH'
> #!/bin/sh
> cat >> "$HOME/notified"
> [ ! -e "$HOME/refuse" ]
> SH
> chmod +x bin/notify && touch "$HOME/refuse" && cat > app/linea.local.toml <<'TOML'
> [events]
> command = ["notify"]
> body = "{{ linea.project }} {{ cost.total_cost_usd }}"
> acknowledge = "exit"
> retry = "1s"
> requires = "NOTIFY"
>
> [sections.effort]
> emit = false
>
> [line]
> sections = ["model", "cost", "project"]
>
> [sections.model]
> emit = false
>
> [sections.cost]
> template = "{{ cost.total_cost_usd }}"
> colour = "grey"
> fit = 1
> emit = true
> TOML
```

```scrut
$ jq '.session_id = "s4" | .cost.total_cost_usd = 2' session.json | NOTIFY=1 linea > /dev/null; until [ -s "$HOME/notified" ]; do sleep 0.1; done; sleep 0.2; cat "$HOME/notified" "$TMPDIR/linea-events.s4" | cut -d ' ' -f 1,2
app 2
2 sent
```

```scrut
$ rm "$HOME/refuse" && sleep 1 && jq '.session_id = "s4" | .cost.total_cost_usd = 2' session.json | NOTIFY=1 linea > /dev/null; until grep -qs ' ok$' "$TMPDIR/linea-events.s4"; do sleep 0.1; done; cat "$TMPDIR/linea-events.s4"; wc -l < "$HOME/notified" | tr -d ' '
2 ok
2
```
