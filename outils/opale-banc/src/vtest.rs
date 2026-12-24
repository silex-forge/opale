//! Le protocole vtest de virglrenderer, côté client : juste ce qu'il faut
//! pour ouvrir un contexte Venus, créer des mémoires partagées et soumettre
//! des commandes.
//!
//! Tout ce que le serveur répond est jugé : numéro de commande, longueur
//! bornée, descripteur unique. Une réponse inattendue est une erreur, jamais
//! une valeur par défaut. Les lectures ont un délai.

use crate::sys;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// Version du protocole que l'outil parle, et la seule qu'il accepte.
pub const PROTOCOL_VERSION: u32 = 4;
/// Plus grand jeu de capacités accepté, en octets.
pub const MAX_CAPSET: u32 = 1024;
/// Délai de toute lecture sur la prise.
pub const READ_TIMEOUT: Duration = Duration::from_secs(10);

const VCMD_CREATE_RENDERER: u32 = 8;
const VCMD_PING_PROTOCOL_VERSION: u32 = 10;
const VCMD_PROTOCOL_VERSION: u32 = 11;
const VCMD_GET_PARAM: u32 = 15;
const VCMD_GET_CAPSET: u32 = 16;
const VCMD_CONTEXT_INIT: u32 = 17;
const VCMD_RESOURCE_CREATE_BLOB: u32 = 18;
const VCMD_SUBMIT_CMD2: u32 = 24;

/// Paramètre : nombre de lignes de temps du serveur.
pub const PARAM_MAX_TIMELINE_COUNT: u32 = 1;
/// Mémoire du côté de l'hôte.
pub const BLOB_TYPE_HOST3D: u32 = 2;
/// Mémoire que le client peut projeter.
pub const BLOB_FLAG_MAPPABLE: u32 = 1;
const SUBMIT_FLAG_RING_IDX: u32 = 1;
/// Mots d'un lot de `SUBMIT_CMD2` dans la version 4 du protocole.
const BATCH_WORDS: u32 = 8;

/// Une erreur, avec ce qui était en cours.
pub type Result<T> = std::result::Result<T, String>;

/// La conversation avec le serveur.
pub struct Vtest {
    stream: UnixStream,
}

/// Les mots d'une demande, en-tête compris.
fn request(id: u32, payload: &[u32]) -> Vec<u8> {
    let len = u32::try_from(payload.len()).unwrap_or(u32::MAX);
    [len, id]
        .iter()
        .chain(payload)
        .flat_map(|w| w.to_le_bytes())
        .collect()
}

/// La demande `SUBMIT_CMD2` d'un seul lot, sans objet de synchronisation,
/// sur l'anneau 0 (celui du processeur).
pub fn submit_request(commands: &[u8]) -> Result<Vec<u8>> {
    if commands.is_empty() || !commands.len().is_multiple_of(4) {
        return Err(format!(
            "flux de commandes de {} octets : non aligné ou vide",
            commands.len()
        ));
    }
    let size =
        u32::try_from(commands.len() / 4).map_err(|_| "flux de commandes trop grand".to_owned())?;
    let offset = 1 + BATCH_WORDS;
    let end = offset
        .checked_add(size)
        .ok_or("flux de commandes trop grand")?;
    let mut bytes = request(
        VCMD_SUBMIT_CMD2,
        &[1, SUBMIT_FLAG_RING_IDX, offset, size, end, 0, 0, 0, 0],
    );
    // L'en-tête compte toute la charge, commandes comprises.
    bytes[..4].copy_from_slice(&end.to_le_bytes());
    bytes.extend_from_slice(commands);
    Ok(bytes)
}

impl Vtest {
    /// Prend une prise déjà connectée.
    pub fn new(stream: UnixStream) -> Result<Self> {
        stream
            .set_read_timeout(Some(READ_TIMEOUT))
            .map_err(|e| format!("délai de lecture : {e}"))?;
        stream
            .set_write_timeout(Some(READ_TIMEOUT))
            .map_err(|e| format!("délai d'écriture : {e}"))?;
        Ok(Self { stream })
    }

    fn send(&mut self, what: &str, bytes: &[u8]) -> Result<()> {
        self.stream
            .write_all(bytes)
            .map_err(|e| format!("{what} : écriture refusée ({e})"))
    }

    fn words<const N: usize>(&mut self, what: &str) -> Result<[u32; N]> {
        let mut out = [0u32; N];
        for word in &mut out {
            let mut bytes = [0u8; 4];
            self.stream
                .read_exact(&mut bytes)
                .map_err(|e| format!("{what} : le serveur ne répond pas ({e})"))?;
            *word = u32::from_le_bytes(bytes);
        }
        Ok(out)
    }

    /// Lit un en-tête de réponse ; le numéro doit être celui attendu et la
    /// longueur dans les bornes. Rend la longueur.
    fn header(&mut self, what: &str, id: u32, min: u32, max: u32) -> Result<u32> {
        let [len, got] = self.words(what)?;
        if got != id {
            return Err(format!(
                "{what} : réponse à la commande {got}, attendu {id}"
            ));
        }
        if len < min || len > max {
            return Err(format!(
                "{what} : réponse de {len} mots, attendu de {min} à {max}"
            ));
        }
        Ok(len)
    }

    /// Ouvre le rendu, sous ce nom (affiché dans les journaux du serveur).
    pub fn create_renderer(&mut self, name: &str) -> Result<()> {
        let mut bytes = Vec::new();
        let len = u32::try_from(name.len() + 1).map_err(|_| "nom trop long".to_owned())?;
        bytes.extend_from_slice(&len.to_le_bytes());
        bytes.extend_from_slice(&VCMD_CREATE_RENDERER.to_le_bytes());
        bytes.extend_from_slice(name.as_bytes());
        bytes.push(0);
        self.send("ouverture du rendu", &bytes)
    }

    /// Négocie la version du protocole ; seule la version
    /// [`PROTOCOL_VERSION`] est acceptée.
    pub fn negotiate(&mut self) -> Result<()> {
        let what = "version du protocole";
        self.send(what, &request(VCMD_PING_PROTOCOL_VERSION, &[]))?;
        self.header(what, VCMD_PING_PROTOCOL_VERSION, 0, 0)?;
        self.send(what, &request(VCMD_PROTOCOL_VERSION, &[PROTOCOL_VERSION]))?;
        self.header(what, VCMD_PROTOCOL_VERSION, 1, 1)?;
        let [version] = self.words(what)?;
        if version != PROTOCOL_VERSION {
            return Err(format!(
                "{what} : le serveur parle la version {version}, l'outil la {PROTOCOL_VERSION}"
            ));
        }
        Ok(())
    }

    /// Un paramètre du serveur ; `None` s'il ne le connaît pas.
    pub fn param(&mut self, param: u32) -> Result<Option<u32>> {
        let what = "paramètre du serveur";
        self.send(what, &request(VCMD_GET_PARAM, &[param]))?;
        self.header(what, VCMD_GET_PARAM, 2, 2)?;
        let [valid, value] = self.words(what)?;
        Ok((valid != 0).then_some(value))
    }

    /// Un jeu de capacités ; `None` si le serveur ne l'a pas.
    pub fn capset(&mut self, id: u32, version: u32) -> Result<Option<Vec<u8>>> {
        let what = "jeu de capacités";
        self.send(what, &request(VCMD_GET_CAPSET, &[id, version]))?;
        let len = self.header(what, VCMD_GET_CAPSET, 1, 1 + MAX_CAPSET / 4)?;
        let [valid] = self.words(what)?;
        let mut bytes = vec![0u8; (len as usize - 1) * 4];
        self.stream
            .read_exact(&mut bytes)
            .map_err(|e| format!("{what} : réponse coupée ({e})"))?;
        Ok((valid != 0).then_some(bytes))
    }

    /// Ouvre le contexte de ce jeu de capacités. Sans réponse : un refus se
    /// voit à la commande suivante.
    pub fn context_init(&mut self, capset_id: u32) -> Result<()> {
        self.send(
            "ouverture du contexte",
            &request(VCMD_CONTEXT_INIT, &[capset_id]),
        )
    }

    /// Crée une mémoire ; rend son numéro de ressource (jamais nul) et son
    /// descripteur.
    pub fn create_blob(
        &mut self,
        kind: u32,
        flags: u32,
        size: u64,
        id: u64,
    ) -> Result<(u32, OwnedFd)> {
        let what = "création d'une mémoire";
        #[allow(clippy::cast_possible_truncation)]
        let words = [
            kind,
            flags,
            size as u32,
            (size >> 32) as u32,
            id as u32,
            (id >> 32) as u32,
        ];
        self.send(what, &request(VCMD_RESOURCE_CREATE_BLOB, &words))?;
        self.header(what, VCMD_RESOURCE_CREATE_BLOB, 1, 1)?;
        let [resource] = self.words(what)?;
        let fd =
            sys::recv_fd(&self.stream).map_err(|e| format!("{what} : pas de descripteur ({e})"))?;
        if resource == 0 {
            return Err(format!("{what} : le serveur donne la ressource 0"));
        }
        Ok((resource, fd))
    }

    /// Soumet des commandes Venus au contexte, hors de l'anneau. Sans
    /// réponse.
    pub fn submit(&mut self, commands: &[u8]) -> Result<()> {
        let bytes = submit_request(commands)?;
        self.send("soumission de commandes", &bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::fd::AsRawFd;

    /// Un serveur d'essai : lit `expect` octets, les rend, puis écrit `reply`.
    fn pair() -> (Vtest, UnixStream) {
        let (ours, theirs) = UnixStream::pair().unwrap();
        (Vtest::new(ours).unwrap(), theirs)
    }

    fn words(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    fn sent(server: &mut UnixStream, len: usize) -> Vec<u8> {
        let mut bytes = vec![0; len];
        server.read_exact(&mut bytes).unwrap();
        bytes
    }

    #[test]
    fn requests_are_laid_out_as_the_server_reads_them() {
        let (mut vtest, mut server) = pair();
        vtest.create_renderer("opale").unwrap();
        assert_eq!(
            sent(&mut server, 14),
            [6, 0, 0, 0, 8, 0, 0, 0, b'o', b'p', b'a', b'l', b'e', 0]
        );
        vtest.context_init(4).unwrap();
        assert_eq!(sent(&mut server, 12), words(&[1, 17, 4]));
        // Un lot : compte, puis huit mots (drapeaux, décalage et taille des
        // commandes en mots, décalage et nombre des synchronisations,
        // anneau, deux nombres d'objets), puis les commandes.
        vtest.submit(&[0xAA; 8]).unwrap();
        let mut expected = words(&[11, 24, 1, 1, 9, 2, 11, 0, 0, 0, 0]);
        expected.extend([0xAA; 8]);
        assert_eq!(sent(&mut server, expected.len()), expected);
        assert!(vtest.submit(&[]).is_err());
        assert!(vtest.submit(&[0; 6]).is_err());
    }

    #[test]
    fn the_protocol_version_must_be_ours() {
        let (mut vtest, mut server) = pair();
        server.write_all(&words(&[0, 10, 1, 11, 4])).unwrap();
        vtest.negotiate().unwrap();
        assert_eq!(sent(&mut server, 20), words(&[0, 10, 1, 11, 4]));
        // Un serveur plus ancien.
        server.write_all(&words(&[0, 10, 1, 11, 3])).unwrap();
        assert!(vtest.negotiate().unwrap_err().contains("version 3"));
    }

    #[test]
    fn unexpected_replies_are_refused() {
        // Après une réponse refusée la conversation est perdue : chaque cas
        // a sa prise.
        // Mauvais numéro de commande.
        let (mut vtest, mut server) = pair();
        server.write_all(&words(&[2, 16, 1, 7])).unwrap();
        assert!(vtest.param(1).unwrap_err().contains("commande 16"));
        // Longueur fausse.
        let (mut vtest, mut server) = pair();
        server.write_all(&words(&[3, 15])).unwrap();
        assert!(vtest.param(1).unwrap_err().contains("3 mots"));
        // Serveur muet, puis parti.
        let (mut vtest, server) = pair();
        drop(server);
        assert!(vtest.param(1).is_err());
        // Paramètre inconnu, puis connu.
        let (mut vtest, mut server) = pair();
        server
            .write_all(&words(&[2, 15, 0, 99, 2, 15, 1, 64]))
            .unwrap();
        assert_eq!(vtest.param(1), Ok(None));
        assert_eq!(vtest.param(1), Ok(Some(64)));
    }

    #[test]
    fn a_capset_is_bounded() {
        let (mut vtest, mut server) = pair();
        server
            .write_all(&words(&[3, 16, 1, 0x1111_1111, 0x2222_2222]))
            .unwrap();
        assert_eq!(vtest.capset(4, 0).unwrap().unwrap().len(), 8);
        server.write_all(&words(&[1, 16, 0])).unwrap();
        assert_eq!(vtest.capset(4, 0), Ok(None));
        // Un serveur qui annonce un jeu énorme : refusé sans rien lire de plus.
        let (mut vtest, mut server) = pair();
        server.write_all(&words(&[0x4000_0000, 16])).unwrap();
        assert!(vtest.capset(4, 0).is_err());
        // Longueur nulle : pas même le mot de validité.
        let (mut vtest, mut server) = pair();
        server.write_all(&words(&[0, 16])).unwrap();
        assert!(vtest.capset(4, 0).is_err());
    }

    #[test]
    fn a_blob_needs_a_resource_and_one_descriptor() {
        let (mut vtest, mut server) = pair();
        let file = std::fs::File::open("/proc/self/exe").unwrap();
        server.write_all(&words(&[1, 18, 7])).unwrap();
        sys::send_fds(&server, &[file.as_raw_fd()]).unwrap();
        let (resource, _fd) = vtest
            .create_blob(
                BLOB_TYPE_HOST3D,
                BLOB_FLAG_MAPPABLE,
                0x1_0000_2000,
                0x3_0000_0004,
            )
            .unwrap();
        assert_eq!(resource, 7);
        assert_eq!(
            sent(&mut server, 32),
            words(&[6, 18, 2, 1, 0x2000, 1, 4, 3])
        );
        // Ressource nulle.
        let (mut vtest, mut server) = pair();
        server.write_all(&words(&[1, 18, 0])).unwrap();
        sys::send_fds(&server, &[file.as_raw_fd()]).unwrap();
        assert!(
            vtest
                .create_blob(2, 1, 4096, 0)
                .unwrap_err()
                .contains("ressource 0")
        );
        // Pas de descripteur : des octets ordinaires à la place.
        let (mut vtest, mut server) = pair();
        server.write_all(&words(&[1, 18, 9, 0])).unwrap();
        assert!(
            vtest
                .create_blob(2, 1, 4096, 0)
                .unwrap_err()
                .contains("descripteur")
        );
    }
}
