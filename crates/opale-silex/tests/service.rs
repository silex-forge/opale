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
use opale_silex::cloture::{Bilan, Bonjour, Sessions, tenir};
use opale_silex::delai::{Delai, TOURS};
use opale_silex::garde::{Garde, REFUS, REGARD_NS, REPOS_NS, Raison, SILENCE_NS, Tour, repos};
use opale_silex::projection::{Plages, projeter, retirer};
use opale_silex::remises::{Issue, Refus, Remises};

/// Ce qu'il répond à « bonjour », puis à « au revoir », et ce qu'il a entendu.
struct Pilote(Bonjour, bool, Vec<&'static str>);

impl Sessions for Pilote {
    fn bonjour(&mut self) -> Bonjour {
        self.2.push("bonjour");
        self.0
    }

    fn adieu(&mut self) -> bool {
        self.2.push("adieu");
        self.1
    }
}

const OUVERTE: Bonjour = Bonjour::Ouverte;

#[test]
fn a_session_is_given_back_only_if_the_driver_says_so() {
    let mut pilote = Pilote(OUVERTE, true, vec![]);
    // Quoi que donne la session, y compris un anneau refusé en route.
    assert_eq!(
        tenir(&mut pilote, |_| Err::<(), _>("anneau")),
        Bilan::Rendue(Err("anneau"))
    );
    // Fermée pour de bon : aucune autre n'est ouverte derrière elle.
    assert_eq!(pilote.2, ["bonjour", "adieu"]);
    let mut pilote = Pilote(OUVERTE, false, vec![]);
    assert_eq!(tenir(&mut pilote, |_| 7), Bilan::Incertaine(7));
    // Jamais ouverte : rien n'est joué, rien n'est à rendre.
    for first in [Bonjour::Muette, Bonjour::Refusee(5), Bonjour::Absente] {
        let mut pilote = Pilote(first, true, vec![]);
        let mut played = false;
        assert_eq!(tenir(&mut pilote, |_| played = true), Bilan::Refusee(first));
        assert!(!played);
        assert_eq!(pilote.2, ["bonjour"]);
    }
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

fn alive() -> bool {
    false
}

#[test]
fn a_session_ends_with_its_owner() {
    let mut garde = Garde::new(7, 1000);
    let look = 1000 + REGARD_NS;
    // Avant l'heure, le témoin n'est pas regardé.
    let early = garde.tour(Some(look - 1), || unreachable!());
    assert_eq!(early, Tour::Attendre(look));
    // Vivant : le regard suivant est plus tard.
    assert_eq!(
        garde.tour(Some(look), alive),
        Tour::Attendre(look + REGARD_NS)
    );
    let dead = garde.tour(Some(look + REGARD_NS), || true);
    assert_eq!(dead, Tour::Finir(Raison::Mort));
    // Elle est à celui qui l'a ouverte.
    assert!(garde.entendu(7, Some(5000)));
    assert!(!garde.entendu(8, Some(6000)));
}

/// Vivant mais muet : ses ressources sont reprises, sans qu'un autre ait à
/// demander la place ; le bruit d'un autre ne compte pas.
#[test]
fn a_silent_owner_loses_its_session() {
    let mut garde = Garde::new(7, 0);
    assert!(garde.entendu(7, Some(5000)));
    let end = 5000 + SILENCE_NS;
    let mut now = 5000;
    let last = loop {
        garde.entendu(8, Some(now));
        match garde.tour(Some(now), alive) {
            Tour::Attendre(wake) => {
                assert!(wake > now && wake <= now + REGARD_NS && wake <= end);
                now = wake;
            }
            Tour::Finir(reason) => break reason,
        }
    };
    assert_eq!((last, now), (Raison::Silence, end));
    // Un mot de lui la garde.
    let mut garde = Garde::new(7, 0);
    garde.entendu(7, Some(SILENCE_NS - 1));
    assert!(matches!(
        garde.tour(Some(SILENCE_NS), alive),
        Tour::Attendre(_)
    ));
}

/// Une horloge qui refuse, ou qui dit n'importe quoi, ne donne jamais une
/// attente sans fin.
#[test]
fn a_clock_error_never_stops_the_watch() {
    let mut garde = Garde::new(7, 1000);
    assert_eq!(garde.tour(None, alive), Tour::Finir(Raison::Horloge));
    // Un message reçu sans heure ne repousse rien.
    let mut garde = Garde::new(7, 1000);
    assert!(garde.entendu(7, None));
    let late = garde.tour(Some(1000 + SILENCE_NS), alive);
    assert_eq!(late, Tour::Finir(Raison::Silence));
    // Au bout des nombres.
    let mut garde = Garde::new(7, u64::MAX);
    assert_eq!(garde.tour(Some(5), alive), Tour::Attendre(5 + REGARD_NS));
    for now in [u64::MAX - 1, u64::MAX] {
        let mut garde = Garde::new(7, now);
        assert!(matches!(garde.tour(Some(now), alive), Tour::Finir(_)));
    }
    // Une heure qui recule ne repousse pas le regard.
    let mut garde = Garde::new(7, 100 * REGARD_NS);
    let back = garde.tour(Some(REGARD_NS), alive);
    assert_eq!(back, Tour::Attendre(2 * REGARD_NS));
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
        garde.entendu(8, Some(1));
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
    let first = remises.remettre(0x101, at(0)).unwrap();
    assert_eq!((first.generation, first.zone), (1, at(0)));
    assert!(remises.place());
    // Une sortie ne porte pas deux générations.
    assert_eq!(remises.remettre(0x101, at(0)), None);
    let second = remises.remettre(0x102, at(20)).unwrap();
    assert_eq!(second.generation, 2);
    assert!(!remises.place(), "les deux sont dehors");
    assert_eq!(remises.remettre(0x103, at(0)), None);
    // Une génération jamais remise ne rend rien.
    assert_eq!(remises.regler(3, Issue::Montree), None);
    assert_eq!(remises.regler(0, Issue::Montree), None);
    // La seconde réglée ne rend qu'elle : la première est peut-être lue.
    assert_eq!(remises.regler(2, Issue::Montree), Some(0x102));
    assert_eq!(remises.regler(2, Issue::Montree), None, "dite une fois");
    assert!(remises.place());
    assert_eq!(remises.remettre(0x101, at(0)), None, "encore dehors");
    assert_eq!(remises.regler(1, Issue::Laissee), Some(0x101));
    assert_eq!(remises.remettre(0x101, at(0)).unwrap().generation, 3);
}

#[test]
fn what_an_image_left_aside_had_changed_is_said_again() {
    let mut remises = Remises::new(2);
    let one = remises.remettre(1, at(0)).unwrap().generation;
    remises.regler(one, Issue::Montree).unwrap();
    // Une fenêtre se déplace dans une image laissée ; la suivante ne change
    // qu'une ligne ailleurs : la zone dite couvre les deux.
    let two = remises.remettre(2, at(0)).unwrap().generation;
    remises.regler(two, Issue::Laissee).unwrap();
    let three = remises.remettre(1, at(20)).unwrap();
    assert_eq!(three.zone, Rect::new(0, 0, 30, 10));
    // Encore dehors, elle n'est pas montrée : la suivante la redit.
    let four = remises.remettre(2, at(40)).unwrap();
    assert_eq!(four.zone, Rect::new(0, 0, 50, 10));
    // La troisième montrée : il manque la quatrième seule.
    remises.regler(three.generation, Issue::Montree).unwrap();
    let five = remises.remettre(1, at(60)).unwrap();
    assert_eq!(five.zone, Rect::new(40, 0, 30, 10));
    // La cinquième montrée, avant que la quatrième soit réglée.
    remises.regler(five.generation, Issue::Montree).unwrap();
    let six = remises.remettre(1, at(0)).unwrap();
    assert_eq!(six.zone, at(0));
    // La quatrième dite montrée après une plus récente : l'écran peut porter
    // l'une ou l'autre, ce qui a changé après elle est redit.
    remises.regler(four.generation, Issue::Montree).unwrap();
    remises.regler(six.generation, Issue::Laissee).unwrap();
    let seven = remises.remettre(2, at(100)).unwrap();
    assert_eq!(seven.zone, Rect::new(0, 0, 110, 10));
}

/// Une demande refusée faute de sortie ne change rien ; une demande qui rend
/// une sortie en a toujours une.
#[test]
fn a_busy_request_changes_nothing() {
    let mut remises = Remises::new(2);
    assert_eq!(remises.demander(None), Ok(None));
    remises.remettre(1, at(0)).unwrap();
    remises.remettre(2, at(20)).unwrap();
    let before = remises.clone();
    for _ in 0..3 {
        assert_eq!(remises.demander(None), Err(Refus::Occupee));
        assert_eq!(
            remises.demander(Some((9, Issue::Montree))),
            Err(Refus::Inconnue)
        );
        assert_eq!(remises, before);
    }
    // La première est encore lue : rendre la seconde suffit.
    assert_eq!(remises.demander(Some((2, Issue::Laissee))), Ok(Some(2)));
    assert!(remises.place());
    // La demande refusée, réessayée, passe.
    assert_eq!(remises.demander(None), Ok(None));
}

/// Au repos non plus, aucune attente sans fin.
#[test]
fn a_rest_always_has_an_end() {
    assert_eq!(repos(5), Some(5 + REPOS_NS));
    let last = u64::MAX - REPOS_NS;
    assert_eq!(repos(last - 1), Some(u64::MAX - 1));
    for now in [last, last + 1, u64::MAX] {
        assert_eq!(repos(now), None, "{now}");
    }
}

/// À bout de nombres, plus aucune image n'est remise : la séance finit
/// plutôt que de redonner une génération.
#[test]
fn a_generation_is_never_given_twice() {
    let mut remises = Remises::suite(2, u32::MAX - 1);
    assert_eq!(remises.remettre(1, at(0)).unwrap().generation, u32::MAX);
    assert_eq!(remises.remettre(2, at(20)), None);
    assert_eq!(remises.regler(u32::MAX, Issue::Montree), Some(1));
    assert_eq!(remises.remettre(1, at(20)), None);
}

/// L'ancienne image, dite montrée après la plus récente, n'est pas prise
/// pour elle : ce qu'elle ignore est redit.
#[test]
fn an_older_image_said_shown_last_says_again_what_it_lacks() {
    let mut remises = Remises::new(2);
    let first = remises.remettre(1, at(0)).unwrap().generation;
    let second = remises.remettre(2, at(20)).unwrap().generation;
    assert_eq!(remises.regler(second, Issue::Montree), Some(2));
    assert_eq!(remises.missed(), at(0).intersect(&at(20)));
    assert_eq!(remises.remettre(2, at(60)).unwrap().zone, at(60));
    assert_eq!(remises.regler(first, Issue::Montree), Some(1));
    assert_eq!(
        remises.remettre(1, at(80)).unwrap().zone,
        Rect::new(20, 0, 70, 10)
    );
}

/// « Tout oublier » reprend chaque sortie dehors ; aucune image d'avant ne
/// se règle plus, et les générations ne repartent pas.
#[test]
fn forgetting_takes_every_output_back_and_ends_every_generation() {
    let mut remises = Remises::new(2);
    let old = remises.remettre(7, at(0)).unwrap().generation;
    remises.remettre(8, at(20)).unwrap();
    let (taken, next) = remises.vider();
    assert_eq!(taken.iter().flatten().collect::<Vec<_>>(), [&7, &8]);
    assert_eq!(next, Some(3));
    assert_eq!(
        remises.demander(Some((old, Issue::Montree))),
        Err(Refus::Inconnue)
    );
    assert_eq!(remises.demander(None), Ok(None));
    assert!(remises.missed().is_empty());
    let first = remises.remettre(7, at(40)).unwrap();
    assert_eq!((Some(first.generation), first.zone), (next, at(40)));
    // Rien dehors : rien à reprendre.
    let mut remises = Remises::new(2);
    assert_eq!(
        remises.vider(),
        ([None; opale_vulkan::MAX_OUTPUTS], Some(1))
    );
    // À bout de générations, aucune n'est annoncée.
    let mut remises = Remises::suite(2, u32::MAX);
    assert_eq!(remises.vider(), ([None; opale_vulkan::MAX_OUTPUTS], None));
}

/// Une projection refusée en route rend sa plage, si ce qui était projeté
/// est retiré.
#[test]
fn a_refused_projection_gives_its_range_back() {
    const BASE: u64 = 1 << 30;
    let plages = Plages::new(BASE, BASE + 5 * 4096);
    // Quatre pages et leur garde : toute la réserve. Refusée au deuxième
    // appel, mille fois.
    for _ in 0..1000 {
        let (mut mapped, mut removed) = (Vec::new(), Vec::new());
        let refused = projeter(
            &plages,
            4,
            2,
            |va, first, count| {
                mapped.push((va, first, count));
                if first == 0 { Ok(()) } else { Err(()) }
            },
            |va, left| {
                removed.push((va, left));
                Ok(left)
            },
        );
        assert_eq!(refused, None);
        assert_eq!(mapped, [(BASE, 0, 2), (BASE + 2 * 4096, 2, 2)]);
        // L'appel refusé, lui, n'a rien laissé.
        assert_eq!(removed, [(BASE, 2)]);
    }
    // Refusée au premier : rien à retirer.
    let first = projeter(&plages, 4, 4, |_, _, _| Err(()), |_, _| unreachable!());
    assert_eq!(first, None);
    // Acceptée : par morceaux, jusqu'au bout.
    let mut calls = Vec::new();
    let done = projeter(
        &plages,
        4,
        3,
        |_, first, count| {
            calls.push((first, count));
            Ok::<_, ()>(())
        },
        |_, _| unreachable!(),
    );
    assert_eq!((done, calls), (Some(BASE), vec![(0, 3), (3, 1)]));
    assert_eq!(plages.prendre(4096), None, "la garde est prise aussi");
    // Retrait refusé : la plage ne ressert pas.
    let plages = Plages::new(BASE, BASE + 5 * 4096);
    let step = |_, first, _| if first == 0 { Ok(()) } else { Err(()) };
    assert_eq!(projeter(&plages, 4, 2, step, |_, _| Err(())), None);
    assert_eq!(plages.prendre(5 * 4096), None);
    for (pages, most) in [(0, 2), (4, 0), (u64::MAX, 2), (1 << 60, 2)] {
        let plages = Plages::new(BASE, BASE + (1 << 20));
        let never = |_, _, _| -> Result<(), ()> { unreachable!() };
        assert_eq!(projeter(&plages, pages, most, never, |_, _| Ok(0)), None);
    }
}
