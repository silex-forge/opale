//! Le serveur de rendu de l'hôte : un `virgl_test_server --venus` à nous,
//! sur une prise à nous, arrêté quand l'outil a fini.

use crate::vtest::Result;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Le programme du serveur, cherché dans le `PATH`.
pub const PROGRAM: &str = "virgl_test_server";
/// Délai pour que le serveur ouvre sa prise.
const START_TIMEOUT: Duration = Duration::from_secs(10);
/// Ce qu'on montre au plus du journal du serveur.
const LOG_TAIL: usize = 2000;

/// Le serveur lancé.
pub struct Serveur {
    child: Child,
    socket: PathBuf,
    log: PathBuf,
}

impl Serveur {
    /// Lance le serveur dans ce dossier (prise et journal), en mode Venus,
    /// pour un seul client, sans rien de ce qui touche à OpenGL.
    pub fn start(dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(dir).map_err(|e| format!("dossier {} : {e}", dir.display()))?;
        let socket = dir.join(format!("vtest-{}.sock", std::process::id()));
        let log = dir.join("serveur.log");
        // Une prise Unix a un chemin d'au plus 107 octets.
        if socket.as_os_str().len() > 100 {
            return Err(format!("chemin de prise trop long : {}", socket.display()));
        }
        let _ = std::fs::remove_file(&socket);
        let out = std::fs::File::create(&log).map_err(|e| format!("journal du serveur : {e}"))?;
        let err = out
            .try_clone()
            .map_err(|e| format!("journal du serveur : {e}"))?;
        let child = Command::new(PROGRAM)
            .args([
                "--venus",
                "--no-virgl",
                "--no-loop-or-fork",
                "--socket-path",
            ])
            .arg(&socket)
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(err)
            .spawn()
            .map_err(|e| {
                format!("{PROGRAM} ne se lance pas ({e}) : virglrenderer est-il installé ?")
            })?;
        Ok(Self { child, socket, log })
    }

    /// Se connecte au serveur, dès que sa prise existe.
    pub fn connect(&mut self) -> Result<UnixStream> {
        let start = Instant::now();
        loop {
            if let Ok(stream) = UnixStream::connect(&self.socket) {
                return Ok(stream);
            }
            if let Ok(Some(status)) = self.child.try_wait() {
                return Err(format!(
                    "le serveur s'est arrêté au démarrage ({status}) ; {}",
                    self.log_tail()
                ));
            }
            if start.elapsed() > START_TIMEOUT {
                return Err(format!(
                    "le serveur n'a pas ouvert sa prise en {START_TIMEOUT:?} ; {}",
                    self.log_tail()
                ));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Le serveur tourne encore.
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// La fin du journal du serveur, pour un diagnostic.
    pub fn log_tail(&self) -> String {
        let text = std::fs::read(&self.log).unwrap_or_default();
        let text = String::from_utf8_lossy(&text);
        let text = text.trim();
        if text.is_empty() {
            return "journal du serveur vide".to_owned();
        }
        let from = text.len().saturating_sub(LOG_TAIL);
        let from = (from..text.len())
            .find(|i| text.is_char_boundary(*i))
            .unwrap_or(0);
        format!("journal du serveur : « {} »", &text[from..])
    }
}

impl Drop for Serveur {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_file(&self.socket);
    }
}
