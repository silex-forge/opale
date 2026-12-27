//! Protocole d'`opaled` : ce que le détenteur de l'écran lui demande, et la
//! scène qu'il lui confie.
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
//! | — son issue | [`OP_RESULT`] | état, octets des surfaces, octets d'une surface au plus, surfaces et couches au plus ([`pair`]) |
//! | l'image suivante | [`OP_DRAW`], génération de l'image d'avant (0 : rien à en dire), 0 : montrée ou 1 : laissée, 0 | [`STATUS_PENDING`], ou un refus |
//! | — son issue | [`OP_RESULT`] | état, ressource et génération ([`remise`]), zone changée depuis la dernière image montrée (rectangle du protocole d'écran), durée du rendu en microsecondes ; tout à 0 : rien de neuf, aucune sortie prise |
//! | prêter la mémoire de transfert | [`OP_TRANSFER`], octets, 0, 0, et **une poignée** ; sans poignée et 0 octet : la reprendre | [`STATUS_PENDING`], ou un refus ; issue : état |
//! | créer une surface | [`OP_SURFACE`], numéro et propriétaire, largeur et hauteur, 0 ou [`PROTEGEE`] | de même ; issue : état, octets qui restent |
//! | y copier une zone | [`OP_UPDATE`], numéro et pas, zone, décalage | de même ; issue : état |
//! | la peindre soi-même | [`OP_SHARE`], numéro, 0, 0 | de même ; issue : état, octets, pas et tampons ([`pair`]), écart entre deux tampons, et **une poignée**, jointe à la première lecture de l'issue |
//! | dire une zone repeinte | [`OP_DAMAGE`], numéro et tampon, zone, 0 | [`STATUS_OK`] aussitôt, sans issue à chercher, ou un refus |
//! | ne plus la peindre soi-même | [`OP_UNSHARE`], numéro, 0, 0 | de même ; issue : état, octets qui restent |
//! | l'oublier | [`OP_FORGET`], numéro, 0, 0 | de même ; issue : état, octets qui restent |
//! | remplacer la scène | [`OP_SCENE`], couches et bande de confiance, fond, décalage | de même ; issue : état |
//! | tout oublier | [`OP_WIPE`], 0, 0, 0 | de même ; issue : état, plus petite génération à venir |
//! | garder la séance | [`OP_KEEP`], 0, 0, 0 | [`STATUS_OK`] aussitôt, sans issue à chercher |
//! | fermer la séance | [`OP_CLOSE`], 0, 0, 0 | [`STATUS_PENDING`], ou un refus |
//! | — son issue | [`OP_RESULT`] | état, 0, 0, 0 : tout est rendu à la carte |
//! | l'issue | [`OP_RESULT`], 0, 0, 0 | celle de la dernière demande prise ; d'une image isolée : état, largeur, hauteur, commandes Venus exécutées |
//!
//! Une issue se relit : elle reste la même jusqu'à ce qu'une autre demande
//! soit prise ([`STATUS_PENDING`]). Un refus **immédiat** la laisse, comme
//! [`OP_KEEP`] ; un refus venu avec l'issue l'a remplacée.
//!
//! Un refus [`STATUS_BAD_REQUEST`] dit son motif au mot 1 (`MOTIF_…`), et pour
//! une couche son rang au mot 2 ; motif 0 : aucune séance, ou demande
//! inconnue. Il n'a rien changé. Tout ce qui se juge sans lire le transfert ni
//! demander à la carte est refusé aussitôt ([`crate::coffre`]).
//! [`STATUS_DEVICE`] finit la séance et dit au mot 1 ce qui a manqué
//! (`RESTE_…`) ; la demande a pu être faite en partie.
//!
//! # La scène confiée
//!
//! Le client garde ses tampons. Il copie ce qui a changé dans une **mémoire
//! de transfert** qu'il paie et prête en lecture seule ; `opaled` en prend
//! une copie, une seule fois : la scène est jugée dans cette copie, les pixels
//! vont à la carte sans être jugés ([`crate::confiee`]).
//! Une scène remplace l'ancienne d'un bloc, ou est refusée entière. Les
//! numéros de surface sont ceux du client ; ceux de la carte ne sortent pas.
//!
//! # Peindre soi-même
//!
//! Une surface **partagée** a deux tampons dans une mémoire de la carte, que le
//! client projette et peint. Il dit les zones repeintes ([`OP_DAMAGE`]) et dans
//! quel tampon ; la carte les copie dans l'image privée de la surface au début
//! de l'image suivante ([`OP_DRAW`]). Le tampon nommé est à `opaled` jusqu'à
//! l'issue bonne de cette image : le client peint l'autre. Seules les zones
//! dites doivent y être justes : rien d'autre n'en est lu.
//!
//! Une surface qu'une autre recouvre rend ses tampons ([`OP_UNSHARE`]) et les
//! redemande quand elle redevient visible : la carte n'a pas la place d'en
//! tenir plusieurs aussi grandes que l'écran. Les zones déjà dites sont prises
//! d'abord ; l'image reste, seul ce qui change est à repeindre.
//!
//! La mémoire est **reprise** à cette demande, quand la surface est oubliée, par
//! [`OP_WIPE`], et à la fin de la séance, quelle qu'en soit la cause, la mort
//! d'`opaled` comprise : y toucher ensuite est une faute. Le client n'y écrit
//! donc que par une routine qui y survit (`opale_memoire::Pretee`), et n'en lit
//! rien. Refusée, ou inconnue d'un service plus ancien, la demande laisse la
//! surface comme elle était : la copie ([`OP_UPDATE`]) sert toujours.
//!
//! « Tout oublier » reprend les sorties au pilote, retire la mémoire de
//! transfert, recouvre puis détruit les surfaces, noircit tout ce qui a porté
//! un pixel confié, sans fermer la séance ([`crate::coffre::Coffre::oublier`]).
//! [`STATUS_OK`] dit que tout cela est fait. L'écran ne change pas : c'est au
//! client de présenter le sien.
//!
//! # Une séance
//!
//! Elle est à qui l'a ouverte ([`crate::garde`]) : tout autre appelant
//! reçoit [`STATUS_BUSY`]. Le **témoin de vie** est une mémoire que
//! l'appelant paie : mort, sa séance est fermée dans la seconde, ou à la fin
//! de la demande en cours. Vivant mais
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
//! Fermer ([`OP_CLOSE`]) efface d'abord comme « tout oublier »
//! ([`crate::coffre::Coffre::clore`]) ; [`STATUS_DEVICE`] dit ce qui n'a pas pu
//! l'être, et la séance est finie quand même.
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
//! Les pixels rendus par [`OP_FRAME`], et eux seuls, sont écrits ligne par
//! ligne, sans pas : `0xFFRRGGBB` petit-boutiste, quatre octets par pixel. Une
//! zone d'[`OP_UPDATE`] a son pas et son alpha.

use crate::remises::Issue;
use opale_rendu::{Partagee, TAMPONS};
use opale_scene::Rect;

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
/// Ce qui a manqué, au mot 1 de l'issue d'une séance finie par
/// `STATUS_DEVICE`. Après un [`OP_WIPE`], quel qu'il soit, `opaled` **n'est
/// pas propre**. 0 : rien de plus à en dire.
///
/// La carte, le pilote ou l'hôte a refusé, ou n'a pas répondu à temps.
pub const RESTE_CARTE: u64 = 1;
/// Une sortie n'a pas été reprise au pilote : il peut encore la montrer.
pub const RESTE_SORTIE: u64 = 2;
/// Une mémoire de transfert est peut-être encore projetée. Le service meurt
/// une fois cette issue lue, ou peu après : c'est ce qui la retire.
pub const RESTE_PROJECTION: u64 = 3;
/// Plus aucune génération à donner. Tout le reste a été effacé.
pub const RESTE_GENERATION: u64 = 4;
/// Une copie a duré plus que [`crate::coffre::COPIE_NS`], ou qui la demandait
/// est mort ; elle s'est arrêtée en route.
pub const RESTE_DELAI: u64 = 5;
/// Demande : prendre ou rendre la mémoire de transfert.
pub const OP_TRANSFER: u64 = 7;
/// Demande : créer une surface.
pub const OP_SURFACE: u64 = 8;
/// Demande : changer une zone d'une surface.
pub const OP_UPDATE: u64 = 9;
/// Demande : oublier une surface.
pub const OP_FORGET: u64 = 10;
/// Demande : remplacer la scène.
pub const OP_SCENE: u64 = 11;
/// Demande : tout oublier, sans fermer la séance.
pub const OP_WIPE: u64 = 12;

/// Demande : une mémoire où peindre soi-même une surface.
pub const OP_SHARE: u64 = 13;
/// Demande : une zone d'une surface partagée est repeinte.
pub const OP_DAMAGE: u64 = 14;
/// Demande : rendre les tampons d'une surface partagée ; son image reste.
pub const OP_UNSHARE: u64 = 15;
/// Dernier mot d'[`OP_SURFACE`] : cette surface ne se partage jamais.
pub const PROTEGEE: u64 = 1;

/// État : image rendue et écrite.
pub const STATUS_OK: u64 = 0;
/// État : demande qui n'est pas exactement du protocole.
pub const STATUS_BAD_REQUEST: u64 = 1;
/// État : pas d'accélération sur cette machine.
pub const STATUS_NONE: u64 = 2;
/// État : la carte, le pilote ou l'hôte a refusé, ou autre chose a manqué
/// (`RESTE_…`, au mot 1) ; la demande a pu être faite en partie.
pub const STATUS_DEVICE: u64 = 3;

/// État : demande prise, l'issue est à demander.
pub const STATUS_PENDING: u64 = 4;

/// État : la séance est à un autre, ou aucune sortie n'est libre.
pub const STATUS_BUSY: u64 = 5;

/// Motif : un champ hors du protocole.
pub const MOTIF_FORME: u64 = 1;
/// Motif : pas de mémoire de transfert, ou lecture hors de celle-ci.
pub const MOTIF_TRANSFERT: u64 = 2;
/// Motif : la mémoire jointe ne convient pas.
pub const MOTIF_MEMOIRE: u64 = 3;
/// Motif : numéro de surface inconnu, ou déjà pris.
pub const MOTIF_NUMERO: u64 = 4;
/// Motif : surface trop grande, ou zone hors de la surface.
pub const MOTIF_TAILLE: u64 = 5;
/// Motif : plus de place pour une surface.
pub const MOTIF_PLACES: u64 = 6;
/// Motif : plus d'octets de carte.
pub const MOTIF_BUDGET: u64 = 7;
/// Motif : la scène montre encore cette surface.
pub const MOTIF_MONTREE: u64 = 8;
/// Motif : couche refusée ; son rang suit.
pub const MOTIF_COUCHE: u64 = 9;
/// Motif : l'image dont l'issue est dite n'est pas dehors.
pub const MOTIF_GENERATION: u64 = 10;

/// Motif : la surface est protégée, ou du système : jamais partagée.
pub const MOTIF_PROTEGEE: u64 = 11;
/// Motif : la surface est déjà partagée (elle ne prend plus de copie), ou ne
/// l'est pas (elle n'a pas de tampon à dire repeint).
pub const MOTIF_PARTAGE: u64 = 12;

/// Octets de la mémoire de transfert, au plus.
pub const MAX_TRANSFER: u64 = 64 << 20;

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

/// Une demande qui porte sur la scène et ses surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Demande {
    /// Prendre la mémoire jointe pour transfert, de tant d'octets.
    Transfer(u64),
    /// Rendre la mémoire de transfert.
    Rendre,
    /// Créer une surface transparente.
    Surface {
        /// Son numéro, choisi par l'appelant.
        number: u32,
        /// À qui elle est.
        owner: u32,
        /// Largeur et hauteur.
        size: (u32, u32),
        /// Jamais partagée.
        protegee: bool,
    },
    /// Ouvrir à l'appelant une mémoire où peindre cette surface.
    Partager(u32),
    /// La lui reprendre ; l'image reste.
    Departager(u32),
    /// Changer une zone d'une surface.
    Update {
        /// Son numéro.
        number: u32,
        /// Octets d'une ligne à la suivante dans le transfert.
        stride: u32,
        /// Le rectangle, tel que le protocole d'écran le range.
        zone: u64,
        /// Où commencent ses pixels dans le transfert.
        offset: u64,
    },
    /// Oublier une surface.
    Forget(u32),
    /// Remplacer la scène.
    Scene {
        /// Nombre de couches.
        count: u32,
        /// Lignes de la bande de confiance.
        band: u32,
        /// Couleur du fond.
        background: u32,
        /// Où commencent les couches dans le transfert.
        offset: u64,
    },
    /// Tout oublier.
    Wipe,
}

/// Une zone repeinte : numéro, tampon et rectangle. Rien si ces mots ne sont
/// pas une [`OP_DAMAGE`], un motif si c'en est une mal faite.
#[must_use]
pub fn abime(label: u32, words: [u64; 4], handles: u8) -> Option<Result<(u32, u32, Rect), u64>> {
    let [op, name, zone, rest] = words;
    if label != LABEL || op != OP_DAMAGE {
        return None;
    }
    let (number, tampon) = halves(name);
    let whole = number != 0 && rest == 0 && handles == 0;
    let said = (number, tampon, unzone(zone));
    Some(whole.then_some(said).ok_or(MOTIF_FORME))
}

/// La demande que disent ces mots ; rien si ce n'est pas l'une des demandes
/// de scène, un motif si c'en est une mal faite. Seuls les champs sont jugés
/// ici, pas ce qu'ils désignent.
#[must_use]
pub fn demande(label: u32, words: [u64; 4], handles: u8) -> Option<Result<Demande, u64>> {
    let [op, a, b, c] = words;
    if label != LABEL || op == OP_DAMAGE || !(OP_TRANSFER..=OP_UNSHARE).contains(&op) {
        return None;
    }
    Some(lire(op, [a, b, c], handles).ok_or(MOTIF_FORME))
}

fn lire(op: u64, words: [u64; 3], handles: u8) -> Option<Demande> {
    if let (OP_TRANSFER, [bytes, 0, 0], 1) = (op, words, handles) {
        let whole = bytes.is_multiple_of(4096) && (4096..=MAX_TRANSFER).contains(&bytes);
        return whole.then_some(Demande::Transfer(bytes));
    }
    if handles != 0 {
        return None;
    }
    match (op, words) {
        (OP_TRANSFER, [0, 0, 0]) => Some(Demande::Rendre),
        (OP_SHARE, [number, 0, 0]) => {
            let number = u32::try_from(number).ok()?;
            (number != 0).then_some(Demande::Partager(number))
        }
        (OP_UNSHARE, [number, 0, 0]) => {
            let number = u32::try_from(number).ok()?;
            (number != 0).then_some(Demande::Departager(number))
        }
        (OP_SURFACE, [name, size, kind @ (0 | PROTEGEE)]) => {
            let ((number, owner), (width, height)) = (halves(name), halves(size));
            let size = side(u64::from(width), u64::from(height))?;
            (number != 0).then_some(Demande::Surface {
                number,
                owner,
                size,
                protegee: kind == PROTEGEE,
            })
        }
        (OP_UPDATE, [name, zone, offset]) => {
            let (number, stride) = halves(name);
            (number != 0 && stride.is_multiple_of(4)).then_some(Demande::Update {
                number,
                stride,
                zone,
                offset,
            })
        }
        (OP_FORGET, [number, 0, 0]) => {
            let number = u32::try_from(number).ok()?;
            (number != 0).then_some(Demande::Forget(number))
        }
        (OP_SCENE, [name, background, offset]) => {
            let (count, band) = halves(name);
            Some(Demande::Scene {
                count,
                band,
                background: u32::try_from(background).ok()?,
                offset,
            })
        }
        (OP_WIPE, [0, 0, 0]) => Some(Demande::Wipe),
        _ => None,
    }
}

/// La mémoire qu'annonce cette issue d'[`OP_SHARE`], jugée par le client : celle
/// que demande une surface de cette taille, et rien d'autre. Il n'en projette
/// ainsi jamais plus que ce qu'il a demandé, quoi que dise un service moins
/// fiable que lui.
#[must_use]
pub fn partagee(answer: [u64; 4], (width, height): (u32, u32)) -> Option<Partagee> {
    let place = Partagee::of(width, height)?;
    let form = pair(place.stride, TAMPONS);
    (answer == [STATUS_OK, place.bytes(), form, place.step]).then_some(place)
}

/// Le mot qui range deux moitiés, la basse d'abord.
#[must_use]
pub const fn pair(low: u32, high: u32) -> u64 {
    low as u64 | (high as u64) << 32
}

/// Le mot qui range une zone, comme le protocole d'écran : bords gauche,
/// haut, droit et bas, seize bits chacun. Rien si elle n'y tient pas.
#[must_use]
pub fn zone(rect: Rect) -> Option<u64> {
    let ends = [
        i64::from(rect.x),
        i64::from(rect.y),
        rect.right(),
        rect.bottom(),
    ];
    let mut word = 0;
    for end in ends.into_iter().rev() {
        word = word << 16 | u64::from(u16::try_from(end).ok()?);
    }
    Some(word)
}

/// La zone que range ce mot ; vide si elle est à l'envers.
#[must_use]
pub fn unzone(word: u64) -> Rect {
    let end =
        |rank: u32| i64::from(u16::try_from(word >> rank.saturating_mul(16) & 0xFFFF).unwrap_or(0));
    Rect::from_edges(end(0), end(1), end(2), end(3))
}

/// Les deux moitiés d'un mot, la basse d'abord.
fn halves(word: u64) -> (u32, u32) {
    let half = |value: u64| u32::try_from(value & 0xFFFF_FFFF).unwrap_or(0);
    (half(word), half(word >> 32))
}

/// Le motif d'une demande mal faite : [`MOTIF_FORME`] si elle est du
/// protocole, sinon 0. Hors d'une séance, seules celles qui n'en veulent pas
/// ont une forme : à toute autre, 0 dit qu'il n'y a pas de séance.
#[must_use]
pub fn faute(label: u32, words: [u64; 4], seance: bool) -> u64 {
    let [op, ..] = words;
    let last = if seance { OP_UNSHARE } else { OP_OPEN };
    if label == LABEL && (OP_FRAME..=last).contains(&op) {
        MOTIF_FORME
    } else {
        0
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
