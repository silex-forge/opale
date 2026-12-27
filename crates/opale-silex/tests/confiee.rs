//! La scène confiée par le détenteur de l'écran : ce qu'elle rend, ce
//! qu'elle refuse sans effet, et ce qu'elle oublie.
// Code de test : il peut paniquer, indexer et calculer sans garde.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation
)]

use std::cell::Cell;

use opale_rendu::{Carte, CarteError, FausseCarte, RenduError, Tirage};
use opale_scene::{Rect, SurfaceId};
use opale_silex::confiee::{BAND_PIXELS, Budget, Confiee, Echec, Lecture, SYSTEM};
use opale_silex::image::{
    Demande, LABEL, MAX_TRANSFER, MOTIF_BUDGET, MOTIF_COUCHE, MOTIF_FORME, MOTIF_MONTREE,
    MOTIF_NUMERO, MOTIF_PARTAGE, MOTIF_PLACES, MOTIF_PROTEGEE, MOTIF_TAILLE, MOTIF_TRANSFERT,
    OP_DAMAGE, OP_FORGET, OP_KEEP, OP_SCENE, OP_SHARE, OP_SURFACE, OP_TRANSFER, OP_UNSHARE,
    OP_UPDATE, OP_WIPE, PROTEGEE, abime, demande, zone,
};

const W: u32 = 64;
const H: u32 = 48;
/// Une surface au plus, comme `Budget::of` pour un petit écran.
const MOST: u64 = 8 << 20;
const BACK: u32 = 0xFF10_2030;
const BLACK: u32 = 0xFF00_0000;

/// Une mémoire de transfert.
struct Memoire {
    bytes: Vec<u8>,
    reads: Cell<usize>,
}

impl Memoire {
    fn of(words: &[u32]) -> Self {
        Self {
            bytes: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
            reads: Cell::new(0),
        }
    }
}

impl Lecture for Memoire {
    fn bytes(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> Option<()> {
        self.reads.set(self.reads.get() + 1);
        let start = offset as usize;
        out.copy_from_slice(self.bytes.get(start..start + out.len())?);
        Some(())
    }
}

/// Une couche : numéro, propriétaire, rectangle, contenu.
fn couche(number: u32, owner: u32, (x, y, w, h): (i32, i32, u32, u32), surface: u32) -> [u32; 10] {
    let (x, y) = (x.cast_unsigned(), y.cast_unsigned());
    [number, owner, x, y, w, h, 1, surface, 255, 0]
}

fn aplat(number: u32, owner: u32, (x, y, w, h): (i32, i32, u32, u32), colour: u32) -> [u32; 10] {
    let (x, y) = (x.cast_unsigned(), y.cast_unsigned());
    [number, owner, x, y, w, h, 0, colour, 255, 0]
}

fn pose(confiee: &mut Confiee, layers: &[[u32; 10]]) -> Result<(), Echec> {
    let source = Memoire::of(&layers.concat());
    confiee.replace(Some(&source), (layers.len() as u32, 0), (BACK, 0))
}

/// Remplit toute une surface de cette couleur.
fn peint(
    confiee: &mut Confiee,
    carte: &mut impl Carte,
    number: u32,
    (w, h): (u32, u32),
    colour: u32,
) -> Result<(), Echec> {
    let source = Memoire::of(&vec![colour; (w * h) as usize]);
    let zone = Rect::new(0, 0, w, h);
    confiee.update(carte, Some(&source), (number, zone), (0, w * 4), || true)
}

fn started() -> (Confiee, FausseCarte) {
    (Confiee::new(W, H, MOST), FausseCarte::new(W, H).unwrap())
}

const RIEN: Option<&Memoire> = None;
const AUCUNE: Rect = Rect::new(0, 0, 0, 0);

const fn refus<T>(motif: u64) -> Result<T, Echec> {
    Err(Echec::Refus(motif, 0))
}

#[test]
fn every_request_is_read_exactly() {
    let read = |words, handles| demande(LABEL, words, handles).unwrap();
    let pair = |a: u64, b: u64| a | b << 32;
    assert_eq!(
        read([OP_TRANSFER, 8192, 0, 0], 1),
        Ok(Demande::Transfer(8192))
    );
    assert_eq!(read([OP_TRANSFER, 0, 0, 0], 0), Ok(Demande::Rendre));
    assert_eq!(
        read([OP_SURFACE, pair(7, 3), pair(20, 10), 0], 0),
        Ok(Demande::Surface {
            number: 7,
            owner: 3,
            size: (20, 10),
            protegee: false
        })
    );
    assert!(matches!(
        read([OP_SURFACE, pair(7, 3), pair(20, 10), PROTEGEE], 0),
        Ok(Demande::Surface { protegee: true, .. })
    ));
    assert_eq!(read([OP_SHARE, 7, 0, 0], 0), Ok(Demande::Partager(7)));
    assert_eq!(read([OP_UNSHARE, 7, 0, 0], 0), Ok(Demande::Departager(7)));
    assert_eq!(
        read([OP_UPDATE, pair(7, 80), 5, 4096], 0),
        Ok(Demande::Update {
            number: 7,
            stride: 80,
            zone: 5,
            offset: 4096
        })
    );
    assert_eq!(read([OP_FORGET, 7, 0, 0], 0), Ok(Demande::Forget(7)));
    assert_eq!(
        read([OP_SCENE, pair(2, 9), u64::from(BACK), 16], 0),
        Ok(Demande::Scene {
            count: 2,
            band: 9,
            background: BACK,
            offset: 16
        })
    );
    assert_eq!(read([OP_WIPE, 0, 0, 0], 0), Ok(Demande::Wipe));
    for (words, handles) in [
        ([OP_TRANSFER, 8192, 0, 0], 0),
        ([OP_TRANSFER, 8192, 0, 0], 2),
        ([OP_TRANSFER, 8192, 1, 0], 1),
        ([OP_TRANSFER, 0, 0, 0], 1),
        ([OP_TRANSFER, 4095, 0, 0], 1),
        ([OP_TRANSFER, MAX_TRANSFER + 4096, 0, 0], 1),
        ([OP_SURFACE, pair(0, 3), pair(20, 10), 0], 0),
        ([OP_SURFACE, pair(7, 3), pair(0, 10), 0], 0),
        ([OP_SURFACE, pair(7, 3), pair(20, 4097), 0], 0),
        ([OP_SURFACE, pair(7, 3), pair(20, 10), 2], 0),
        ([OP_SHARE, 0, 0, 0], 0),
        ([OP_SHARE, 1 << 32 | 7, 0, 0], 0),
        ([OP_SHARE, 7, 1, 0], 0),
        ([OP_SHARE, 7, 0, 0], 1),
        ([OP_UNSHARE, 0, 0, 0], 0),
        ([OP_UNSHARE, 1 << 32 | 7, 0, 0], 0),
        ([OP_UNSHARE, 7, 0, 1], 0),
        ([OP_UNSHARE, 7, 0, 0], 1),
        ([OP_SURFACE, pair(7, 3), pair(20, 10), 0], 1),
        ([OP_UPDATE, pair(7, 81), 5, 4096], 0),
        ([OP_UPDATE, pair(0, 80), 5, 4096], 0),
        ([OP_FORGET, 0, 0, 0], 0),
        ([OP_FORGET, 1 << 32 | 7, 0, 0], 0),
        ([OP_FORGET, 7, 1, 0], 0),
        ([OP_SCENE, 2, 1 << 32, 16], 0),
        ([OP_WIPE, 0, 0, 1], 0),
        ([OP_WIPE, 0, 0, 0], 1),
    ] {
        assert_eq!(read(words, handles), Err(MOTIF_FORME), "{words:?}");
    }
    assert_eq!(demande(LABEL ^ 1, [OP_WIPE, 0, 0, 0], 0), None);
    assert_eq!(demande(LABEL, [OP_KEEP, 0, 0, 0], 0), None);
    assert_eq!(demande(LABEL, [OP_DAMAGE, 7, 5, 0], 0), None);
    let zone = zone(Rect::new(1, 2, 3, 4)).unwrap();
    assert_eq!(
        abime(LABEL, [OP_DAMAGE, pair(7, 1), zone, 0], 0),
        Some(Ok((7, 1, Rect::new(1, 2, 3, 4))))
    );
    for (words, handles) in [
        ([OP_DAMAGE, pair(0, 1), zone, 0], 0),
        ([OP_DAMAGE, pair(7, 1), zone, 1], 0),
        ([OP_DAMAGE, pair(7, 1), zone, 0], 1),
    ] {
        assert_eq!(abime(LABEL, words, handles), Some(Err(MOTIF_FORME)));
    }
    assert_eq!(abime(LABEL ^ 1, [OP_DAMAGE, 7, zone, 0], 0), None);
    assert_eq!(abime(LABEL, [OP_SHARE, 7, 0, 0], 0), None);
}

#[test]
fn a_surface_is_transparent_until_written_then_only_its_zone_changes() {
    let (mut confiee, mut carte) = started();
    confiee.create(&mut carte, (1, 9), (8, 8), false).unwrap();
    pose(&mut confiee, &[couche(1, 9, (4, 4, 8, 8), 1)]).unwrap();
    let whole = Rect::new(0, 0, W, H);
    assert_eq!(confiee.draw(&mut carte, AUCUNE), Ok(Some(whole)));
    assert!(carte.pixels().iter().all(|p| *p == BACK));
    // Une zone, d'un transfert plus large qu'elle.
    let mut words = vec![0xFFFF_0000_u32; 2 + 5 * 2];
    for row in 0..2 {
        for col in 0..3 {
            words[2 + row * 5 + col] = 0xFF00_FF00;
        }
    }
    let source = Memoire::of(&words);
    let zone = Rect::new(2, 3, 3, 2);
    confiee
        .update(&mut carte, Some(&source), (1, zone), (8, 20), || true)
        .unwrap();
    let seen = Rect::new(6, 7, 3, 2);
    assert_eq!(confiee.draw(&mut carte, AUCUNE), Ok(Some(seen)));
    for (at, pixel) in (0..).zip(carte.pixels()) {
        let at = Rect::new(at % W.cast_signed(), at / W.cast_signed(), 1, 1);
        let wanted = if seen.contains(&at) {
            0xFF00_FF00
        } else {
            BACK
        };
        assert_eq!(*pixel, wanted, "{at:?}");
    }
    // Rien de neuf : rien à rendre.
    assert_eq!(confiee.draw(&mut carte, AUCUNE), Ok(None));
    // Une image laissée : sa zone est refaite.
    assert_eq!(confiee.draw(&mut carte, seen), Ok(Some(seen)));
}

/// Largeur, hauteur, pas et décalage viennent du bureau : chaque pixel arrive
/// à sa place, ceux d'entre les lignes jamais, et un mot de moins est refusé.
#[test]
fn every_width_stride_and_offset_lands_exactly() {
    for (w, h) in [(1, 1), (1, 5), (2, 3), (3, 4), (7, 2), (8, 8), (13, 3)] {
        for pad in [0, 1, 2, 5] {
            for lead in [0, 1, 3] {
                let context = format!("{w}x{h}, pas +{pad}, décalage {lead}");
                let (mut confiee, mut carte) = started();
                confiee.create(&mut carte, (1, 9), (16, 16), false).unwrap();
                pose(&mut confiee, &[couche(1, 9, (0, 0, 16, 16), 1)]).unwrap();
                let stride = w + pad;
                let last = lead + stride * (h - 1) + w;
                let words: Vec<u32> = (0..last).map(|i| 0xFFA5_0000 | i).collect();
                let zone = Rect::new(2, 3, w, h);
                let at = (u64::from(lead) * 4, stride * 4);
                let short = Memoire::of(&words[1..]);
                assert_eq!(
                    confiee.update(&mut carte, Some(&short), (1, zone), at, || true),
                    refus(MOTIF_TRANSFERT),
                    "{context}"
                );
                assert_eq!(short.reads.get(), 0, "{context}");
                confiee
                    .update(
                        &mut carte,
                        Some(&Memoire::of(&words)),
                        (1, zone),
                        at,
                        || true,
                    )
                    .unwrap();
                confiee.draw(&mut carte, AUCUNE).unwrap();
                for (rank, pixel) in (0..).zip(carte.pixels()) {
                    let (x, y) = (rank % W, rank / W);
                    let wanted = if (2..2 + w).contains(&x) && (3..3 + h).contains(&y) {
                        words[(lead + stride * (y - 3) + x - 2) as usize]
                    } else {
                        BACK
                    };
                    assert_eq!(*pixel, wanted, "{context} : {x}, {y}");
                }
            }
        }
    }
}

/// Une zone plus grande que ce qui se copie d'un coup arrive entière.
#[test]
fn a_zone_larger_than_a_band_arrives_whole() {
    let (w, h) = (1024, 700);
    assert!(w * h > 2 * BAND_PIXELS);
    let mut carte = FausseCarte::new(w, h).unwrap();
    let mut confiee = Confiee::new(w, h, MOST);
    confiee.create(&mut carte, (1, 9), (w, h), false).unwrap();
    let words: Vec<u32> = (0..w * h).map(|i| 0xFF00_0000 | i).collect();
    let source = Memoire::of(&words);
    let zone = Rect::new(0, 0, w, h);
    confiee
        .update(&mut carte, Some(&source), (1, zone), (0, w * 4), || true)
        .unwrap();
    pose(&mut confiee, &[couche(1, 9, (0, 0, w, h), 1)]).unwrap();
    confiee.draw(&mut carte, AUCUNE).unwrap();
    assert_eq!(carte.pixels(), words);
}

#[test]
fn a_surface_request_out_of_bounds_changes_nothing() {
    let (mut confiee, mut carte) = started();
    confiee.create(&mut carte, (1, 9), (8, 8), false).unwrap();
    assert_eq!(
        confiee.create(&mut carte, (1, 9), (8, 8), false),
        refus(MOTIF_NUMERO)
    );
    assert_eq!(
        confiee.create(&mut carte, (2, 9), (4096, 32768), false),
        refus(MOTIF_TAILLE)
    );
    let source = Memoire::of(&[0xFFFF_FFFF; 64]);
    let whole = Rect::new(0, 0, 8, 8);
    let mut update = |name, at| confiee.update(&mut carte, Some(&source), name, at, || true);
    for (name, at, motif) in [
        ((2, whole), (0, 32), MOTIF_NUMERO),
        ((1, AUCUNE), (0, 32), MOTIF_TAILLE),
        ((1, Rect::new(1, 0, 8, 8)), (0, 32), MOTIF_TAILLE),
        ((1, Rect::new(-1, 0, 8, 8)), (0, 32), MOTIF_TAILLE),
        ((1, whole), (0, 28), MOTIF_FORME),
        ((1, Rect::new(0, 0, 3, 2)), (0, 14), MOTIF_FORME),
        ((1, whole), (4, 32), MOTIF_TRANSFERT),
        ((1, whole), (0, 36), MOTIF_TRANSFERT),
        ((1, Rect::new(0, 0, 1, 1)), (2, 32), MOTIF_TRANSFERT),
        ((1, whole), (u64::MAX - 3, 32), MOTIF_TRANSFERT),
        ((1, whole), (0, u32::MAX - 3), MOTIF_TRANSFERT),
    ] {
        assert_eq!(update(name, at), refus(motif), "{name:?} {at:?}");
    }
    assert_eq!(source.reads.get(), 0, "lue avant d'être jugée");
    assert_eq!(
        confiee.update(&mut carte, RIEN, (1, whole), (0, 32), || true),
        refus(MOTIF_TRANSFERT)
    );
    // La dernière ligne n'a pas besoin de son pas entier.
    let source = Memoire::of(&[0xFFFF_FFFF; 7 * 9 + 8]);
    assert_eq!(
        confiee.update(&mut carte, Some(&source), (1, whole), (0, 36), || true),
        Ok(())
    );
}

#[test]
fn places_and_budget_run_out_without_ending_the_session() {
    let (mut confiee, mut carte) = started();
    for number in 1..=56 {
        confiee
            .create(&mut carte, (number, number), (1, 1), false)
            .unwrap();
    }
    assert_eq!(
        confiee.create(&mut carte, (57, 57), (1, 1), false),
        refus(MOTIF_PLACES)
    );
    for number in 60..68 {
        confiee
            .create(&mut carte, (number, 0), (1, 1), false)
            .unwrap();
    }
    assert_eq!(
        confiee.create(&mut carte, (68, 0), (1, 1), false),
        refus(MOTIF_PLACES)
    );
    // Un numéro oublié ressert, sous un autre propriétaire.
    confiee.forget(&mut carte, 3).unwrap();
    assert_eq!(confiee.forget(&mut carte, 3), refus(MOTIF_NUMERO));
    confiee.create(&mut carte, (3, 57), (1, 1), false).unwrap();

    let screen = u64::from(W * H * 4);
    let mut carte = FausseCarte::with_budget(W, H, screen + 1000).unwrap();
    let mut confiee = Confiee::new(W, H, MOST);
    // Un huitième n'est qu'au système.
    assert_eq!(
        confiee.create(&mut carte, (1, 9), (15, 15), false),
        refus(MOTIF_BUDGET)
    );
    // Refusé, le numéro n'est pas pris.
    confiee.create(&mut carte, (1, 9), (14, 15), false).unwrap();
}

#[test]
fn a_surface_on_screen_is_not_forgotten() {
    let (mut confiee, mut carte) = started();
    confiee.create(&mut carte, (1, 9), (8, 8), false).unwrap();
    pose(&mut confiee, &[couche(1, 9, (0, 0, 8, 8), 1)]).unwrap();
    assert_eq!(confiee.forget(&mut carte, 1), refus(MOTIF_MONTREE));
    pose(&mut confiee, &[]).unwrap();
    confiee.forget(&mut carte, 1).unwrap();
}

/// Une scène refusée ne change rien, et ses numéros restent libres.
#[test]
fn a_refused_scene_says_which_layer_and_changes_nothing() {
    let (mut confiee, mut carte) = started();
    confiee.create(&mut carte, (1, 9), (8, 8), false).unwrap();
    confiee.create(&mut carte, (2, 0), (8, 8), false).unwrap();
    let at = (0, 0, 8, 8);
    let good = couche(1, 9, at, 1);
    pose(&mut confiee, &[good]).unwrap();
    confiee.draw(&mut carte, AUCUNE).unwrap();
    let before = confiee.scene().layers().to_vec();
    let with = |rank: usize, value: u32| {
        let mut layer = couche(5, 9, at, 1);
        layer[rank] = value;
        layer
    };
    let system = couche(6, 0, at, 2);
    for (bad, why) in [
        (with(0, 0), "numéro nul"),
        (with(0, 1), "numéro répété"),
        (with(1, 8), "surface d'un autre"),
        (with(1, 0), "surface d'application au système"),
        (with(7, 2), "surface du système à une application"),
        (with(7, 3), "surface inconnue"),
        (with(4, 7), "largeur autre que la surface"),
        (with(5, 9), "hauteur autre que la surface"),
        (with(6, 2), "contenu inconnu"),
        (with(8, 255 | 2 << 8), "verre inconnu"),
        (with(8, 255 | 1 << 16), "octet de trop"),
        (with(9, 120 | 17 << 8), "portée inconnue"),
        (with(9, 64 << 8), "force nulle"),
        (with(9, 120 | 64 << 8 | 1 << 24), "octet de trop"),
        (aplat(5, 9, at, 0x10FF_0000), "aplat non prémultiplié"),
        (aplat(5, 9, (0, 0, 0, 8), BLACK), "largeur nulle"),
        (aplat(5, 9, (0, 0, 8, 4097), BLACK), "hauteur démesurée"),
        (aplat(5, 0, at, 0x8000_0000), "système translucide"),
    ] {
        let refused = pose(&mut confiee, &[good, bad]);
        assert_eq!(refused, Err(Echec::Refus(MOTIF_COUCHE, 1)), "{why}");
    }
    let mut dim = system;
    dim[8] = 254;
    assert_eq!(
        pose(&mut confiee, &[dim]),
        Err(Echec::Refus(MOTIF_COUCHE, 0))
    );
    assert_eq!(
        pose(&mut confiee, &[system, good]),
        Err(Echec::Refus(MOTIF_COUCHE, 1)),
        "application devant le système"
    );
    let (first, second) = (aplat(5, 7, at, BLACK), aplat(5, 8, at, BLACK));
    assert_eq!(
        pose(&mut confiee, &[first, second]),
        Err(Echec::Refus(MOTIF_COUCHE, 1)),
        "numéro neuf répété par un autre"
    );
    // Un numéro connu ne change pas de propriétaire.
    assert_eq!(
        pose(&mut confiee, &[aplat(1, 8, at, BLACK)]),
        Err(Echec::Refus(MOTIF_COUCHE, 0))
    );
    let source = Memoire::of(&good);
    for (count, offset, background, band, motif) in [
        (1, 4, BACK, 0, MOTIF_TRANSFERT),
        (2, 0, BACK, 0, MOTIF_TRANSFERT),
        (65, 0, BACK, 0, MOTIF_FORME),
        (u32::MAX, 0, BACK, 0, MOTIF_FORME),
        (1, 0, 0x7F00_0000, 0, MOTIF_FORME),
        (1, 0, BACK, H + 1, MOTIF_FORME),
    ] {
        let refused = confiee.replace(Some(&source), (count, offset), (background, band));
        assert_eq!(refused, refus(motif));
    }
    // Assez d'octets, mais pas à un décalage de mot.
    let mut longer = good.to_vec();
    longer.push(0);
    assert_eq!(
        confiee.replace(Some(&Memoire::of(&longer)), (1, 2), (BACK, 0)),
        refus(MOTIF_TRANSFERT)
    );
    assert_eq!(confiee.scene().layers(), before);
    assert_eq!(confiee.draw(&mut carte, AUCUNE), Ok(None));
}

#[test]
fn a_refused_scene_costs_no_layer_for_good() {
    let (mut confiee, _) = started();
    let at = (0, 0, 8, 8);
    let full: Vec<[u32; 10]> = (1..=56).map(|n| aplat(n, n, at, BLACK)).collect();
    pose(&mut confiee, &full).unwrap();
    for round in 0..4 {
        // Toutes neuves, la dernière fausse : puis toutes neuves et bonnes.
        let base = 100 * (round + 1);
        let mut next: Vec<[u32; 10]> = (0..56).map(|n| aplat(base + n, 3, at, BLACK)).collect();
        next[55][7] = 0x10FF_0000;
        assert_eq!(
            pose(&mut confiee, &next),
            Err(Echec::Refus(MOTIF_COUCHE, 55))
        );
        next[55][7] = BLACK;
        pose(&mut confiee, &next).unwrap();
    }
    let mut more = full.clone();
    more.push(aplat(57, 57, at, BLACK));
    assert_eq!(pose(&mut confiee, &more), refus(MOTIF_FORME));
}

/// Une couche dite pendant qu'on la juge : elle est lue une fois.
#[test]
fn the_scene_is_copied_once_before_it_is_judged() {
    let (mut confiee, _) = started();
    let layers = [
        aplat(1, 9, (0, 0, 8, 8), BLACK),
        aplat(2, 9, (0, 0, 8, 8), BLACK),
    ];
    let source = Memoire::of(&layers.concat());
    confiee.replace(Some(&source), (2, 0), (BACK, 0)).unwrap();
    assert_eq!(source.reads.get(), 1);
}

/// « Tout oublier » : ni l'écran, ni une surface reprise sous le même
/// numéro ne redonne un pixel d'avant ; les vieux numéros ne servent plus.
#[test]
fn nothing_confided_survives_a_wipe() {
    const MARK: u32 = 0xFFAB_CDEF;
    let (mut confiee, mut carte) = started();
    let size = (8, 8);
    for round in 0..3 {
        confiee.create(&mut carte, (1, 9), size, false).unwrap();
        pose(&mut confiee, &[couche(1, 9, (0, 0, 8, 8), 1)]).unwrap();
        confiee.draw(&mut carte, AUCUNE).unwrap();
        assert!(!carte.pixels().contains(&MARK), "tour {round}");
        peint(&mut confiee, &mut carte, 1, size, MARK).unwrap();
        confiee.draw(&mut carte, AUCUNE).unwrap();
        assert!(carte.pixels().contains(&MARK));
        let held = carte.used();
        confiee.wipe(&mut carte).unwrap();
        assert!(!carte.pixels().contains(&MARK));
        assert!(carte.used() < held);
        assert!(confiee.scene().layers().is_empty());
        assert_eq!(
            pose(&mut confiee, &[couche(1, 9, (0, 0, 8, 8), 1)]),
            Err(Echec::Refus(MOTIF_COUCHE, 0))
        );
        assert_eq!(
            peint(&mut confiee, &mut carte, 1, size, MARK),
            refus(MOTIF_NUMERO)
        );
        // Redit, il refait tout, et l'image suivante est l'écran entier.
        confiee.wipe(&mut carte).unwrap();
        let whole = Rect::new(0, 0, W, H);
        assert_eq!(confiee.draw(&mut carte, AUCUNE), Ok(Some(whole)));
        assert!(carte.pixels().iter().all(|p| *p == BLACK));
    }
}

/// Une carte qui refuse tout ce qui n'est pas une création.
struct Rompue(FausseCarte);

impl Carte for Rompue {
    fn size(&self) -> (u32, u32) {
        self.0.size()
    }
    fn upload(&mut self, _: SurfaceId, _: u32, _: u32, _: &[u32]) -> Result<(), CarteError> {
        Err(CarteError::Device)
    }
    fn blank(&mut self, id: SurfaceId, w: u32, h: u32) -> Result<(), CarteError> {
        if w == 1 {
            return Err(CarteError::Device);
        }
        self.0.blank(id, w, h)
    }
    fn wipe(&mut self) -> Result<(), CarteError> {
        Err(CarteError::Device)
    }
    fn update(&mut self, _: SurfaceId, _: Rect, _: &[u32]) -> Result<(), CarteError> {
        Err(CarteError::Device)
    }
    fn forget(&mut self, id: SurfaceId) {
        self.0.forget(id);
    }
    fn surface(&self, id: SurfaceId) -> Option<(u32, u32)> {
        self.0.surface(id)
    }
    fn begin(&mut self, _: Rect, _: u32) -> Result<(), CarteError> {
        Err(CarteError::Device)
    }
    fn draw(&mut self, _: &Tirage) -> Result<(), CarteError> {
        Err(CarteError::Device)
    }
    fn end(&mut self) -> Result<(), CarteError> {
        Err(CarteError::Device)
    }
    fn present(&mut self) -> Result<(), CarteError> {
        Err(CarteError::Device)
    }
    fn abandon(&mut self) {}
}

#[test]
fn a_card_that_fails_ends_the_session() {
    let mut confiee = Confiee::new(W, H, MOST);
    let mut carte = Rompue(FausseCarte::new(W, H).unwrap());
    assert_eq!(
        confiee.create(&mut carte, (1, 9), (1, 1), false),
        Err(Echec::Carte)
    );
    confiee.create(&mut carte, (1, 9), (8, 8), false).unwrap();
    assert_eq!(
        peint(&mut confiee, &mut carte, 1, (8, 8), BLACK),
        Err(Echec::Carte)
    );
    assert_eq!(confiee.wipe(&mut carte), Err(Echec::Carte));
    assert!(matches!(
        confiee.draw(&mut carte, AUCUNE),
        Err(RenduError::Carte(CarteError::Device))
    ));
}

/// Des scènes tirées au hasard, l'une après l'autre : l'écran est toujours
/// celui d'une carte neuve à qui on ne donne que la dernière.
#[test]
fn any_suite_of_scenes_ends_on_the_screen_of_the_last_one() {
    let rounds = if cfg!(miri) { 3 } else { 150 };
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut roll = move |below: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 33) as u32 % below
    };
    let (mut confiee, mut carte) = started();
    let sizes = [(20, 16), (30, 9), (64, 48), (12, 12)];
    let mut colours = [0_u32; 4];
    for (number, size) in (1..).zip(sizes) {
        let owner = if number == 4 { 0 } else { number };
        confiee
            .create(&mut carte, (number, owner), size, false)
            .unwrap();
    }
    for round in 0..rounds {
        if roll(2) == 0 {
            let which = roll(4) as usize;
            let alpha = if which == 3 { 255 } else { 128 + roll(128) };
            colours[which] = alpha << 24 | roll(128) << 8 | roll(128);
            let number = which as u32 + 1;
            peint(
                &mut confiee,
                &mut carte,
                number,
                sizes[which],
                colours[which],
            )
            .unwrap();
        }
        let mut layers = Vec::new();
        let mut order = [0_u32, 1, 2, 4, 5];
        for i in (1..order.len()).rev() {
            order.swap(i, roll(i as u32 + 1) as usize);
        }
        for which in order.into_iter().take(roll(6) as usize) {
            let at = |span: u32, edge: i32| roll_at(span, edge);
            let (x, y) = (at(roll(90), 20), at(roll(70), 15));
            let mut layer = if let Some((w, h)) = sizes.get(which as usize) {
                couche(which + 1, which + 1, (x, y, *w, *h), which + 1)
            } else {
                aplat(which + 1, which + 1, (x, y, 25, 14), 0x8000_4000)
            };
            layer[8] = (100 + roll(156)) | u32::from(roll(3) == 0) << 8;
            if roll(2) == 0 {
                layer[9] = (1 + roll(200)) | [16, 32, 64][roll(3) as usize] << 8 | roll(9) << 16;
            }
            layers.push(layer);
        }
        if roll(2) == 0 {
            let (x, y) = (roll_at(roll(60), 5), roll_at(roll(40), 5));
            layers.push(couche(4, 0, (x, y, 12, 12), 4));
        }
        let look = (BACK, if roll(8) == 0 { 6 } else { 0 });
        let source = Memoire::of(&layers.concat());
        confiee
            .replace(Some(&source), (layers.len() as u32, 0), look)
            .unwrap();
        confiee.draw(&mut carte, AUCUNE).unwrap();

        let (mut fresh, mut other) = started();
        for (number, size) in (1..).zip(sizes) {
            let owner = if number == 4 { 0 } else { number };
            fresh
                .create(&mut other, (number, owner), size, false)
                .unwrap();
            let colour = colours[number as usize - 1];
            peint(&mut fresh, &mut other, number, size, colour).unwrap();
        }
        fresh
            .replace(Some(&source), (layers.len() as u32, 0), look)
            .unwrap();
        fresh.draw(&mut other, AUCUNE).unwrap();
        assert!(carte.pixels() == other.pixels(), "tour {round}");
    }
}

fn roll_at(value: u32, before: i32) -> i32 {
    value.cast_signed() - before
}

/// Le budget suit l'écran, borné des deux côtés, et couvre ce que la carte
/// ouvre pour elle.
#[test]
fn the_budget_follows_the_screen() {
    const MIB: u64 = 1 << 20;
    for ((w, h), surfaces) in [
        ((1280, 800), 64 * MIB),
        ((1920, 1080), 64 * MIB),
        ((2560, 1600), 8 * 2560 * 1600 * 4),
        ((3840, 2160), 253 * MIB + 128 * 1024),
        ((4096, 4096), 256 * MIB),
        ((1, 1), 64 * MIB),
    ] {
        let screen = u64::from(w) * u64::from(h) * 4;
        let budget = Budget::of(w, h, 2);
        assert_eq!(budget.surfaces, surfaces, "{w}x{h}");
        let staging = budget.staging as u64;
        // Au plus : exact, sans l'arrondi de l'échange.
        assert_eq!(budget.surface, screen.max(8 * MIB));
        assert_eq!(staging, budget.surface.next_multiple_of(4096));
        assert!(budget.surfaces >= staging, "une surface au moins");
        // L'écran, son relais, l'échange et deux sorties y tiennent.
        assert!(budget.work > 4 * screen + staging);
    }
}

/// La mémoire partagée de cette surface, telle que son client la peint.
fn memoire(carte: &mut FausseCarte, resource: u32) -> &mut [u32] {
    carte.lent(resource).unwrap()
}

#[test]
fn a_shared_surface_shows_what_its_client_painted_once_said() {
    let (mut confiee, mut carte) = started();
    confiee.create(&mut carte, (1, 9), (8, 8), false).unwrap();
    let place = confiee.share(&mut carte, 1).unwrap();
    pose(&mut confiee, &[couche(1, 9, (0, 0, 8, 8), 1)]).unwrap();
    assert!(confiee.draw(&mut carte, AUCUNE).unwrap().is_some());
    memoire(&mut carte, place.resource).fill(0xFFAA_0001);
    // Peint, mais pas dit : rien de neuf.
    assert_eq!(confiee.draw(&mut carte, AUCUNE), Ok(None));
    let zone = Rect::new(2, 1, 3, 2);
    confiee.repeint(1, 0, zone).unwrap();
    assert_eq!(confiee.draw(&mut carte, AUCUNE), Ok(Some(zone)));
    let painted = carte.pixels().iter().filter(|p| **p == 0xFFAA_0001);
    assert_eq!(painted.count(), 6);
    // Dit une fois, pris une fois.
    assert_eq!(confiee.draw(&mut carte, AUCUNE), Ok(None));
}

#[test]
fn a_zone_of_a_hidden_surface_is_taken_all_the_same() {
    let (mut confiee, mut carte) = started();
    confiee.create(&mut carte, (1, 9), (8, 8), false).unwrap();
    let place = confiee.share(&mut carte, 1).unwrap();
    confiee.draw(&mut carte, AUCUNE).unwrap();
    memoire(&mut carte, place.resource).fill(0xFFAA_0002);
    confiee.repeint(1, 1, Rect::new(0, 0, 8, 8)).unwrap();
    assert_eq!(confiee.draw(&mut carte, AUCUNE), Ok(None));
    // Le tampon est rendu à son client : ce qu'il y peint ensuite ne compte pas.
    memoire(&mut carte, place.resource).fill(0);
    pose(&mut confiee, &[couche(1, 9, (0, 0, 8, 8), 1)]).unwrap();
    confiee.draw(&mut carte, AUCUNE).unwrap();
    assert!(carte.pixels().contains(&0xFFAA_0002));
}

#[test]
fn protected_surfaces_are_never_shared() {
    let (mut confiee, mut carte) = started();
    confiee.create(&mut carte, (1, 9), (8, 8), true).unwrap();
    confiee
        .create(&mut carte, (2, SYSTEM), (8, 8), false)
        .unwrap();
    for number in [1, 2] {
        let refused = confiee.share(&mut carte, number);
        assert_eq!(refused, Err(Echec::Refus(MOTIF_PROTEGEE, 0)));
    }
}

#[test]
fn a_shared_surface_takes_no_copy_and_the_others_no_zone() {
    let (mut confiee, mut carte) = started();
    let zone = Rect::new(0, 0, 8, 8);
    for number in [1, 2] {
        confiee
            .create(&mut carte, (number, 9), (8, 8), false)
            .unwrap();
    }
    confiee.share(&mut carte, 1).unwrap();
    assert_eq!(
        confiee.share(&mut carte, 1),
        Err(Echec::Refus(MOTIF_PARTAGE, 0))
    );
    let copy = Demande::Update {
        number: 1,
        stride: 32,
        zone: image_zone(zone),
        offset: 0,
    };
    assert_eq!(confiee.juger(Some(4096), &copy), Err(MOTIF_PARTAGE));
    assert_eq!(confiee.repeint(2, 0, zone), Err(MOTIF_PARTAGE));
    assert_eq!(confiee.repeint(3, 0, zone), Err(MOTIF_NUMERO));
    for (tampon, zone) in [
        (2, zone),
        (0, Rect::new(1, 0, 8, 8)),
        (0, Rect::new(0, 0, 0, 8)),
    ] {
        assert_eq!(confiee.repeint(1, tampon, zone), Err(MOTIF_TAILLE));
    }
}

/// Cachée, une surface rend ses tampons : ce qui y était dit est pris d'abord,
/// son image reste, elle se copie de nouveau, et se repartage.
#[test]
fn a_covered_surface_gives_its_buffers_back_and_keeps_its_image() {
    let (mut confiee, mut carte) = started();
    for number in [1, 2] {
        let name = (number, 9);
        confiee.create(&mut carte, name, (8, 8), false).unwrap();
    }
    let motif = |motif| Err(Echec::Refus(motif, 0));
    assert_eq!(confiee.unshare(&mut carte, 1), motif(MOTIF_PARTAGE));
    assert_eq!(confiee.unshare(&mut carte, 3), motif(MOTIF_NUMERO));
    let (one, two) = (
        confiee.share(&mut carte, 1).unwrap(),
        confiee.share(&mut carte, 2).unwrap(),
    );
    memoire(&mut carte, one.resource).fill(0xFFAA_0003);
    memoire(&mut carte, two.resource).fill(0xFFAA_0004);
    let zone = Rect::new(0, 0, 8, 8);
    confiee.repeint(1, 1, zone).unwrap();
    confiee.repeint(2, 0, zone).unwrap();
    confiee.unshare(&mut carte, 1).unwrap();
    assert!(carte.lent(one.resource).is_none());
    assert_eq!(confiee.repeint(1, 0, zone), Err(MOTIF_PARTAGE));
    for number in [1, 2] {
        pose(&mut confiee, &[couche(1, 9, (0, 0, 8, 8), number)]).unwrap();
        confiee.draw(&mut carte, AUCUNE).unwrap();
        assert!(carte.pixels().contains(&(0xFFAA_0002 + number)));
    }
    let copy = Demande::Update {
        number: 1,
        stride: 32,
        zone: image_zone(zone),
        offset: 0,
    };
    assert_eq!(confiee.juger(Some(4096), &copy), Ok(()));
    confiee.share(&mut carte, 1).unwrap();
}

fn image_zone(rect: Rect) -> u64 {
    zone(rect).unwrap()
}

#[test]
fn zones_and_shares_are_bounded() {
    let (mut confiee, mut carte) = started();
    for number in 1..=17 {
        confiee
            .create(&mut carte, (number, 9), (8, 8), false)
            .unwrap();
    }
    for number in 1..=16 {
        confiee.share(&mut carte, number).unwrap();
    }
    assert_eq!(
        confiee.share(&mut carte, 17),
        Err(Echec::Refus(MOTIF_PLACES, 0))
    );
    let zone = Rect::new(0, 0, 1, 1);
    for _ in 0..64 {
        confiee.repeint(1, 0, zone).unwrap();
    }
    assert_eq!(confiee.repeint(1, 0, zone), Err(MOTIF_PLACES));
    // Oubliée, ses zones partent avec elle.
    confiee.forget(&mut carte, 1).unwrap();
    confiee.repeint(2, 0, zone).unwrap();
    confiee.draw(&mut carte, AUCUNE).unwrap();
}
