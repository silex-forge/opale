//! Le coffre d'une séance : **tout** ce qui peut porter un pixel confié, et la
//! seule fonction qui l'oublie.
//!
//! | Ce qui en porte | Où | Comment il s'efface |
//! |---|---|---|
//! | la mémoire de transfert, au client | [`Transfert`], et l'inventaire des projections non retirées | déprojetée, le noyau disant chaque page traitée |
//! | la scène, les surfaces | [`Confiee`] | vidées ; la carte recouvre ses images |
//! | l'échange, l'écran, le relais, les sorties, les commandes | la carte ([`Carte::wipe`]) | recouverts, barrière reçue |
//! | les mémoires partagées, au client | la carte ([`Carte::wipe`]) | reprises par le pilote, puis mises à zéro par la carte |
//! | les images dehors | [`Remises`] | sorties reprises au pilote |
//! | les copies de passage | le tas | mis à zéro par le tas lui-même, en rendant chaque bloc |
//!
//! [`Coffre::oublier`] les parcourt tous, même si l'un refuse, et ne dit
//! « fait » que si chacun l'est. Ici et dans la scène, l'état d'après est
//! **neuf** : construit de rien, il ne garde de l'ancien que des nombres, un à
//! un ; l'ancien, consommé, part au tas qui l'efface. Dans la carte, chaque
//! champ est nommé et classé. Un champ de plus ne se compile donc pas sans
//! qu'on dise ce qu'il devient ; qu'il soit bien traité, les essais le disent.
//!
//! Le reste d'une séance est ici aussi, hors de ce qui touche le noyau : ce
//! qui se refuse aussitôt, et l'issue qui se relit.

use opale_rendu::{Carte, TAMPONS};

use crate::confiee::{Budget, Confiee, Echec, Lecture};
use crate::image::{
    self, Demande, MOTIF_GENERATION, MOTIF_MEMOIRE, RESTE_CARTE, RESTE_DELAI, RESTE_GENERATION,
    RESTE_PROJECTION, RESTE_SORTIE, STATUS_BAD_REQUEST, STATUS_BUSY, STATUS_DEVICE, STATUS_OK,
    Seance,
};
use crate::remises::{Refus, Remises};

/// Les mots d'une réponse.
pub type Mots = [u64; 4];

/// Ce que dure au plus la copie d'une zone : au-delà, la séance finit. Une
/// bande commencée va à son terme, que la carte borne elle-même.
pub const COPIE_NS: u64 = 3_000_000_000;
/// Surfaces et couches, au plus : ce que dit l'ouverture.
const COUNTS: (u32, u32) = (64, 64);
#[allow(clippy::cast_possible_truncation)]
const _: () = assert!(
    opale_rendu::MAX_SURFACES as u32 == COUNTS.0 && opale_scene::MAX_LAYERS as u32 == COUNTS.1
);

/// La carte et le pilote, vus d'une séance.
pub trait Chevalet {
    /// La carte.
    type Carte: Carte;
    /// La carte.
    fn carte(&mut self) -> &mut Self::Carte;
    /// Octets qu'elle tient.
    fn tenus(&self) -> u64;
    /// Rien n'y a échoué, un oubli refusé compris.
    fn saine(&self) -> bool;
    /// Reprend cette sortie au pilote : il ne la copie plus, et ne la
    /// montrera pas avant qu'elle soit remise.
    fn reprendre(&mut self, resource: u32) -> bool;
    /// Réessaie de retirer chaque projection dont le retrait n'a pas été
    /// confirmé, d'où qu'elle vienne ; vrai s'il n'en reste aucune
    /// ([`crate::projection::Plages::purger`]).
    fn purger(&mut self) -> bool;
    /// Remet au pilote la sortie qui porte la dernière image.
    fn remettre(&mut self) -> Option<u32>;
}

/// La mémoire de transfert d'un client, projetée ici.
pub trait Transfert: Lecture {
    /// La déprojette et la ferme ; vrai seulement si plus rien n'en est
    /// projeté. Faux, ce qui reste est à l'inventaire ([`Chevalet::purger`]).
    fn retirer(self) -> bool;
}

/// L'heure, et le client.
pub trait Veille {
    /// L'heure en nanosecondes, si le noyau la donne.
    fn now(&mut self) -> Option<u64>;
    /// Le client est-il mort ?
    fn mort(&mut self) -> bool;
}

/// Ce que devient une demande prise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suite {
    /// Son issue, et la séance continue.
    Issue(Mots),
    /// La séance finit : ce qui a manqué (`RESTE_…`).
    Finie(u64),
}

impl Suite {
    /// L'issue à rendre.
    #[must_use]
    pub const fn mots(&self) -> Mots {
        match self {
            Self::Issue(words) => *words,
            Self::Finie(reste) => [STATUS_DEVICE, *reste, 0, 0],
        }
    }
}

/// Ce qu'une demande devient à son arrivée, avant tout effet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accueil {
    /// Cette réponse, et rien d'autre : l'issue d'avant se relit encore.
    Repondre(Mots),
    /// Cette réponse, et la poignée de cette ressource : dite une seule fois.
    Joindre(Mots, u32),
    /// Prise : répondre « en cours », puis la faire.
    Prendre(Travail),
}

/// Une demande prise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Travail {
    /// Une demande de scène.
    Scene(Demande),
    /// Une image de plus, cette sortie étant à reprendre d'abord.
    Image(Option<u32>),
    /// Une autre séance, pour un écran de cette taille ; son témoin de vie
    /// est à juger avant de la prendre.
    Ouvrir(u32, u32),
    /// Fermer.
    Fermer,
}

/// La dernière réponse d'un service qui va mourir (une projection reste) à
/// un message de `caller` : ses mots, et si c'est l'issue. Seul qui l'attend,
/// `owner`, la reçoit, et seulement s'il demande exactement une issue ; tout
/// le reste reçoit « occupé ».
#[must_use]
pub fn derniere(
    (owner, issue): (u64, Mots),
    caller: u64,
    (label, words): (u32, Mots),
    (handles, bytes): (u8, u64),
) -> (Mots, bool) {
    let asked = image::result(label, words, handles) && bytes == 0;
    if asked && caller == owner {
        (issue, true)
    } else {
        ([STATUS_BUSY, 0, 0, 0], false)
    }
}

const fn fait(word: u64) -> Suite {
    Suite::Issue([STATUS_OK, word, 0, 0])
}

/// Un refus de ce motif.
#[must_use]
pub const fn refus(motif: u64) -> Mots {
    [STATUS_BAD_REQUEST, motif, 0, 0]
}

/// Ce que tient une séance.
pub struct Coffre<T> {
    confiee: Confiee,
    remises: Remises,
    transfert: Option<T>,
    /// L'issue de la dernière demande prise : elle se relit.
    issue: Mots,
    /// La mémoire partagée dont la poignée part avec la prochaine lecture de
    /// l'issue.
    joindre: Option<u32>,
    /// Octets que la carte peut tenir : ce que l'ouverture a pris, et les
    /// surfaces.
    plafond: u64,
}

impl<T: Transfert> Coffre<T> {
    /// Le coffre d'une séance dont l'ouverture a pris `tenus` octets de carte.
    #[must_use]
    pub fn new((width, height): (u32, u32), outputs: usize, budget: &Budget, tenus: u64) -> Self {
        let limits = image::pair(COUNTS.0, COUNTS.1);
        Self {
            confiee: Confiee::new(width, height, budget.surface),
            remises: Remises::new(outputs),
            transfert: None,
            issue: [STATUS_OK, budget.surfaces, budget.surface, limits],
            joindre: None,
            plafond: tenus.saturating_add(budget.surfaces),
        }
    }

    /// Le même, la génération `last` étant la dernière prise.
    #[must_use]
    pub fn depuis(mut self, outputs: usize, last: u32) -> Self {
        self.remises = Remises::suite(outputs, last);
        self
    }

    /// Octets que la carte peut tenir en tout.
    #[must_use]
    pub const fn plafond(&self) -> u64 {
        self.plafond
    }

    /// Juge un message de qui tient la séance : ses mots, le nombre de
    /// poignées et d'octets joints. Tout refus qui ne dépend ni du contenu
    /// du transfert, ni de la carte, ni du pilote est rendu ici.
    pub fn accueillir(&mut self, label: u32, words: Mots, (handles, bytes): (u8, u64)) -> Accueil {
        let refused = |motif| Accueil::Repondre(refus(motif));
        if bytes != 0 {
            return refused(image::faute(label, words, true));
        }
        if image::result(label, words, handles) {
            return match self.joindre.take() {
                Some(resource) => Accueil::Joindre(self.issue, resource),
                None => Accueil::Repondre(self.issue),
            };
        }
        if let Some(said) = image::abime(label, words, handles) {
            let taken =
                said.and_then(|(number, tampon, zone)| self.confiee.repeint(number, tampon, zone));
            return match taken {
                Ok(()) => Accueil::Repondre([STATUS_OK, 0, 0, 0]),
                Err(motif) => refused(motif),
            };
        }
        if let Some(asks) = image::demande(label, words, handles) {
            let lent = self.transfert.as_ref().map(Lecture::bytes);
            let judged = asks.and_then(|asks| self.confiee.juger(lent, &asks).map(|()| asks));
            return match judged {
                Ok(asks) => Accueil::Prendre(Travail::Scene(asks)),
                Err(motif) => refused(motif),
            };
        }
        match image::seance(label, words, handles) {
            Some(Seance::Open(width, height)) => Accueil::Prendre(Travail::Ouvrir(width, height)),
            // Seul l'acquittement est réglé : reprendre la sortie demande au
            // pilote, et attend que la réponse soit partie.
            Some(Seance::Draw(before)) => match self.remises.demander(before) {
                Ok(resource) => Accueil::Prendre(Travail::Image(resource)),
                Err(Refus::Inconnue) => refused(MOTIF_GENERATION),
                Err(Refus::Occupee) => Accueil::Repondre([STATUS_BUSY, 0, 0, 0]),
            },
            Some(Seance::Close) => Accueil::Prendre(Travail::Fermer),
            Some(Seance::Keep) => Accueil::Repondre([STATUS_OK, 0, 0, 0]),
            None => refused(image::faute(label, words, true)),
        }
    }

    /// Garde l'issue d'une demande faite.
    pub const fn finir(&mut self, suite: &Suite) {
        self.issue = suite.mots();
    }

    /// Fait une demande de scène. `emprunter` projette la mémoire jointe, de
    /// tant d'octets.
    pub fn servir(
        &mut self,
        chevalet: &mut impl Chevalet,
        veille: &mut impl Veille,
        asks: &Demande,
        emprunter: impl FnOnce(u64) -> Option<T>,
    ) -> Suite {
        self.joindre = None;
        let source = self.transfert.as_ref();
        let mut late = false;
        let mut budget = false;
        let result = match *asks {
            Demande::Transfer(bytes) => {
                let Some(lent) = emprunter(bytes) else {
                    return Suite::Issue(refus(MOTIF_MEMOIRE));
                };
                return self.changer(chevalet, Some(lent));
            }
            Demande::Rendre => return self.changer(chevalet, None),
            Demande::Wipe => return self.oublier(chevalet),
            Demande::Surface {
                number,
                owner,
                size,
                protegee,
            } => {
                budget = true;
                let carte = chevalet.carte();
                self.confiee.create(carte, (number, owner), size, protegee)
            }
            Demande::Partager(number) => match self.confiee.share(chevalet.carte(), number) {
                Ok(place) => {
                    self.joindre = Some(place.resource);
                    let form = image::pair(place.stride, TAMPONS);
                    return Suite::Issue([STATUS_OK, place.bytes(), form, place.step]);
                }
                Err(error) => Err(error),
            },
            Demande::Departager(number) => {
                budget = true;
                self.confiee.unshare(chevalet.carte(), number)
            }
            Demande::Forget(number) => {
                budget = true;
                self.confiee.forget(chevalet.carte(), number)
            }
            Demande::Update {
                number,
                stride,
                zone,
                offset,
            } => {
                let zone = image::unzone(zone);
                let end = veille.now().map(|now| now.saturating_add(COPIE_NS));
                let on = || {
                    let soon = veille.now().zip(end).is_some_and(|(now, end)| now < end);
                    late = !soon || veille.mort();
                    !late
                };
                let at = (offset, stride);
                self.confiee
                    .update(chevalet.carte(), source, (number, zone), at, on)
            }
            Demande::Scene {
                count,
                band,
                background,
                offset,
            } => {
                let look = (background, band);
                self.confiee.replace(source, (count, offset), look)
            }
        };
        match result {
            _ if late => Suite::Finie(RESTE_DELAI),
            Err(Echec::Refus(motif, rank)) => {
                Suite::Issue([STATUS_BAD_REQUEST, motif, u64::from(rank), 0])
            }
            Ok(()) if chevalet.saine() => fait(if budget {
                self.plafond.saturating_sub(chevalet.tenus())
            } else {
                0
            }),
            Ok(()) | Err(Echec::Carte) => Suite::Finie(RESTE_CARTE),
        }
    }

    /// Prend cette mémoire de transfert à la place de l'autre.
    fn changer(&mut self, chevalet: &mut impl Chevalet, lent: Option<T>) -> Suite {
        let old = core::mem::replace(&mut self.transfert, lent);
        if !old.is_none_or(Transfert::retirer) || !chevalet.purger() {
            return Suite::Finie(RESTE_PROJECTION);
        }
        fait(0)
    }

    /// Rend l'image suivante, `resource` étant à reprendre d'abord.
    pub fn dessiner(
        &mut self,
        chevalet: &mut impl Chevalet,
        veille: &mut impl Veille,
        resource: Option<u32>,
    ) -> Suite {
        self.joindre = None;
        if resource.is_some_and(|resource| !chevalet.reprendre(resource)) {
            return Suite::Finie(RESTE_SORTIE);
        }
        self.image(chevalet, veille)
            .unwrap_or(Suite::Finie(RESTE_CARTE))
    }

    fn image(&mut self, chevalet: &mut impl Chevalet, veille: &mut impl Veille) -> Option<Suite> {
        let started = veille.now()?;
        let missed = self.remises.missed();
        let Some(zone) = self.confiee.draw(chevalet.carte(), missed).ok()? else {
            return Some(fait(0));
        };
        let micros = veille.now()?.saturating_sub(started) / 1000;
        let resource = chevalet.remettre()?;
        let Some(given) = self.remises.remettre(resource, zone) else {
            return Some(Suite::Finie(RESTE_GENERATION));
        };
        let zone = image::zone(given.zone)?;
        let name = image::remise(resource, given.generation);
        Some(Suite::Issue([STATUS_OK, name, zone, micros]))
    }

    /// « Tout oublier », sans fermer la séance. Tout est parcouru, même si
    /// quelque chose refuse. Une issue bonne dit que plus rien de ce qui a
    /// été confié n'est tenu ici ni sur la carte ; toute autre finit la
    /// séance, et dit ce qui reste.
    pub fn oublier(&mut self, chevalet: &mut impl Chevalet) -> Suite {
        // Les sorties d'abord : le pilote ne peut plus en montrer une.
        let (out, next) = self.remises.vider();
        let old = core::mem::replace(
            self,
            Self {
                confiee: self.confiee.vierge(),
                // Vidées ; il n'en reste que le compte des générations.
                remises: self.remises.clone(),
                transfert: None,
                // Jusqu'à la vraie, une issue qui ne promet rien.
                issue: Suite::Finie(RESTE_CARTE).mots(),
                joindre: None,
                plafond: self.plafond,
            },
        );
        let mut back = true;
        for resource in out.into_iter().flatten() {
            back &= chevalet.reprendre(resource);
        }
        // Une projection refusée en route n'est pas dans la séance, mais elle
        // est à l'inventaire : elle compte aussi.
        let gone = old.transfert.is_none_or(Transfert::retirer) && chevalet.purger();
        let covered = chevalet.carte().wipe().is_ok() && chevalet.saine();
        match next {
            _ if !gone => Suite::Finie(RESTE_PROJECTION),
            _ if !back => Suite::Finie(RESTE_SORTIE),
            _ if !covered => Suite::Finie(RESTE_CARTE),
            None => Suite::Finie(RESTE_GENERATION),
            Some(next) => fait(u64::from(next)),
        }
    }

    /// La fermeture que demande le client (`OP_CLOSE`) : tout est oublié et
    /// effacé comme par [`Coffre::oublier`], avant que le contexte soit
    /// détruit. Une issue bonne le dit fait ; toute autre dit ce qui reste. La
    /// séance finit dans tous les cas.
    pub fn clore(&mut self, chevalet: &mut impl Chevalet) -> Suite {
        match self.oublier(chevalet) {
            // Il n'y aura plus d'image : que leur compte soit épuisé n'y fait
            // rien.
            Suite::Issue(_) | Suite::Finie(RESTE_GENERATION) => fait(0),
            reste @ Suite::Finie(_) => reste,
        }
    }

    /// La séance finit : retire la projection du client. Vrai si plus rien
    /// n'en est projeté. Ce que tient la carte part avec son contexte, sans
    /// être recouvert : seuls [`Coffre::oublier`] et [`Coffre::clore`]
    /// effacent à coup sûr.
    #[must_use]
    pub fn fermer(&mut self, chevalet: &mut impl Chevalet) -> bool {
        self.transfert.take().is_none_or(Transfert::retirer) && chevalet.purger()
    }
}
