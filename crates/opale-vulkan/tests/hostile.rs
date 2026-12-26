//! La carte Vulkan face à un transport qui échoue ou à un hôte qui répond
//! n'importe quoi : toujours une erreur, jamais de panique ni d'attente sans
//! fin. Les pannes sont armées sur l'hôte docile (`commun`), à chaque rang
//! de l'ouverture et de la vie d'une carte, pour que chacune soit vraiment
//! atteinte. (Le rendu lui-même se juge sur la vraie carte, par le banc.)
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing
)]

use opale_rendu::{Carte, CarteError, Tirage};
use opale_scene::{Rect, SurfaceId};
use opale_venus::ring::Shared;
use opale_vulkan::{CarteVulkan, Cause, Transport, TransportError};

mod commun;
use commun::{Docile, Panne};

/// Une mémoire d'essai.
struct Memory(Vec<u8>);

impl Shared for Memory {
    fn load(&self, _: usize) -> Option<u32> {
        None
    }
    fn store(&mut self, _: usize, _: u32) -> Option<()> {
        None
    }
    fn write(&mut self, offset: usize, bytes: &[u8]) -> Option<()> {
        self.0
            .get_mut(offset..offset.checked_add(bytes.len())?)?
            .copy_from_slice(bytes);
        Some(())
    }
    fn read(&self, offset: usize, out: &mut [u8]) -> Option<()> {
        out.copy_from_slice(self.0.get(offset..offset.checked_add(out.len())?)?);
        Some(())
    }
}

/// Ce que l'hôte d'essai répond.
enum Host {
    /// Des octets au hasard.
    Noise(u64),
    /// Toujours le même octet.
    Constant(u8),
}

struct Fake {
    host: Host,
    calls: u32,
    waits: u32,
    next: u64,
}

impl Fake {
    fn new(host: Host) -> Self {
        Self {
            host,
            calls: 0,
            waits: 0,
            next: 0,
        }
    }
    fn tick(&mut self) -> Result<(), TransportError> {
        self.calls += 1;
        Ok(())
    }
}

impl Transport for Fake {
    type Memory = Memory;
    fn id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }
    fn run(&mut self, command: &[u8]) -> Result<(), TransportError> {
        assert!(
            !command.is_empty() && command.len().is_multiple_of(4),
            "commande mal formée"
        );
        self.tick()
    }
    fn call(&mut self, command: &[u8], reply: &mut [u8]) -> Result<(), TransportError> {
        assert!(
            !command.is_empty() && command.len().is_multiple_of(4),
            "commande mal formée"
        );
        self.tick()?;
        match &mut self.host {
            Host::Noise(state) => {
                for byte in reply.iter_mut() {
                    *state ^= *state << 13;
                    *state ^= *state >> 7;
                    *state ^= *state << 17;
                    *byte = state.to_le_bytes()[3];
                }
            }
            Host::Constant(value) => reply.fill(*value),
        }
        Ok(())
    }
    fn map(&mut self, _: u64, size: u64) -> Result<Memory, TransportError> {
        self.tick()?;
        Ok(Memory(vec![0; usize::try_from(size.min(1 << 20)).unwrap()]))
    }
    fn export(&mut self, _: u64, _: u64) -> Result<u32, TransportError> {
        self.tick()?;
        self.next += 1;
        Ok(u32::try_from(self.next & 1).unwrap())
    }
    fn scrub(&mut self) -> Result<(), TransportError> {
        self.tick()
    }
    fn wait(&mut self, _: u32) {
        self.waits += 1;
        assert!(self.waits < 1_000_000, "attente sans fin");
    }
    fn now(&mut self) -> u64 {
        0
    }
}

/// La vie ordinaire d'une carte, de l'ouverture à la fermeture ; s'arrête
/// à la première erreur.
/// Un oubli refusé ne se dit pas autrement : la carte s'arrête là.
fn sound(carte: &CarteVulkan<&mut Docile>) -> Result<(), String> {
    let kept = carte.sound().then_some(());
    kept.ok_or_else(|| "surface pas recouverte".into())
}

fn life(host: &mut Docile) -> Result<(), String> {
    let text = |e: CarteError| format!("{e:?}");
    let mut carte =
        CarteVulkan::new(host, 32, 32, 64 * 1024, 16 << 20).map_err(|e| format!("{e:?}"))?;
    carte
        .upload(sid(1), 8, 8, &[0xFF00_FF00; 64])
        .map_err(text)?;
    for round in 0..2 {
        carte
            .begin(Rect::new(2, 2, 24, 24), 0xFF10_2030)
            .map_err(text)?;
        carte
            .draw(&Tirage::Aplat {
                dst: Rect::new(4, 4, 8, 8),
                color: 0x8000_0040,
            })
            .map_err(text)?;
        let couche = Tirage::Couche {
            dst: Rect::new(6, 6, 8, 8),
            surface: sid(1),
            x: 0,
            y: 0,
            opacity: 200,
            opaque: false,
        };
        carte.draw(&couche).map_err(text)?;
        carte
            .draw(&Tirage::Flou {
                pas: 1,
                dst: Rect::new(4, 4, 16, 16),
            })
            .map_err(text)?;
        carte.end().map_err(text)?;
        carte.present().map_err(text)?;
        if round == 0 {
            carte
                .update(sid(1), Rect::new(1, 1, 2, 2), &[0xFF00_00FF; 4])
                .map_err(text)?;
            carte
                .upload(sid(1), 16, 16, &[0xFF00_FF00; 256])
                .map_err(text)?;
            sound(&carte)?;
        }
    }
    carte.pixels().map_err(|e| format!("{e:?}"))?;
    carte.forget(sid(1));
    sound(&carte)?;
    carte.close().map_err(|e| format!("{e:?}"))?;
    Ok(())
}

#[test]
fn every_call_of_the_opening_fails_once_and_gives_the_cause_of_the_transport() {
    // Combien d'appels coûte une ouverture ?
    let mut host = Docile::new();
    drop(CarteVulkan::new(&mut host, 32, 32, 64 * 1024, 16 << 20).unwrap());
    let calls = host.calls;
    assert!(calls > 60, "{calls} appels");
    // Chacun échoue une fois, sans réponse (exécuté ou non) : l'ouverture
    // rend la cause du transport, l'étape, et plus rien ne part.
    for panne in [Panne::Avant, Panne::Apres] {
        let mut failures = 0;
        for rank in 0..calls {
            let mut host = Docile::new();
            host.panne = panne;
            host.fail_at = Some(rank);
            let fault = CarteVulkan::new(&mut host, 32, 32, 64 * 1024, 16 << 20)
                .err()
                .unwrap_or_else(|| panic!("{panne:?}, rang {rank} : ouverture réussie"));
            assert_eq!(
                fault.cause,
                Cause::Transport(TransportError::Timeout),
                "{panne:?}, rang {rank} : {fault:?}"
            );
            assert!(!fault.what.is_empty());
            assert_eq!(
                (host.failed, host.after_timeout),
                (1, 0),
                "{panne:?}, rang {rank}"
            );
            failures += host.failed;
        }
        assert_eq!(failures, calls, "autant de pannes que d'appels");
        // Au-delà du dernier appel, la panne n'arrive pas : l'ouverture passe.
        let mut host = Docile::new();
        host.panne = panne;
        host.fail_at = Some(calls);
        assert!(CarteVulkan::new(&mut host, 32, 32, 64 * 1024, 16 << 20).is_ok());
    }
    // La première étape de l'ouverture porte son nom, pour le diagnostic.
    let mut host = Docile::new();
    host.fail_at = Some(0);
    let fault = CarteVulkan::new(&mut host, 32, 32, 64 * 1024, 16 << 20)
        .err()
        .unwrap();
    assert_eq!(fault.what, "vkEnumerateInstanceVersion");
}

#[test]
fn every_refusal_of_the_host_during_the_opening_is_reported_as_such() {
    let mut host = Docile::new();
    drop(CarteVulkan::new(&mut host, 32, 32, 64 * 1024, 16 << 20).unwrap());
    let calls = host.calls;
    let mut refused = 0;
    for rank in 0..calls {
        let mut host = Docile::new();
        host.panne = Panne::Vk(-3);
        host.fail_at = Some(rank);
        match CarteVulkan::new(&mut host, 32, 32, 64 * 1024, 16 << 20) {
            Err(fault) => {
                assert_eq!(fault.cause, Cause::Vk(-3), "rang {rank} : {fault:?}");
                refused += 1;
            }
            // Plus aucune commande à résultat après ce rang.
            Ok(_) => assert_eq!(host.failed, 0, "rang {rank}"),
        }
    }
    assert!(refused > 30, "{refused} refus");
}

#[test]
fn a_reply_spoiled_anywhere_in_the_life_of_the_card_never_panics() {
    // Une réponse bien formée, puis abîmée de quelques octets, à chaque
    // rang : ouverture, téléversements, images à flou, relecture, fermeture.
    // Ni panique, ni commande hors de son moment (l'hôte paniquerait), ni
    // commande après une réponse illisible.
    let mut host = Docile::new();
    life(&mut host).unwrap();
    let calls = host.calls;
    assert!(calls > 200, "{calls} appels");
    let (mut spoiled, mut stopped) = (0, 0);
    for rank in 0..calls {
        for salt in [
            0x9E37_79B9_7F4A_7C15_u64,
            0xD1B5_4A32_D192_ED03,
            0x0000_0000_FFFF_0001,
        ] {
            let mut host = Docile::new();
            host.panne = Panne::Bruit(salt.wrapping_mul(u64::from(rank) + 1));
            host.fail_at = Some(rank);
            let outcome = life(&mut host);
            spoiled += host.failed;
            stopped += u32::from(outcome.is_err());
        }
    }
    // La plupart des réponses abîmées arrêtent la carte ; aucune ne la fait
    // paniquer.
    assert!(spoiled > calls, "{spoiled} réponses abîmées");
    assert!(stopped > calls / 2, "{stopped} vies arrêtées");
}

#[test]
fn a_host_that_answers_noise_from_its_first_reply_is_refused_without_panic() {
    // Du bruit dès la première réponse : l'ouverture s'arrête tout de suite.
    // Ce que la carte fait d'une réponse abîmée plus loin est jugé avec
    // l'hôte docile, ci-dessus.
    for seed in 1..=300u64 {
        let fake = Fake::new(Host::Noise(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        assert!(
            CarteVulkan::new(fake, 16, 16, 4096, 1 << 20).is_err(),
            "graine {seed}"
        );
    }
    for value in [0x00, 0x01, 0x7F, 0x80, 0xFF] {
        assert!(
            CarteVulkan::new(Fake::new(Host::Constant(value)), 16, 16, 4096, 1 << 20).is_err(),
            "octet {value:#x}"
        );
    }
}

#[test]
fn a_screen_out_of_bounds_is_refused_before_any_command() {
    for (w, h) in [(0, 16), (16, 0), (opale_rendu::MAX_SIDE + 1, 16)] {
        let fault = CarteVulkan::new(Fake::new(Host::Constant(0)), w, h, 4096, 1 << 20)
            .err()
            .unwrap();
        assert_eq!(fault.cause, Cause::Bounds);
    }
    // Un tampon de transfert trop petit pour relire l'écran.
    let fault = CarteVulkan::new(
        Fake::new(Host::Constant(0)),
        16,
        16,
        16 * 16 * 4 - 1,
        1 << 20,
    )
    .err()
    .unwrap();
    assert_eq!(fault.cause, Cause::Bounds);
}

#[test]
fn the_pure_parts_place_quads_and_texels_exactly() {
    use opale_vulkan::geometrie::{colour, push, quad, texels};
    // Tout l'écran : le carré normalisé entier.
    assert_eq!(
        quad(Rect::new(0, 0, 48, 16), 48, 16),
        [-1.0, -1.0, 2.0, 2.0]
    );
    // Un quart, au milieu.
    assert_eq!(
        quad(Rect::new(12, 4, 12, 4), 48, 16),
        [-0.5, -0.5, 0.5, 0.5]
    );
    // Les bords d'un rectangle retombent sur des bords de pixels, à bien
    // moins qu'un 256e de pixel près, pour toutes les tailles d'écran.
    for side in 1..=512u32 {
        for edge in [0, 1, side / 3, side / 2, side - 1, side] {
            let [x, _, w, _] = quad(Rect::new(0, 0, edge, 1), side, 1);
            let back = (f64::from(x) + f64::from(w) + 1.0) * f64::from(side) / 2.0;
            assert!(
                (back - f64::from(edge)).abs() < 1.0 / 4096.0,
                "{edge} sur {side} : {back}"
            );
        }
    }
    // La partie (3, 1) – (7, 3) d'une surface de 8 × 4.
    assert_eq!(texels(3, 1, 4, 2, 8, 4), [0.375, 0.25, 0.5, 0.5]);
    // 0xAARRGGBB → rouge, vert, bleu, alpha.
    assert_eq!(colour(0xFF00_00FF), [0.0, 0.0, 1.0, 1.0]);
    assert_eq!(colour(0x80FF_0000), [1.0, 0.0, 0.0, 128.0 / 255.0]);
    // Le bloc de constantes poussées : trois vecteurs de quatre flottants.
    let block = push(
        [1.0, 2.0, 3.0, 4.0],
        [5.0, 6.0, 7.0, 8.0],
        [9.0, 10.0, 11.0, 12.0],
    );
    assert_eq!(block.len(), 48);
    for (i, chunk) in block.chunks_exact(4).enumerate() {
        assert_eq!(
            f32::from_le_bytes(chunk.try_into().unwrap()),
            (i + 1) as f32
        );
    }
}

std::thread_local! {
    /// Le registre des essais de ce fil : la seule fabrique des
    /// identifiants d'application, comme dans le produit.
    static REGISTRE: std::cell::RefCell<opale_scene::registre::Registre> =
        std::cell::RefCell::new(opale_scene::registre::Registre::new(
            opale_scene::registre::Bornes {
                surfaces: usize::MAX,
                surfaces_per_client: usize::MAX,
                layers: usize::MAX,
                layers_per_client: usize::MAX,
            },
        ));
}

/// La surface `n` du client d'essai 0 : toujours la même pour un numéro.
#[allow(dead_code)]
fn sid(n: u32) -> SurfaceId {
    let client = opale_scene::registre::ClientId(0);
    REGISTRE.with_borrow_mut(|r| {
        r.resolve(client, n)
            .unwrap_or_else(|| r.open(client, n).unwrap())
    })
}

/// La couche `n` du client `client` : toujours la même pour un numéro.
#[allow(dead_code)]
fn lid_of(client: u32, n: u32) -> opale_scene::LayerId {
    let client = opale_scene::registre::ClientId(client);
    REGISTRE.with_borrow_mut(|r| {
        r.layer(client, n)
            .unwrap_or_else(|| r.open_layer(client, n).unwrap())
    })
}

/// La couche `n` : du client d'essai 0.
#[allow(dead_code)]
fn lid(n: u32) -> opale_scene::LayerId {
    lid_of(0, n)
}
