//! Le bureau d'essai, dit par le protocole de scène, donne les mêmes images
//! que composé sur place : le contrat entre `opaled` et qui tient l'écran,
//! joué des deux bouts.
// Code de test : il peut paniquer, indexer et calculer sans garde.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation
)]

use opale_rendu::{Carte, FausseCarte};
use opale_scene::Rect;
use opale_silex::bureau::{Bureau, IMAGES};
use opale_silex::confiee::{Confiee, Echec, Lecture};
use opale_silex::dictee::{Canal, Dictee};
use opale_silex::image::{Demande, LABEL, demande, unzone, zone};

const SIZE: (u32, u32) = (320, 200);
const AUCUNE: Rect = Rect::new(0, 0, 0, 0);

struct Transfert(Vec<u8>);

impl Lecture for Transfert {
    fn bytes(&self) -> u64 {
        self.0.len() as u64
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> Option<()> {
        let start = offset as usize;
        out.copy_from_slice(self.0.get(start..start + out.len())?);
        Some(())
    }
}

/// `opaled`, sans noyau.
struct Service {
    transfert: Transfert,
    confiee: Confiee,
    carte: FausseCarte,
    asked: usize,
}

impl Service {
    fn new(bytes: usize) -> Self {
        Self {
            transfert: Transfert(vec![0; bytes]),
            confiee: Confiee::new(SIZE.0, SIZE.1, 8 << 20),
            carte: FausseCarte::new(SIZE.0, SIZE.1).unwrap(),
            asked: 0,
        }
    }
}

impl Canal for Service {
    fn bytes(&self) -> u64 {
        self.transfert.bytes()
    }

    fn write(&mut self, offset: u64, bytes: &[u8]) -> Option<()> {
        let start = offset as usize;
        let part = self.transfert.0.get_mut(start..start + bytes.len())?;
        part.copy_from_slice(bytes);
        Some(())
    }

    fn ask(&mut self, words: [u64; 4]) -> Option<()> {
        self.asked += 1;
        let (confiee, carte) = (&mut self.confiee, &mut self.carte);
        let source = Some(&self.transfert);
        let done: Result<(), Echec> = match demande(LABEL, words, 0)?.ok()? {
            Demande::Surface {
                number,
                owner,
                size,
                protegee,
            } => confiee.create(carte, (number, owner), size, protegee),
            Demande::Update {
                number,
                stride,
                zone,
                offset,
            } => confiee.update(
                carte,
                source,
                (number, unzone(zone)),
                (offset, stride),
                || true,
            ),
            Demande::Forget(number) => confiee.forget(carte, number),
            Demande::Scene {
                count,
                band,
                background,
                offset,
            } => confiee.replace(source, (count, offset), (background, band)),
            Demande::Wipe => confiee.wipe(carte),
            other => panic!("{other:?}"),
        };
        done.ok()
    }
}

#[test]
fn a_zone_fits_its_word_exactly() {
    let rect = Rect::new(1, 2, 3, 4);
    assert_eq!(zone(rect), Some(1 | 2 << 16 | 4 << 32 | 6 << 48));
    assert_eq!(unzone(zone(rect).unwrap()), rect);
    let most = Rect::new(0, 0, 65535, 65535);
    assert_eq!(unzone(zone(most).unwrap()), most);
    assert_eq!(zone(Rect::new(-1, 0, 2, 2)), None);
    assert_eq!(zone(Rect::new(65535, 0, 1, 1)), None);
    // Un rectangle à l'envers est vide : refusé plus loin.
    assert!(unzone(5 | 5 << 16 | 4 << 32 | 6 << 48).is_empty());
    assert!(unzone(0).is_empty());
}

#[test]
fn the_desk_dictated_is_the_desk_composed_here() {
    // Une mémoire de transfert qui tient tout, et une bien plus petite.
    for bytes in [320 * 200 * 4, 8192] {
        let mut carte = FausseCarte::new(SIZE.0, SIZE.1).unwrap();
        let mut here = Bureau::new(&mut carte).unwrap();
        let mut dictee = Dictee::new(Service::new(bytes), SIZE);
        let mut there = Bureau::new(&mut dictee).unwrap();
        for rank in 0..IMAGES * 2 {
            let image = here.draw(&mut carte).unwrap();
            there.draw(&mut dictee).unwrap();
            dictee.scene(there.scene()).unwrap();
            let service = dictee.canal();
            let drawn = service.confiee.draw(&mut service.carte, AUCUNE).unwrap();
            assert!(service.carte.pixels() == carte.pixels(), "image {rank}");
            // Rien de plus que ce qui change n'est refait.
            assert!(image.zone.contains(&drawn.unwrap()), "image {rank}");
        }
        // Au verrouillage, tout part ; redit, tout revient.
        dictee.wipe().unwrap();
        let service = dictee.canal();
        service.confiee.draw(&mut service.carte, AUCUNE).unwrap();
        assert!(service.carte.pixels().iter().all(|p| *p == 0xFF00_0000));
        there.repaint(&mut dictee).unwrap();
        dictee.scene(there.scene()).unwrap();
        let service = dictee.canal();
        service.confiee.draw(&mut service.carte, AUCUNE).unwrap();
        assert!(service.carte.pixels() == carte.pixels());
    }
}
