//! L'anneau d'`opale-venus` contre le serveur réel : plein, puis refusé par
//! l'hôte, puis face à un `head` menteur.
//!
//! Le serveur réel ne ment pas. Pour le troisième essai c'est donc le banc
//! qui écrit un `head` faux dans la mémoire **réellement partagée** avec le
//! serveur, pendant que celui-ci dort : le client doit le refuser exactement
//! comme s'il venait de l'hôte. Ce que cet essai prouve, c'est le refus du
//! client sur une vraie session ; il ne dit rien d'un serveur malveillant.

use crate::venus::{Session, session_error};
use crate::vtest::Result;
use opale_venus::ring::{STATUS_IDLE, Shared};
use opale_vk::{VkDevice, VkFence};
use std::time::{Duration, Instant};

/// Tampon du petit anneau de l'essai « plein ».
pub const SMALL: u32 = 4096;
/// Nombre de remplissages : les positions font plusieurs fois le tour du
/// tampon.
const ROUNDS: u32 = 5;

/// Ce que l'essai « plein » a vu.
#[derive(Debug)]
pub struct Plein {
    /// Commandes écrites en tout.
    pub commands: u32,
    /// Octets écrits en tout.
    pub bytes: u64,
    /// Tours : fois où l'anneau a été rempli devant l'hôte endormi.
    pub busy: u32,
    /// Fois où la session a trouvé l'anneau plein et a dû attendre l'hôte.
    pub waited: u32,
}

fn version(session: &mut Session) -> Result<u32> {
    let mut version = 0u32;
    let result = session.call(
        "vkEnumerateInstanceVersion",
        |e, f| opale_vk::vk_enumerate_instance_version(e, f, &0),
        |d| opale_vk::vk_enumerate_instance_version_reply(d, &mut version),
    )?;
    if result != 0 || version < 1 << 22 {
        return Err(format!(
            "vkEnumerateInstanceVersion : résultat {result}, version {version:#x}"
        ));
    }
    Ok(version)
}

/// Les mots `head`, `tail` et `status` de l'anneau, lus tels quels dans la
/// mémoire partagée : le banc regarde l'anneau du dehors.
fn words(session: &Session) -> Result<(u32, u32, u32)> {
    let layout = *session.venus.ring().layout();
    let read = |offset| {
        session
            .port
            .ring
            .load(offset)
            .ok_or("anneau illisible".to_owned())
    };
    Ok((read(layout.head)?, read(layout.tail)?, read(layout.status)?))
}

/// Attend que l'hôte ait tout lu et dorme.
fn asleep(session: &mut Session) -> Result<()> {
    let start = Instant::now();
    loop {
        let (head, tail, status) = words(session)?;
        if status & STATUS_IDLE != 0 && head == tail {
            return Ok(());
        }
        if start.elapsed() > Duration::from_secs(5) {
            return Err(
                "l'hôte ne s'endort pas : l'essai de l'anneau plein ne peut pas être joué"
                    .to_owned(),
            );
        }
        std::thread::sleep(Duration::from_micros(200));
    }
}

/// Remplit un petit anneau pendant que l'hôte dort (ses réveils sont
/// retenus), jusqu'à ce qu'une commande de plus n'y tienne pas ; rend alors
/// les réveils et écrit cette commande : la session doit trouver l'anneau
/// plein, réveiller l'hôte, attendre, et continuer. Recommence, pour que les
/// positions fassent plusieurs fois le tour ; puis vérifie que la session
/// répond encore.
pub fn plein(session: &mut Session) -> Result<Plein> {
    version(session)?;
    // Une commande sans effet et toujours valide : replacer à zéro le
    // curseur de la zone de réponse.
    let mut buffer = [0u8; 64];
    let mut enc = opale_vk::Encoder::new(&mut buffer);
    opale_vk::vk_seek_reply_command_stream_mesa(&mut enc, 0, 0)
        .map_err(|e| format!("encodage : {e:?}"))?;
    let command = enc.bytes().to_vec();
    let size = u32::try_from(command.len()).map_err(|e| e.to_string())?;

    let mut seen = Plein {
        commands: 0,
        bytes: 0,
        busy: 0,
        waited: 0,
    };
    let write = |session: &mut Session, seen: &mut Plein| {
        seen.commands += 1;
        seen.bytes += u64::from(size);
        session
            .venus
            .run(&mut session.port, &command)
            .map_err(|e| session_error("remplissage de l'anneau", e))
    };
    for round in 0..ROUNDS {
        asleep(session)?;
        session.port.mute = true;
        let full = session.venus.full();
        loop {
            let (head, tail, _) = words(session)?;
            // Ce que l'hôte écrit dans `head` n'est pas cru : pas de
            // soustraction qui déborde.
            if SMALL.saturating_sub(tail.wrapping_sub(head)) < size {
                break;
            }
            write(session, &mut seen)?;
            if seen.bytes > u64::from(SMALL) * u64::from(ROUNDS + 2) {
                return Err(format!(
                    "tour {round} : l'anneau n'est jamais plein — l'hôte lit sans être réveillé"
                ));
            }
        }
        if session.venus.full() != full {
            return Err(format!(
                "tour {round} : la session a attendu alors que l'anneau avait de la place"
            ));
        }
        seen.busy += 1;
        // Une commande de plus : elle ne tient pas. La session attend l'hôte,
        // qu'elle doit réveiller elle-même.
        session.port.mute = false;
        let last = write(session, &mut seen)?;
        if session.venus.full() == full {
            return Err(format!(
                "tour {round} : une commande a été écrite dans un anneau plein"
            ));
        }
        seen.waited += session.venus.full() - full;
        session.settle("vidage de l'anneau", last)?;
        let (head, tail, _) = words(session)?;
        if head != tail {
            return Err(format!(
                "tour {round} : la commande {last} est dite exécutée et il reste {} octets",
                tail.wrapping_sub(head)
            ));
        }
    }
    if seen.bytes <= u64::from(SMALL) * 2 {
        return Err("les positions n'ont pas fait le tour du tampon".to_owned());
    }
    // La session répond encore, positions passées plusieurs fois par zéro.
    version(session)?;
    Ok(seen)
}

/// Une commande que l'hôte refuse (un objet inconnu) : l'anneau passe en
/// état `FATAL`, le client le dit, et plus rien n'est écrit ensuite.
pub fn refus(session: &mut Session) -> Result<()> {
    version(session)?;
    let refused = session.call(
        "vkGetFenceStatus (objets inconnus)",
        |e, f| opale_vk::vk_get_fence_status(e, f, VkDevice(0xDEAD), VkFence(0xBEEF)),
        opale_vk::vk_get_fence_status_reply,
    );
    match refused {
        Err(message) if message.contains("FATAL") => {}
        other => {
            return Err(format!(
                "une commande sur des objets inconnus n'a pas été refusée : {other:?}"
            ));
        }
    }
    let tail = words(session)?.1;
    match version(session) {
        Err(message) if message.contains("FATAL") => {}
        other => {
            return Err(format!(
                "la session sert encore après un refus de l'hôte : {other:?}"
            ));
        }
    }
    if words(session)?.1 != tail {
        return Err("une commande a été écrite pour un hôte qui a renoncé".to_owned());
    }
    Ok(())
}

/// Un `head` faux, écrit par le banc dans la mémoire partagée pendant que
/// l'hôte dort : au-delà de `tail` si `beyond`, sinon en arrière.
pub fn menteur(session: &mut Session, beyond: bool) -> Result<()> {
    for _ in 0..3 {
        version(session)?;
    }
    asleep(session)?;
    let layout = *session.venus.ring().layout();
    let (honest, tail, _) = words(session)?;
    let back = honest.checked_sub(4);
    let (true, Some(back)) = (honest == tail, back) else {
        return Err(format!(
            "état de départ inattendu : head {honest}, tail {tail}"
        ));
    };
    let lie = if beyond { tail.wrapping_add(64) } else { back };
    session
        .port
        .ring
        .store(layout.head, lie)
        .ok_or("head non inscriptible")?;
    match version(session) {
        Err(message) if message.contains("ment sur") => {}
        other => {
            return Err(format!(
                "un head faux ({lie} pour {honest}) n'a pas été refusé : {other:?}"
            ));
        }
    }
    if words(session)?.1 != tail {
        return Err("une commande a été écrite sur la foi d'un head faux".to_owned());
    }
    // Même si la valeur honnête revient, l'anneau ne sert plus.
    session
        .port
        .ring
        .store(layout.head, honest)
        .ok_or("head non inscriptible")?;
    match version(session) {
        Err(message) if message.contains("ment sur") => Ok(()),
        other => Err(format!(
            "l'anneau sert de nouveau après un mensonge : {other:?}"
        )),
    }
}
