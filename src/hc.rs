//! The hc terminal that shows the session.

use std::{
    collections::BTreeMap,
    io::{self, BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::Path,
    time::Duration,
};

use serde::Deserialize;

use crate::{config, host::var, session::SessionId};

const TIMEOUT: Duration = Duration::from_millis(200);
const LIST_TERMINALS: &[u8] =
    b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"terminal.list\",\"params\":{}}\n";

/// The address of the hc terminal that shows the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HcTerminal(String);

/// Whose terminal the session's environment names.
#[derive(Debug, PartialEq, Eq)]
enum Named {
    /// The session's own.
    Own(HcTerminal),
    /// Another session's, whose environment a background session inherits.
    Inherited,
}

#[derive(Debug, Deserialize)]
struct Reply {
    result: Listing,
}

#[derive(Debug, Deserialize)]
struct Listing {
    terminals: Vec<Listed>,
}

#[derive(Debug, Deserialize)]
struct Listed {
    address: String,
    #[serde(default)]
    labels: BTreeMap<String, String>,
}

impl HcTerminal {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    /// The terminal, while its core is up; a background session's is the one labelled with it.
    pub(crate) fn observe(hc: &config::Hc, session: &SessionId) -> Option<Self> {
        let socket = var(&hc.socket).filter(|path| hc.enabled && Path::new(path).exists())?;
        match Named::parse(var(&hc.terminal), var(&hc.job).as_deref())? {
            Named::Own(terminal) => Some(terminal),
            Named::Inherited => labelled(list(&socket).ok()?, &hc.label, session),
        }
    }
}

impl Named {
    fn parse(terminal: Option<String>, job: Option<&str>) -> Option<Self> {
        match job {
            Some(_) => Some(Self::Inherited),
            None => terminal.map(HcTerminal).map(Self::Own),
        }
    }
}

fn labelled(terminals: Vec<Listed>, label: &str, session: &SessionId) -> Option<HcTerminal> {
    terminals
        .into_iter()
        .find(|terminal| terminal.labels.get(label).is_some_and(|id| session == id))
        .map(|terminal| HcTerminal(terminal.address))
}

fn list(socket: &str) -> io::Result<Vec<Listed>> {
    let mut core = UnixStream::connect(socket)?;
    core.set_write_timeout(Some(TIMEOUT))?;
    core.set_read_timeout(Some(TIMEOUT))?;
    core.write_all(LIST_TERMINALS)?;
    let mut line = Vec::new();
    BufReader::new(core).read_until(b'\n', &mut line)?;
    let reply: Reply = serde_json::from_slice(&line)?;
    Ok(reply.result.terminals)
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;

    use serde_json::json;

    use super::*;
    use crate::session::Session;

    fn session(id: &str) -> SessionId {
        Session::parse(&json!({ "session_id": id })).id
    }

    #[test]
    fn a_background_session_inherits_the_terminal_its_environment_names() {
        let named = |job| Named::parse(Some("t190".into()), job);
        assert_eq!(named(None), Some(Named::Own(HcTerminal("t190".into()))));
        assert_eq!(named(Some("/jobs/3765d2d4")), Some(Named::Inherited));
        assert_eq!(Named::parse(None, None), None);
    }

    #[test]
    fn a_background_session_shows_the_terminal_labelled_with_it() {
        let directory = std::env::temp_dir().join(format!("linea-hc-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let socket = directory.join("sock");
        let core = UnixListener::bind(&socket).unwrap();
        let answer = std::thread::spawn(move || {
            let (mut stream, _) = core.accept().unwrap();
            let mut request = Vec::new();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            reader.read_until(b'\n', &mut request).unwrap();
            let reply = json!({"jsonrpc": "2.0", "id": 1, "result": {"terminals": [
                {"address": "t190"},
                {"address": "t1h1", "labels": {"session.id": "af18dfad", "ws": "gens"}},
                {"address": "t1ff", "labels": {"session.id": "3765d2d4"}},
            ]}});
            writeln!(stream, "{reply}").unwrap();
            request
        });
        let terminals = list(socket.to_str().unwrap()).unwrap();
        assert_eq!(answer.join().unwrap(), LIST_TERMINALS);
        std::fs::remove_dir_all(&directory).unwrap();
        let shown = labelled(terminals, "session.id", &session("3765d2d4"));
        assert_eq!(shown, Some(HcTerminal("t1ff".into())));
        assert_eq!(
            labelled(Vec::new(), "session.id", &session("3765d2d4")),
            None
        );
    }
}
