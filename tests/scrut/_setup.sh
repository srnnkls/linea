# shellcheck shell=sh

isolate() {
	export HOME="$PWD" XDG_CONFIG_HOME="$PWD/config" XDG_CACHE_HOME="$PWD/cache" \
		TMPDIR="$PWD/tmp" TZ=UTC COLUMNS=100
	# Exported empty, which linea reads as unset: an unset does not outlive a scrut block.
	for name in LINEA_CONFIG CLAUDE_CONFIG_DIR CLAUDE_CODE_EFFORT_LEVEL \
		HC_TERMINAL_ID HC_TERMINAL_SOCKET; do
		export "$name="
	done
	mkdir -p "$TMPDIR"
}
