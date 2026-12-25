//! Ce que le service décide, sans noyau : rendre une session à coup sûr, à
//! qui est la séance, quelles sorties sont encore lues, quand renoncer, où
//! projeter.
// Code de test : il peut paniquer et calculer sans garde.
#![allow(
    clippy::unwrap_used,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing
)]

use opale_scene::Rect;
use opale_silex::cloture::{Bilan, Bonjour, Sessions, Usure, tenir};
use opale_silex::delai::{Delai, TOURS};
use opale_silex::garde::{Garde, REFUS, REGARD_NS, SILENCE_NS};
use opale_silex::projection::{Plages, retirer};
use opale_silex::remises::{Issue, Remises};

struct Pilote(Vec<Bonjour>, usize);

impl Sessions for Pilote {
    fn bonjour(&mut self) -> Bonjour {
        self.1 += 1;
        self.0.remove(0)
    }
}

const OUVERTE: Bonjour = Bonjour::Ouverte;

#[test]
fn a_session_is_given_back_only_if_the_driver_says_so() {
    let mut pilote = Pilote(vec![OUVERTE, OUVERTE], 0);
    // Quoi que donne la session, y compris un anneau refusé en route.
    assert_eq!(
        tenir(&mut pilote, |_| Err::<(), _>("anneau")),
        Bilan::Rendue(Err("anneau"))
    );
    assert_eq!(pilote.1, 2);
    for second in [Bonjour::Muette, Bonjour::Refusee(5), Bonjour::Absente] {
        let mut pilote = Pilote(vec![OUVERTE, second], 0);
        assert_eq!(
            tenir(&mut pilote, |_| 7),
            Bilan::Incertaine(7),
            "{second:?}"
        );
    }
    // Jamais ouverte : rien n'est joué, rien n'est à rendre.
    for first in [Bonjour::Muette, Bonjour::Refusee(5), Bonjour::Absente] {
        let mut pilote = Pilote(vec![first], 0);
        let mut played = false;
        assert_eq!(tenir(&mut pilote, |_| played = true), Bilan::Refusee(first));
        assert!(!played);
        assert_eq!(pilote.1, 1);
    }
}

#[test]
fn a_worn_window_is_said_before_it_fails_a_session() {
    let mut usure = Usure::default();
    assert!(!usure.usee(), "rien de joué");
    for rank in 0..3 {
        usure.session(100);
        usure.pris(20);
        usure.pris(10);
        // 30, 60, 90 pris : la quatrième ne tiendrait pas.
        assert_eq!(usure.usee(), rank == 2, "{rank}");
    }
    // Juste ce qu'il faut suffit.
    let mut usure = Usure::default();
    usure.session(60);
    usure.pris(30);
    assert!(!usure.usee());
    // La plus grosse compte, pas la dernière.
    usure.session(90);
    usure.pris(1);
    assert!(!usure.usee());
    usure.session(60);
    assert!(usure.usee());
}

#[test]
fn a_delay_ends_even_without_a_clock() {
    let mut delai = Delai::new(Some(100), 50);
    assert!(!delai.passe(Some(100)));
    assert!(!delai.passe(Some(149)));
    assert!(delai.passe(Some(150)), "échéance comprise");
    // L'horloge refuse au départ, ou en route.
    assert!(Delai::new(None, 50).passe(None));
    assert!(Delai::new(None, 50).passe(Some(1)));
    assert!(Delai::new(Some(100), 50).passe(None));
    // Une échéance au bout des nombres, une heure qui n'avance pas.
    assert!(Delai::new(Some(u64::MAX - 1), 50).passe(Some(u64::MAX)));
    let mut stuck = Delai::new(Some(100), 50);
    let turns = (0..=TOURS).position(|_| stuck.passe(Some(100)));
    assert_eq!(turns, Some(TOURS as usize));
}

#[test]
fn a_session_ends_with_its_owner_and_goes_to_another_after_a_silence() {
    let mut garde = Garde::new(7, 1000);
    assert_eq!(garde.reveil(), 1000 + REGARD_NS);
    assert!(!garde.regard(999 + REGARD_NS));
    assert!(garde.regard(1000 + REGARD_NS));
    // Regardé : le prochain regard est plus tard.
    assert!(!garde.regard(1001 + REGARD_NS));
    assert_eq!(garde.reveil(), 1000 + 2 * REGARD_NS);
    // Elle est à celui qui l'a ouverte.
    assert!(garde.entendu(7, 5000));
    assert!(!garde.entendu(8, 6000));
    assert!(garde.prenable(7, 6000));
    assert!(!garde.prenable(8, 4999 + SILENCE_NS));
    assert!(
        garde.prenable(8, 5000 + SILENCE_NS),
        "le bruit d'un autre ne la garde pas"
    );
}

#[test]
fn a_kernel_that_keeps_refusing_ends_the_session() {
    let mut garde = Garde::new(7, 0);
    for _ in 1..REFUS {
        assert!(!garde.refus());
    }
    assert!(garde.refus());
    // Un message entre deux refus remet le compte à zéro.
    let mut garde = Garde::new(7, 0);
    for _ in 0..3 * REFUS {
        assert!(!garde.refus());
        garde.entendu(8, 1);
    }
}

/// Un noyau qui retire `most` pages par appel, au plus, et refuse après
/// `calls` appels.
fn unmapped(pages: u64, most: u64, calls: usize) -> (bool, Vec<(u64, u64)>) {
    let mut seen = Vec::new();
    let done = retirer(0x1000_0000, pages, |va, left| {
        seen.push((va, left));
        if seen.len() > calls {
            return Err(());
        }
        Ok(left.min(most))
    });
    (done, seen)
}

#[test]
fn a_projection_is_removed_to_its_last_page() {
    // Le tampon de transfert de 8 Mio : 2048 pages, 512 par appel.
    let (done, seen) = unmapped(2048, 512, 100);
    assert!(done);
    let steps: Vec<_> = (0..4)
        .map(|i| (0x1000_0000 + i * 512 * 4096, 2048 - i * 512))
        .collect();
    assert_eq!(seen, steps);
    assert_eq!(unmapped(3, 512, 100), (true, vec![(0x1000_0000, 3)]));
    assert_eq!(unmapped(0, 512, 100), (true, vec![]));
    // Refus en route, sur-place, ou plus que demandé : pas sûr.
    assert!(!unmapped(2048, 512, 2).0);
    assert_eq!(unmapped(2048, 0, 100), (false, vec![(0x1000_0000, 2048)]));
    assert!(!retirer(0, 4, |_, _| Ok::<_, ()>(5)));
    assert!(!retirer(u64::MAX - 4095, 2, |_, _| Ok::<_, ()>(1)));
}

#[test]
fn a_range_serves_again_only_once_given_back() {
    const MIB: u64 = 1 << 20;
    let plages = Plages::new(MIB, 17 * MIB);
    // Des milliers de séances dans seize Mio.
    for _ in 0..5000 {
        let a = plages.prendre(8 * MIB).unwrap();
        let b = plages.prendre(4 * MIB).unwrap();
        assert!(a + 8 * MIB <= b || b + 4 * MIB <= a);
        plages.rendre(a, 8 * MIB);
        plages.rendre(b, 4 * MIB);
    }
    // Pas rendue, elle ne ressert pas.
    let kept = plages.prendre(8 * MIB).unwrap();
    assert_eq!(plages.prendre(8 * MIB), None);
    // Une plage rendue sert à plus petit, et son reste aussi.
    plages.rendre(kept, 8 * MIB);
    let (a, b) = (
        plages.prendre(3 * MIB).unwrap(),
        plages.prendre(5 * MIB).unwrap(),
    );
    assert!(a + 3 * MIB <= b || b + 5 * MIB <= a);
    // Ses deux morceaux rendus, elle redevient entière ; et toute la réserve
    // se prend, jusqu'à sa dernière page.
    plages.rendre(a, 3 * MIB);
    plages.rendre(b, 5 * MIB);
    assert!(plages.prendre(8 * MIB).is_some());
    let all = Plages::new(MIB, 17 * MIB);
    assert_eq!(all.prendre(16 * MIB), Some(MIB));
    assert_eq!(all.prendre(4096), None);
    all.rendre(MIB, 16 * MIB);
    assert_eq!(all.prendre(16 * MIB), Some(MIB), "à la taille exacte");
    for bad in [0, 4095, u64::MAX, u64::MAX - 4095] {
        assert_eq!(plages.prendre(bad), None);
    }
}

fn at(x: i32) -> Rect {
    Rect::new(x, 0, 10, 10)
}

#[test]
fn an_output_is_free_only_once_its_reader_says_so() {
    let mut remises = Remises::new(2);
    assert!(remises.place());
    let first = remises.remettre(0x101, at(0));
    assert_eq!(
        (first.generation, first.zone, first.neuve),
        (1, at(0), true)
    );
    assert!(remises.place());
    let second = remises.remettre(0x102, at(20));
    assert!(second.neuve);
    assert!(!remises.place(), "les deux sont dehors");
    // Une génération jamais remise ne rend rien.
    assert_eq!(remises.regler(3, Issue::Montree), None);
    assert_eq!(remises.regler(0, Issue::Montree), None);
    // La seconde montrée rend aussi la première, qui ne le sera plus.
    let freed = remises.regler(2, Issue::Montree).unwrap();
    let mut freed: Vec<u32> = freed.into_iter().flatten().collect();
    freed.sort_unstable();
    assert_eq!(freed, [0x101, 0x102]);
    assert_eq!(remises.regler(2, Issue::Montree), None, "dite une fois");
    assert!(remises.place());
    assert!(!remises.remettre(0x101, at(0)).neuve, "déjà offerte");
}

#[test]
fn what_an_image_left_aside_had_changed_is_said_again() {
    let mut remises = Remises::new(2);
    let both = Rect::new(0, 0, 30, 10);
    let one = remises.remettre(1, at(0)).generation;
    remises.regler(one, Issue::Montree).unwrap();
    // Une fenêtre se déplace dans une image laissée ; la suivante ne change
    // qu'une ligne ailleurs : la zone dite couvre les deux.
    let two = remises.remettre(2, at(0)).generation;
    remises.regler(two, Issue::Laissee).unwrap();
    let three = remises.remettre(1, at(20));
    assert_eq!(three.zone, both);
    // Encore dehors, elle n'est pas montrée : la suivante la redit.
    let four = remises.remettre(2, at(40));
    assert_eq!(four.zone, Rect::new(0, 0, 50, 10));
    // La troisième montrée : il manque la quatrième seule.
    remises.regler(three.generation, Issue::Montree).unwrap();
    let five = remises.remettre(1, at(60));
    assert_eq!(five.zone, Rect::new(40, 0, 30, 10));
    // Tout montré : rien d'avant.
    remises.regler(five.generation, Issue::Montree).unwrap();
    assert_eq!(remises.remettre(2, at(0)).zone, at(0));
}
