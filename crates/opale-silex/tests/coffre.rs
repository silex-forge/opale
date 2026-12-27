//! Le coffre d'une séance : ce qui se refuse aussitôt, l'issue qui se relit,
//! et surtout « tout oublier », qui ne se dit fait que s'il l'est.
// Code de test : il peut paniquer, indexer et calculer sans garde.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation
)]

mod commun;

use std::cell::RefCell;
use std::rc::Rc;

use commun::{Heure, Noyau, Pret, Table};
use opale_rendu::{Carte, FausseCarte};
use opale_scene::Rect;
use opale_silex::coffre::{Accueil, COPIE_NS, Coffre, Mots, Suite, Travail, derniere};
use opale_silex::confiee::{BAND_PIXELS, Budget};
use opale_silex::image::{
    LABEL, MOTIF_BUDGET, MOTIF_FORME, MOTIF_GENERATION, MOTIF_MEMOIRE, MOTIF_MONTREE, MOTIF_NUMERO,
    MOTIF_PARTAGE, MOTIF_TAILLE, MOTIF_TRANSFERT, OP_CLOSE, OP_DAMAGE, OP_DRAW, OP_FORGET,
    OP_FRAME, OP_KEEP, OP_OPEN, OP_RESULT, OP_SCENE, OP_SHARE, OP_SURFACE, OP_TRANSFER, OP_UNSHARE,
    OP_UPDATE, OP_WIPE, RESTE_CARTE, RESTE_DELAI, RESTE_GENERATION, RESTE_PROJECTION, RESTE_SORTIE,
    STATUS_BAD_REQUEST, STATUS_BUSY, STATUS_DEVICE, STATUS_OK, faute, zone,
};
use opale_silex::projection::{Plages, Projection};

const W: u32 = 64;
const H: u32 = 48;
const BACK: u64 = 0xFF10_2030;
/// Ce que la carte tient sans aucune surface : son écran.
const EMPTY: u64 = (W * H * 4) as u64;
const PIXEL: u32 = 0xFFC3_5A71;

/// Une séance, son client et ce qui l'entoure.
struct Seance {
    coffre: Coffre<Pret>,
    table: Table<FausseCarte>,
    heure: Heure,
    noyau: Rc<Noyau>,
    plages: Rc<Plages>,
    lent: Rc<RefCell<Vec<u8>>>,
}

const fn pair(low: u32, high: u32) -> u64 {
    low as u64 | (high as u64) << 32
}

impl Seance {
    fn new() -> Self {
        let budget = Budget::of(W, H, 2);
        let carte = FausseCarte::new(W, H).unwrap();
        let noyau: Rc<Noyau> = Rc::default();
        let plages = Rc::new(Plages::new(1 << 30, 1 << 40));
        let memory = (Rc::clone(&noyau), Rc::clone(&plages));
        Self {
            coffre: Coffre::new((W, H), 2, &budget, 0),
            table: Table::new(carte, FausseCarte::used, memory),
            heure: Heure::default(),
            noyau,
            plages,
            lent: Rc::new(RefCell::new(vec![0; 16 * 4096])),
        }
    }

    fn accueil(&mut self, words: Mots, handles: u8) -> Accueil {
        self.coffre.accueillir(LABEL, words, (handles, 0))
    }

    /// Ce que ferait `opaled` d'une demande, jusqu'à son issue.
    fn ask(&mut self, words: Mots) -> Suite {
        let handles = u8::from(words[0] == OP_TRANSFER && words[1] != 0);
        let suite = match self.accueil(words, handles) {
            Accueil::Repondre(words) | Accueil::Joindre(words, _) => return Suite::Issue(words),
            Accueil::Prendre(Travail::Scene(asks)) => {
                let (noyau, plages, lent) = (&self.noyau, &self.plages, &self.lent);
                let lend = |_| Pret::new(noyau, plages, lent);
                self.coffre
                    .servir(&mut self.table, &mut self.heure, &asks, lend)
            }
            Accueil::Prendre(Travail::Image(resource)) => {
                self.coffre
                    .dessiner(&mut self.table, &mut self.heure, resource)
            }
            Accueil::Prendre(work) => panic!("{work:?}"),
        };
        self.coffre.finir(&suite);
        suite
    }

    fn ok(&mut self, words: Mots) -> u64 {
        match self.ask(words) {
            Suite::Issue([STATUS_OK, word, _, _]) => word,
            other => panic!("{words:?} : {other:?}"),
        }
    }

    fn lend(&mut self) {
        let bytes = self.lent.borrow().len() as u64;
        self.ok([OP_TRANSFER, bytes, 0, 0]);
    }

    fn write(&self, at: usize, words: &[u32]) {
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        self.lent.borrow_mut()[at..at + bytes.len()].copy_from_slice(&bytes);
    }

    /// Une surface de 8 × 8 remplie de `PIXEL`, montrée, et une image dehors.
    fn shown() -> Self {
        let mut seance = Self::new();
        seance.lend();
        seance.ok([OP_SURFACE, pair(7, 3), pair(8, 8), 0]);
        seance.write(0, &[PIXEL; 64]);
        seance.ok([OP_UPDATE, pair(7, 32), whole(8, 8), 0]);
        seance.write(4096, &[1, 3, 4, 4, 8, 8, 1, 7, 255, 0]);
        seance.ok([OP_SCENE, pair(1, 0), BACK, 4096]);
        assert_ne!(seance.ok([OP_DRAW, 0, 0, 0]), 0);
        assert!(seance.table.carte.pixels().contains(&PIXEL));
        seance
    }

    fn mapped(&self) -> usize {
        self.noyau.pages.borrow().len()
    }
}

fn whole(w: u32, h: u32) -> u64 {
    zone(Rect::new(0, 0, w, h)).unwrap()
}

const fn refus(motif: u64) -> Accueil {
    Accueil::Repondre([STATUS_BAD_REQUEST, motif, 0, 0])
}

#[test]
fn a_wipe_leaves_nothing_and_the_session_goes_on() {
    let mut seance = Seance::shown();
    assert_eq!(seance.mapped(), 16);
    assert_eq!(seance.table.held.len(), 1);
    // La plus petite génération à venir : la première est usée.
    assert_eq!(seance.ok([OP_WIPE, 0, 0, 0]), 2);
    assert_eq!(seance.mapped(), 0, "la projection est absente");
    assert_eq!(seance.noyau.handles.get(), 0);
    assert!(seance.table.held.is_empty(), "le pilote n'a plus d'image");
    assert_eq!(seance.table.carte.used(), EMPTY);
    assert!(seance.table.carte.pixels().iter().all(|p| *p << 8 == 0));
    // Deux fois de suite, puis tout recommence, numéros compris.
    assert_eq!(seance.ok([OP_WIPE, 0, 0, 0]), 2);
    assert_eq!(
        seance.accueil([OP_DRAW, 1, 0, 0], 0),
        refus(MOTIF_GENERATION)
    );
    seance.lend();
    seance.ok([OP_SURFACE, pair(7, 4), pair(8, 8), 0]);
}

/// Chaque chose qui refuse, seule : tout le reste est fait quand même, et
/// l'issue nomme ce qui manque, jamais `OK`.
#[test]
fn a_wipe_that_leaves_something_says_so_and_does_the_rest() {
    let wipe = |seance: &mut Seance| seance.ask([OP_WIPE, 0, 0, 0]);
    for left in 0..16 {
        let mut seance = Seance::shown();
        seance.noyau.retire.set(Some(left));
        assert_eq!(wipe(&mut seance), Suite::Finie(RESTE_PROJECTION), "{left}");
        assert_eq!(seance.mapped(), 16 - left as usize);
        assert_eq!(seance.table.carte.used(), EMPTY, "la carte est effacée");
        assert!(seance.table.held.is_empty(), "les sorties sont reprises");
        // Sa plage ne ressert jamais : une page y est peut-être encore.
        let next = seance.plages.prendre(17 * 4096).unwrap();
        assert!(next > *seance.noyau.pages.borrow().last().unwrap());
        // L'issue se relit telle quelle.
        let issue = [STATUS_DEVICE, RESTE_PROJECTION, 0, 0];
        assert_eq!(
            seance.accueil([OP_RESULT, 0, 0, 0], 0),
            Accueil::Repondre(issue)
        );
    }
    let mut seance = Seance::shown();
    seance.noyau.keeps.set(true);
    assert_eq!(wipe(&mut seance), Suite::Finie(RESTE_PROJECTION));

    let mut seance = Seance::shown();
    seance.table.keeps = true;
    assert_eq!(wipe(&mut seance), Suite::Finie(RESTE_SORTIE));
    assert_eq!((seance.mapped(), seance.table.carte.used()), (0, EMPTY));

    let mut seance = Seance::shown();
    seance.table.sound = false;
    assert_eq!(wipe(&mut seance), Suite::Finie(RESTE_CARTE));
    assert_eq!((seance.mapped(), seance.table.held.len()), (0, 0));
}

/// Fermer efface comme « tout oublier », et ne se dit fait que si c'est vrai.
#[test]
fn a_close_erases_before_the_context_goes() {
    let mut seance = Seance::shown();
    assert_eq!(
        seance.coffre.clore(&mut seance.table),
        Suite::Issue([STATUS_OK, 0, 0, 0])
    );
    assert_eq!((seance.mapped(), seance.noyau.handles.get()), (0, 0));
    assert!(seance.table.held.is_empty(), "le pilote n'a plus d'image");
    assert_eq!(seance.table.carte.used(), EMPTY);
    assert!(seance.table.carte.pixels().iter().all(|p| *p << 8 == 0));
    for reste in [RESTE_PROJECTION, RESTE_SORTIE, RESTE_CARTE] {
        let mut seance = Seance::shown();
        match reste {
            RESTE_PROJECTION => seance.noyau.retire.set(Some(3)),
            RESTE_SORTIE => seance.table.keeps = true,
            _ => seance.table.sound = false,
        }
        let ended = seance.coffre.clore(&mut seance.table);
        assert_eq!(ended, Suite::Finie(reste));
        assert_eq!(seance.table.carte.used(), EMPTY, "la carte est effacée");
    }
}

/// Une projection refusée en route, et dont le début ne se retire pas : le
/// client reçoit « mémoire refusée », mais elle reste à l'inventaire, et
/// l'oubli ne se dit pas fait tant qu'elle y est.
#[test]
fn a_projection_refused_halfway_is_not_forgotten_by_a_wipe() {
    let halfway = || {
        let mut seance = Seance::new();
        seance.noyau.projette.set(Some(8));
        seance.noyau.retire.set(Some(3));
        let refused = [STATUS_BAD_REQUEST, MOTIF_MEMOIRE, 0, 0];
        let asks = [OP_TRANSFER, 16 * 4096, 0, 0];
        assert_eq!(seance.ask(asks), Suite::Issue(refused));
        assert_eq!(seance.mapped(), 5);
        seance
    };
    // Le noyau refuse encore : tout autre oubli ou rendu le dit.
    for asks in [[OP_WIPE, 0, 0, 0], [OP_TRANSFER, 0, 0, 0]] {
        let mut seance = halfway();
        assert_eq!(seance.ask(asks), Suite::Finie(RESTE_PROJECTION));
        assert_eq!(seance.mapped(), 5);
    }
    let mut seance = halfway();
    assert!(!seance.coffre.fermer(&mut seance.table));
    // Il accepte enfin : repris depuis le début, puis vraiment oublié.
    let mut seance = halfway();
    seance.noyau.retire.set(None);
    seance.ok([OP_WIPE, 0, 0, 0]);
    assert_eq!(seance.mapped(), 0);
    seance.noyau.projette.set(None);
    seance.lend();
}

/// Une mémoire refusée dont la poignée ne se ferme pas : `opaled` pourrait
/// encore la projeter. L'oubli ne se dit pas fait, même si le noyau accepte
/// ensuite : aucune fermeture ne peut plus être confirmée.
#[test]
fn a_refused_memory_whose_handle_stays_is_never_said_forgotten() {
    for asks in [[OP_WIPE, 0, 0, 0], [OP_TRANSFER, 0, 0, 0]] {
        let mut seance = Seance::new();
        seance.noyau.projette.set(Some(0));
        seance.noyau.keeps.set(true);
        let refused = [STATUS_BAD_REQUEST, MOTIF_MEMOIRE, 0, 0];
        let lent = [OP_TRANSFER, 16 * 4096, 0, 0];
        assert_eq!(seance.ask(lent), Suite::Issue(refused));
        assert_eq!((seance.mapped(), seance.noyau.handles.get()), (0, 1));
        seance.noyau.keeps.set(false);
        assert_eq!(seance.ask(asks), Suite::Finie(RESTE_PROJECTION));
    }
}

/// Une mémoire que son auteur a reprise pendant qu'elle était prêtée : ni
/// page ni poignée ne reste, l'oubli est vrai et se dit, et rien n'en est
/// retenu contre la suite.
#[test]
fn a_memory_taken_back_by_its_owner_is_forgotten() {
    for asks in [[OP_WIPE, 0, 0, 0], [OP_TRANSFER, 0, 0, 0]] {
        let mut seance = Seance::shown();
        seance.noyau.revoke();
        seance.ok(asks);
        assert_eq!((seance.mapped(), seance.noyau.handles.get()), (0, 0));
        // Une autre mémoire, prêtée ensuite, se rend comme la première.
        seance.noyau.taken.set(false);
        seance.lend();
        seance.ok([OP_WIPE, 0, 0, 0]);
        assert!(seance.coffre.fermer(&mut seance.table));
    }
}

/// Reprise, puis lue : la faute de page a lieu. Rien ne la prévient, ne la
/// change en refus ni ne recommence ; sur Silex, `opaled` y meurt.
#[test]
#[should_panic(expected = "page absente")]
fn reading_a_memory_taken_back_is_a_fault() {
    let mut seance = Seance::shown();
    seance.noyau.revoke();
    let _ = seance.ask([OP_UPDATE, pair(7, 32), whole(8, 8), 0]);
}

/// Plus de plages non retirées qu'il n'y a de place : plus rien n'est jamais
/// dit retiré, même une fois les autres reprises.
#[test]
fn an_inventory_that_overflows_never_says_clean() {
    let plages = Plages::new(1 << 30, 1 << 40);
    let refuse = |_, _| Err::<u64, ()>(());
    let all = |_, left| Ok::<u64, ()>(left);
    let leave = || {
        let made = Projection::ouvrir(&plages, 1, 1, |_, _, _| Ok(()), refuse);
        assert!(!made.unwrap().fermer(&plages, refuse));
    };
    assert!(plages.purger(refuse));
    (0..8).for_each(|_| leave());
    assert!(!plages.purger(refuse));
    assert!(plages.purger(all));
    (0..9).for_each(|_| leave());
    assert!(!plages.purger(all));
}

/// Une projection qui reste finit la séance partout où une se retire.
#[test]
fn a_projection_left_behind_is_never_passed_over() {
    for asks in [[OP_TRANSFER, 0, 0, 0], [OP_TRANSFER, 16 * 4096, 0, 0]] {
        let mut seance = Seance::shown();
        seance.noyau.retire.set(Some(3));
        assert_eq!(seance.ask(asks), Suite::Finie(RESTE_PROJECTION));
    }
    let mut seance = Seance::shown();
    seance.noyau.retire.set(Some(15));
    assert!(!seance.coffre.fermer(&mut seance.table));
    let mut seance = Seance::shown();
    assert!(seance.coffre.fermer(&mut seance.table));
    assert_eq!(seance.mapped(), 0);
    assert!(
        seance.coffre.fermer(&mut seance.table),
        "plus rien à retirer"
    );
    // Remplacée ou rendue sans faute : une seule projection, puis aucune.
    let mut seance = Seance::shown();
    seance.lend();
    assert_eq!((seance.mapped(), seance.noyau.handles.get()), (16, 1));
    seance.ok([OP_TRANSFER, 0, 0, 0]);
    assert_eq!((seance.mapped(), seance.noyau.handles.get()), (0, 0));
}

/// Tout ce qui se décide sans lire le transfert ni demander à la carte est
/// refusé aussitôt, et l'issue d'avant se relit encore.
#[test]
fn a_refusal_known_at_once_keeps_the_outcome() {
    let mut seance = Seance::shown();
    let result = [OP_RESULT, 0, 0, 0];
    let outcome = seance.accueil(result, 0);
    let drawn = |words: &Mots| words[0] == STATUS_OK && words[1] != 0;
    assert!(matches!(&outcome, Accueil::Repondre(words) if drawn(words)));
    let past = zone(Rect::new(0, 1, 8, 8)).unwrap();
    let cases = [
        // La scène : trop de couches, bande, fond, décalage sans couche.
        ([OP_SCENE, pair(65, 0), BACK, 0], MOTIF_FORME),
        ([OP_SCENE, pair(u32::MAX, 0), BACK, 0], MOTIF_FORME),
        ([OP_SCENE, pair(1, H + 1), BACK, 0], MOTIF_FORME),
        ([OP_SCENE, pair(1, 0), 0x7F10_2030, 0], MOTIF_FORME),
        ([OP_SCENE, pair(0, 0), BACK, 4], MOTIF_FORME),
        ([OP_SCENE, pair(1, 0), BACK, 2], MOTIF_TRANSFERT),
        (
            [OP_SCENE, pair(2, 0), BACK, 16 * 4096 - 76],
            MOTIF_TRANSFERT,
        ),
        // Une zone : numéro, bornes, pas, place dans le transfert.
        ([OP_UPDATE, pair(8, 32), whole(8, 8), 0], MOTIF_NUMERO),
        ([OP_UPDATE, pair(7, 32), past, 0], MOTIF_TAILLE),
        ([OP_UPDATE, pair(7, 32), 0, 0], MOTIF_TAILLE),
        ([OP_UPDATE, pair(7, 28), whole(8, 8), 0], MOTIF_FORME),
        ([OP_UPDATE, pair(7, 34), whole(8, 8), 0], MOTIF_FORME),
        ([OP_UPDATE, pair(7, 32), whole(8, 8), 1], MOTIF_TRANSFERT),
        (
            [OP_UPDATE, pair(7, 32), whole(8, 8), u64::MAX - 3],
            MOTIF_TRANSFERT,
        ),
        // Une surface : prise, trop grande ; montrée, inconnue.
        ([OP_SURFACE, pair(7, 3), pair(8, 8), 0], MOTIF_NUMERO),
        ([OP_SURFACE, pair(8, 3), pair(4096, 513), 0], MOTIF_TAILLE),
        ([OP_FORGET, 7, 0, 0], MOTIF_MONTREE),
        ([OP_FORGET, 8, 0, 0], MOTIF_NUMERO),
        ([OP_DRAW, 9, 0, 0], MOTIF_GENERATION),
        ([OP_WIPE, 1, 0, 0], MOTIF_FORME),
        ([OP_FRAME, pair(8, 8), 0, 0], MOTIF_FORME),
        ([OP_UNSHARE + 1, 0, 0, 0], 0),
    ];
    for (words, motif) in cases {
        assert_eq!(seance.accueil(words, 0), refus(motif), "{words:?}");
        assert_eq!(seance.accueil(result, 0), outcome, "{words:?}");
    }
    let kept = Accueil::Repondre([STATUS_OK, 0, 0, 0]);
    assert_eq!(seance.accueil([OP_KEEP, 0, 0, 0], 0), kept);
    assert_eq!(seance.accueil(result, 0), outcome);
    // Au bord, tout passe.
    let edge = [
        [OP_SCENE, pair(1, H), BACK, 16 * 4096 - 40],
        [OP_SCENE, pair(0, 0), BACK, 0],
        [OP_UPDATE, pair(7, 32), whole(8, 8), 15 * 4096 + 3840],
        [OP_SURFACE, pair(8, 3), pair(4096, 512), 0],
        [OP_CLOSE, 0, 0, 0],
    ];
    for words in edge {
        assert!(
            matches!(seance.accueil(words, 0), Accueil::Prendre(_)),
            "{words:?}"
        );
    }
}

#[test]
fn bytes_joined_to_any_request_refuse_it() {
    let mut seance = Seance::shown();
    let result = seance.accueil([OP_RESULT, 0, 0, 0], 0);
    for op in OP_FRAME..=OP_WIPE {
        for bytes in [1, 256] {
            let judged = seance.coffre.accueillir(LABEL, [op, 0, 0, 0], (0, bytes));
            assert_eq!(judged, refus(MOTIF_FORME), "{op}");
        }
    }
    let unknown = seance.coffre.accueillir(LABEL, [99, 0, 0, 0], (0, 1));
    assert_eq!(unknown, refus(0));
    let other = seance
        .coffre
        .accueillir(LABEL + 1, [OP_KEEP, 0, 0, 0], (0, 1));
    assert_eq!(other, refus(0));
    assert_eq!(seance.accueil([OP_RESULT, 0, 0, 0], 0), result);
}

/// Acquitter ne touche pas au pilote : la sortie n'est reprise qu'une fois
/// la réponse partie, et un pilote qui la garde finit la séance.
#[test]
fn an_acknowledged_output_is_taken_back_after_the_answer() {
    let mut seance = Seance::shown();
    let before = seance.table.held.clone();
    let taken = seance.accueil([OP_DRAW, 1, 0, 0], 0);
    let resource = before.first().copied();
    assert_eq!(taken, Accueil::Prendre(Travail::Image(resource)));
    assert_eq!(seance.table.held, before, "rien n'est encore demandé");
    seance.table.keeps = true;
    let suite = seance
        .coffre
        .dessiner(&mut seance.table, &mut seance.heure, resource);
    assert_eq!(suite, Suite::Finie(RESTE_SORTIE));

    let mut seance = Seance::shown();
    // Rien de neuf : l'acquittement est pris quand même.
    assert_eq!(seance.ok([OP_DRAW, 1, 0, 0]), 0);
    assert!(seance.table.held.is_empty());
    assert_eq!(
        seance.accueil([OP_DRAW, 1, 0, 0], 0),
        refus(MOTIF_GENERATION)
    );
}

#[test]
fn two_images_out_make_the_third_busy() {
    let mut seance = Seance::shown();
    seance.ok([OP_SCENE, pair(0, 0), BACK, 0]);
    assert_ne!(seance.ok([OP_DRAW, 0, 0, 0]), 0);
    let busy = Accueil::Repondre([STATUS_BUSY, 0, 0, 0]);
    assert_eq!(seance.accueil([OP_DRAW, 0, 0, 0], 0), busy);
}

/// L'annonce, le restant et le refus disent le même budget.
#[test]
fn the_announced_budget_is_the_one_that_can_be_used() {
    let budget = Budget::of(W, H, 2);
    // L'ouverture a pris moins que sa part : la marge ne va pas aux surfaces.
    let opened = (1 << 20) + EMPTY;
    let mut seance = Seance::new();
    seance.table.carte = FausseCarte::with_budget(W, H, budget.surfaces + EMPTY).unwrap();
    seance.table.used = |carte| (1 << 20) + carte.used();
    seance.coffre = Coffre::new((W, H), 2, &budget, opened);
    assert_eq!(seance.coffre.plafond(), opened + budget.surfaces);
    let Accueil::Repondre([STATUS_OK, all, most, counts]) = seance.accueil([OP_RESULT, 0, 0, 0], 0)
    else {
        panic!("l'ouverture a son issue")
    };
    assert_eq!((all, most, counts), (64 << 20, 8 << 20, pair(64, 64)));
    // Huit surfaces au plus grand, exactement.
    let big = pair(2048, 1024);
    for number in 1..=8 {
        let left = seance.ok([OP_SURFACE, pair(number, 0), big, 0]);
        assert_eq!(left, all - u64::from(number) * most);
    }
    let refused = Suite::Issue([STATUS_BAD_REQUEST, MOTIF_BUDGET, 0, 0]);
    assert_eq!(seance.ask([OP_SURFACE, pair(9, 0), pair(1, 1), 0]), refused);
    assert_eq!(seance.ok([OP_FORGET, 1, 0, 0]), most);
}

/// Une copie en plusieurs bandes, qui dure ou dont le client meurt.
#[test]
fn a_long_copy_stops_between_two_bands() {
    let bands = 4;
    let (w, h) = (4096, BAND_PIXELS / 4096 * bands);
    let bands = u64::from(bands);
    let big = || {
        let mut seance = Seance::new();
        seance.lent = Rc::new(RefCell::new(vec![7; (w * h * 4) as usize]));
        seance.lend();
        seance.ok([OP_SURFACE, pair(7, 3), pair(w, h), 0]);
        seance
    };
    let asks = [OP_UPDATE, pair(7, w * 4), whole(w, h), 0];
    let late = Suite::Finie(RESTE_DELAI);
    // Au bord : la dernière bande commence juste avant l'échéance.
    let mut seance = big();
    seance.heure.step = (COPIE_NS - 1) / (bands - 1);
    seance.ok(asks);
    assert_eq!(u64::from(seance.heure.asked), bands);
    let mut seance = big();
    seance.heure.step = COPIE_NS.div_ceil(bands - 1);
    assert_eq!(seance.ask(asks), late);
    let mut seance = big();
    seance.heure.dead = true;
    assert_eq!(seance.ask(asks), late);
    assert_eq!(seance.heure.asked, 2, "dès la première bande");
    let mut seance = big();
    seance.heure.stopped = true;
    assert_eq!(seance.ask(asks), late);
    // Tout tient dans une bande : rien n'est demandé au client.
    let mut seance = big();
    seance.heure.dead = true;
    seance.ok([OP_UPDATE, pair(7, 32), whole(8, 8), 0]);
}

/// À bout de générations : tout est effacé quand même, et la séance finit au
/// lieu d'en annoncer une qui n'existe pas.
#[test]
fn a_session_out_of_generations_ends_wiped() {
    let budget = Budget::of(W, H, 2);
    let last = |last| {
        let mut seance = Seance::new();
        seance.coffre = Coffre::new((W, H), 2, &budget, EMPTY).depuis(2, last);
        seance.lend();
        seance
    };
    let mut seance = last(u32::MAX);
    assert_eq!(
        seance.ask([OP_DRAW, 0, 0, 0]),
        Suite::Finie(RESTE_GENERATION)
    );
    // Fermer, lui, n'a plus d'image à numéroter : tout est effacé, c'est fait.
    let mut seance = last(u32::MAX);
    let closed = seance.coffre.clore(&mut seance.table);
    assert_eq!(closed, Suite::Issue([STATUS_OK, 0, 0, 0]));
    assert_eq!(seance.mapped(), 0);
    let mut seance = last(u32::MAX);
    assert_eq!(
        seance.ask([OP_WIPE, 0, 0, 0]),
        Suite::Finie(RESTE_GENERATION)
    );
    assert_eq!(seance.mapped(), 0);
    let mut seance = last(u32::MAX - 1);
    assert_eq!(seance.ok([OP_WIPE, 0, 0, 0]), u64::from(u32::MAX));
}

/// Une surface que la carte n'a pas recouverte n'est pas dite oubliée.
#[test]
fn a_forget_the_card_refuses_ends_the_session() {
    let mut seance = Seance::shown();
    seance.ok([OP_SCENE, pair(0, 0), BACK, 0]);
    seance.table.sound = false;
    assert_eq!(seance.ask([OP_FORGET, 7, 0, 0]), Suite::Finie(RESTE_CARTE));
}

/// Hors d'une séance, seules les demandes qui n'en veulent pas ont une
/// forme ; à toute autre, le motif 0 dit qu'il n'y en a pas.
#[test]
fn without_a_session_only_its_own_requests_have_a_shape() {
    for op in 0..=OP_UNSHARE + 1 {
        let words = [op, 0, 0, 0];
        let known = (OP_FRAME..=OP_UNSHARE).contains(&op);
        let alone = [OP_FRAME, OP_RESULT, OP_OPEN].contains(&op);
        assert_eq!(faute(LABEL, words, true), u64::from(known) * MOTIF_FORME);
        assert_eq!(faute(LABEL, words, false), u64::from(alone) * MOTIF_FORME);
        assert_eq!(faute(LABEL + 1, words, true), 0);
    }
}

/// Un service qui va mourir ne rend son issue qu'à qui la demande
/// exactement ; tout le reste est « occupé », et il attend encore.
#[test]
fn a_dying_service_gives_its_outcome_only_to_its_request() {
    let outcome = (5, [STATUS_DEVICE, RESTE_PROJECTION, 0, 0]);
    let result = [OP_RESULT, 0, 0, 0];
    let busy = ([STATUS_BUSY, 0, 0, 0], false);
    let ask = |caller, label, words, joined| derniere(outcome, caller, (label, words), joined);
    assert_eq!(ask(5, LABEL, result, (0, 0)), (outcome.1, true));
    assert_eq!(ask(6, LABEL, result, (0, 0)), busy);
    assert_eq!(ask(5, LABEL + 1, result, (0, 0)), busy);
    assert_eq!(ask(5, LABEL, result, (1, 0)), busy);
    assert_eq!(ask(5, LABEL, result, (0, 1)), busy);
    assert_eq!(ask(5, LABEL, [OP_RESULT, 0, 0, 1], (0, 0)), busy);
    for op in [OP_KEEP, OP_WIPE, OP_CLOSE, OP_OPEN] {
        assert_eq!(ask(5, LABEL, [op, 0, 0, 0], (0, 0)), busy);
    }
}

#[test]
fn a_memory_refused_keeps_the_one_before() {
    let mut seance = Seance::shown();
    let asks = seance.accueil([OP_TRANSFER, 4096, 0, 0], 1);
    let Accueil::Prendre(Travail::Scene(asks)) = asks else {
        panic!("{asks:?}")
    };
    let (table, heure) = (&mut seance.table, &mut seance.heure);
    let suite = seance.coffre.servir(table, heure, &asks, |_| None);
    let refused = [STATUS_BAD_REQUEST, MOTIF_MEMOIRE, 0, 0];
    assert_eq!(suite, Suite::Issue(refused));
    assert_eq!(seance.mapped(), 16);
    seance.ok([OP_UPDATE, pair(7, 32), whole(8, 8), 0]);
}

#[test]
fn opening_and_closing_are_handed_over() {
    let mut seance = Seance::shown();
    assert_eq!(
        seance.accueil([OP_OPEN, 800, 600, 0], 1),
        Accueil::Prendre(Travail::Ouvrir(800, 600))
    );
    assert_eq!(
        seance.accueil([OP_OPEN, 800, 600, 0], 0),
        refus(MOTIF_FORME)
    );
    assert_eq!(
        seance.accueil([OP_CLOSE, 0, 0, 0], 0),
        Accueil::Prendre(Travail::Fermer)
    );
    // Sans heure, aucune image n'est rendue : la séance finit.
    seance.heure.stopped = true;
    assert_eq!(seance.ask([OP_DRAW, 0, 0, 0]), Suite::Finie(RESTE_CARTE));
    let _ = seance.table.carte.size();
}

const RESULT: Mots = [OP_RESULT, 0, 0, 0];

/// La poignée part avec la première lecture de l'issue, et elle seule ; une
/// autre demande prise entre-temps la perd.
#[test]
fn the_handle_of_a_share_is_joined_once() {
    let mut seance = Seance::new();
    seance.ok([OP_SURFACE, pair(7, 3), pair(8, 8), 0]);
    let suite = seance.ask([OP_SHARE, 7, 0, 0]);
    let words = [STATUS_OK, 8192, pair(64, 2), 4096];
    assert_eq!(suite, Suite::Issue(words));
    let Accueil::Joindre(said, resource) = seance.accueil(RESULT, 0) else {
        panic!("rien de joint");
    };
    assert_eq!(said, words);
    assert!(seance.table.carte.lent(resource).is_some());
    assert_eq!(seance.accueil(RESULT, 0), Accueil::Repondre(words));

    for next in [
        [OP_SURFACE, pair(8, 3), pair(8, 8), 0],
        [OP_DRAW, 0, 0, 0],
        [OP_UNSHARE, 7, 0, 0],
        [OP_WIPE, 0, 0, 0],
    ] {
        let mut seance = Seance::new();
        seance.ok([OP_SURFACE, pair(7, 3), pair(8, 8), 0]);
        seance.ok([OP_SHARE, 7, 0, 0]);
        seance.ask(next);
        let after = seance.accueil(RESULT, 0);
        assert!(matches!(after, Accueil::Repondre(_)), "{next:?}");
    }
}

/// Une zone repeinte se dit sans issue : celle d'avant se relit.
#[test]
fn a_painted_zone_is_answered_at_once_and_shown_by_the_next_image() {
    let mut seance = Seance::shown();
    seance.ok([OP_SURFACE, pair(9, 3), pair(8, 8), 0]);
    seance.ok([OP_SHARE, 9, 0, 0]);
    let Accueil::Joindre(issue, resource) = seance.accueil(RESULT, 0) else {
        panic!("rien de joint");
    };
    seance.write(4096, &[1, 3, 4, 4, 8, 8, 1, 9, 255, 0]);
    seance.ok([OP_SCENE, pair(1, 0), BACK, 4096]);
    seance.table.carte.lent(resource).unwrap().fill(0xFF12_3456);
    let before = seance.accueil(RESULT, 0);
    let said = seance.accueil([OP_DAMAGE, pair(9, 1), whole(8, 8), 0], 0);
    assert_eq!(said, Accueil::Repondre([STATUS_OK, 0, 0, 0]));
    assert_eq!(seance.accueil(RESULT, 0), before);
    assert_eq!(
        seance.accueil([OP_DAMAGE, pair(7, 0), whole(8, 8), 0], 0),
        refus(MOTIF_PARTAGE)
    );
    assert_ne!(seance.ok([OP_DRAW, 0, 0, 0]), 0);
    assert!(seance.table.carte.pixels().contains(&0xFF12_3456));
    // Et « tout oublier » la reprend.
    seance.ok([OP_WIPE, 0, 0, 0]);
    assert!(seance.table.carte.lent(resource).is_none());
    assert_eq!(seance.table.carte.used(), EMPTY);
    let _ = issue;
}

/// L'issue du rendu des tampons dit les octets qui restent, comme l'oubli.
#[test]
fn giving_buffers_back_says_the_bytes_left() {
    let mut seance = Seance::new();
    seance.ok([OP_SURFACE, pair(7, 3), pair(8, 8), 0]);
    let left = seance.ok([OP_FORGET, 7, 0, 0]);
    seance.ok([OP_SURFACE, pair(7, 3), pair(8, 8), 0]);
    seance.ok([OP_SHARE, 7, 0, 0]);
    let given = seance.ok([OP_UNSHARE, 7, 0, 0]);
    assert_eq!(given, left - 8 * 8 * 4);
}
