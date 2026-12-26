//! Protocole **provisoire** : ce que le détenteur de l'écran demande à
//! `opaled`. Il disparaîtra quand la scène de Jaspe passera par
//! `opale-wire`.
//!
//! Le moteur de rendu n'a pas l'écran (le pilote graphique le lui refuse).
//! Deux chemins :
//!
//! - **par copie** : il rend, relit, et remet les pixels à qui tient
//!   l'écran, dans une mémoire que celui-ci lui confie ;
//! - **sans copie** : une séance garde la carte ouverte ; chaque image est
//!   dans une sortie de la carte, dont il dit la ressource, et le
//!   détenteur demande au pilote graphique de la montrer telle quelle.
//!
//! | Demande | Mots, joints | Réponse |
//! |---|---|---|
//! | une image | [`OP_FRAME`], largeur, hauteur, 0, et **une poignée** : la mémoire où écrire | [`STATUS_PENDING`] : demande prise, ou un refus |
//! | ouvrir une séance | [`OP_OPEN`], largeur, hauteur, 0, et **une poignée** : le témoin de vie | [`STATUS_PENDING`], ou un refus |
//! | — son issue | [`OP_RESULT`] | état, images de la séance, 0, 0 |
//! | l'image suivante | [`OP_DRAW`], génération de l'image d'avant (0 : rien à en dire), 0 : montrée ou 1 : laissée, 0 | [`STATUS_PENDING`], ou un refus |
//! | — son issue | [`OP_RESULT`] | état, ressource et génération ([`remise`]), zone changée depuis la dernière image montrée (rectangle du protocole d'écran), durée du rendu en microsecondes |
//! | garder la séance | [`OP_KEEP`], 0, 0, 0 | [`STATUS_OK`] aussitôt, sans issue à chercher |
//! | fermer la séance | [`OP_CLOSE`], 0, 0, 0 | [`STATUS_PENDING`], ou un refus |
//! | — son issue | [`OP_RESULT`] | état, 0, 0, 0 : tout est rendu à la carte |
//! | l'issue | [`OP_RESULT`], 0, 0, 0 | état, largeur, hauteur, commandes Venus exécutées |
//!
//! # Une séance
//!
//! Elle est à qui l'a ouverte ([`crate::garde`]) : tout autre appelant
//! reçoit [`STATUS_BUSY`]. Le **témoin de vie** est une mémoire que
//! l'appelant paie : mort, sa séance est fermée dans la seconde. Vivant mais
//! muet pendant [`crate::garde::SILENCE_NS`], elle est fermée aussi, et
//! l'écran perd son image : un bureau immobile dit [`OP_KEEP`] de temps en
//! temps (toute demande compte). Fermée ainsi, la demande suivante reçoit
//! [`STATUS_BAD_REQUEST`] : il rouvre. Rouvrir remplace sa propre séance.
//!
//! Une image est **remise** avec son issue, et sa sortie est à l'appelant
//! jusqu'à ce qu'il dise ce qu'il en a fait ([`crate::remises`]) : montrée,
//! une fois la réponse du pilote graphique reçue, ou laissée. Chaque image se
//! règle à son tour, une par demande : régler l'une ne rend pas les autres.
//! Rendue, sa sortie est reprise au pilote graphique, qui refuse de la montrer
//! jusqu'à l'image suivante qu'elle portera. Sans sortie libre,
//! [`STATUS_BUSY`] : rien n'a changé, la même demande se refait ; une demande
//! qui règle une image a toujours une sortie. Une génération qui n'est pas dehors est refusée
//! ([`STATUS_BAD_REQUEST`]).
//!
//! La fermeture n'est dite bonne qu'une fois confirmée par le pilote
//! graphique ; sans cette preuve, le service meurt, et l'appel de l'issue
//! échoue. L'écran montre alors l'image neutre du pilote : c'est au
//! détenteur de l'écran de présenter la sienne.
//!
//! Basalte n'a pas de réponse différée : la demande est prise aussitôt,
//! le rendu se fait ensuite, et l'issue est servie quand le service
//! revient à sa file. Celui qui demande l'issue attend donc le rendu.
//!
//! Les pixels sont écrits ligne par ligne, sans pas : `0xFFRRGGBB`
//! petit-boutiste, quatre octets par pixel.

use crate::remises::Issue;

/// Étiquette du protocole.
pub const LABEL: u32 = 0x4F50_0001;
/// Demande : rendre la première image dans la mémoire jointe.
pub const OP_FRAME: u64 = 1;
/// Demande : l'issue de la dernière image demandée.
pub const OP_RESULT: u64 = 2;
/// Demande : ouvrir une séance.
pub const OP_OPEN: u64 = 3;
/// Demande : rendre l'image suivante de la séance.
pub const OP_DRAW: u64 = 4;
/// Demande : fermer la séance.
pub const OP_CLOSE: u64 = 5;
/// Demande : garder la séance, rien d'autre.
pub const OP_KEEP: u64 = 6;

/// État : image rendue et écrite.
pub const STATUS_OK: u64 = 0;
/// État : demande qui n'est pas exactement du protocole.
pub const STATUS_BAD_REQUEST: u64 = 1;
/// État : pas d'accélération sur cette machine.
pub const STATUS_NONE: u64 = 2;
/// État : la carte, le pilote ou l'hôte a refusé ; rien n'est écrit.
pub const STATUS_DEVICE: u64 = 3;

/// État : demande prise, l'issue est à demander.
pub const STATUS_PENDING: u64 = 4;

/// État : la séance est à un autre, ou aucune sortie n'est libre.
pub const STATUS_BUSY: u64 = 5;

/// Côté d'une image, au plus.
pub const MAX_SIDE: u32 = 4096;

/// Octets d'une image de cette taille.
#[must_use]
pub const fn bytes(width: u32, height: u32) -> u64 {
    (width as u64)
        .saturating_mul(height as u64)
        .saturating_mul(4)
}

/// Juge une demande : son étiquette, ses mots, le nombre de poignées
/// jointes et la taille en octets de la mémoire jointe (0 si ce n'en est
/// pas une). Rend la taille de l'image à rendre, ou l'état du refus.
///
/// # Errors
///
/// [`STATUS_BAD_REQUEST`] : tout ce qui n'est pas exactement une demande
/// d'image dont la mémoire peut porter les pixels.
pub const fn frame(
    label: u32,
    words: [u64; 4],
    handles: u8,
    memory: u64,
) -> Result<(u32, u32), u64> {
    let [op, width, height, rest] = words;
    if label != LABEL || op != OP_FRAME || rest != 0 || handles != 1 {
        return Err(STATUS_BAD_REQUEST);
    }
    let Some((width, height)) = side(width, height) else {
        return Err(STATUS_BAD_REQUEST);
    };
    if memory < bytes(width, height) {
        return Err(STATUS_BAD_REQUEST);
    }
    Ok((width, height))
}

/// Une demande de séance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seance {
    /// L'ouvrir sur un écran de cette taille.
    Open(u32, u32),
    /// L'image suivante ; ce qu'est devenue l'image de cette génération.
    Draw(Option<(u32, Issue)>),
    /// La fermer.
    Close,
    /// La garder.
    Keep,
}

/// La demande de séance que disent ces mots ; rien si ce n'en est pas
/// exactement une.
#[must_use]
pub const fn seance(label: u32, words: [u64; 4], handles: u8) -> Option<Seance> {
    if label != LABEL {
        return None;
    }
    if handles != 0 {
        return match (words, handles) {
            ([OP_OPEN, width, height, 0], 1) => match side(width, height) {
                Some((width, height)) => Some(Seance::Open(width, height)),
                None => None,
            },
            _ => None,
        };
    }
    match words {
        [OP_DRAW, 0, 0, 0] => Some(Seance::Draw(None)),
        // Bornée par le filtre : elle tient dans 32 bits.
        #[allow(clippy::cast_possible_truncation)]
        [OP_DRAW, generation, issue @ (0 | 1), 0]
            if generation != 0 && generation <= u32::MAX as u64 =>
        {
            let issue = if issue == 0 {
                Issue::Montree
            } else {
                Issue::Laissee
            };
            Some(Seance::Draw(Some((generation as u32, issue))))
        }
        [OP_CLOSE, 0, 0, 0] => Some(Seance::Close),
        [OP_KEEP, 0, 0, 0] => Some(Seance::Keep),
        _ => None,
    }
}

/// Une taille d'image, si aucun côté n'est nul ni démesuré.
const fn side(width: u64, height: u64) -> Option<(u32, u32)> {
    if width == 0 || height == 0 || width > MAX_SIDE as u64 || height > MAX_SIDE as u64 {
        return None;
    }
    // Bornés ci-dessus : les deux tiennent dans 32 bits.
    #[allow(clippy::cast_possible_truncation)]
    Some((width as u32, height as u32))
}

/// Le mot qui nomme une image rendue : sa sortie, et sa génération au-dessus.
#[must_use]
pub const fn remise(resource: u32, generation: u32) -> u64 {
    resource as u64 | (generation as u64) << 32
}

/// Vrai si c'est exactement la demande de l'issue.
#[must_use]
pub const fn result(label: u32, words: [u64; 4], handles: u8) -> bool {
    let [op, a, b, c] = words;
    label == LABEL && op == OP_RESULT && a == 0 && b == 0 && c == 0 && handles == 0
}
