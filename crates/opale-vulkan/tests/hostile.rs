//! La carte Vulkan face à un transport qui échoue ou à un hôte qui répond
//! n'importe quoi : toujours une erreur, jamais de panique ni d'attente sans
//! fin. (Le rendu lui-même se juge sur la vraie carte, par le banc.)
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
    /// Le transport échoue au N-ième appel (compté depuis 0).
    FailsAt(u32, TransportError),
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
        let rank = self.calls;
        self.calls += 1;
        match self.host {
            Host::FailsAt(at, error) if rank >= at => Err(error),
            _ => Ok(()),
        }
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
            Host::FailsAt(..) => reply.fill(0),
        }
        Ok(())
    }
    fn map(&mut self, _: u64, size: u64) -> Result<Memory, TransportError> {
        self.tick()?;
        Ok(Memory(vec![0; usize::try_from(size.min(1 << 20)).unwrap()]))
    }
    fn wait(&mut self, _: u32) {
        self.waits += 1;
        assert!(self.waits < 1_000_000, "attente sans fin");
    }
}

#[test]
fn a_transport_that_fails_stops_the_card_with_its_cause() {
    // À quelque appel que le transport échoue pendant l'ouverture, la carte
    // rend cette cause.
    for at in 0..40 {
        for error in [
            TransportError::Refused,
            TransportError::Hostile,
            TransportError::Timeout,
        ] {
            let fault =
                CarteVulkan::new(Fake::new(Host::FailsAt(at, error)), 16, 16, 4096, 1 << 20)
                    .err()
                    .expect("ouverture refusée");
            // Avant l'échec du transport, l'hôte d'essai répond des zéros :
            // l'ouverture peut aussi s'arrêter sur une réponse refusée.
            assert!(
                matches!(fault.cause, Cause::Transport(e) if e == error)
                    || matches!(
                        fault.cause,
                        Cause::Decode(_) | Cause::Bounds | Cause::Unsupported | Cause::Vk(_)
                    ),
                "appel {at} : {fault:?}"
            );
        }
    }
}

#[test]
fn a_host_that_answers_anything_is_refused_without_panic() {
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

#[test]
fn the_card_keeps_its_fault() {
    // Une carte ne s'ouvre pas sur un hôte d'essai : on vérifie seulement que
    // l'erreur porte l'étape, pour le diagnostic.
    let fault = CarteVulkan::new(
        Fake::new(Host::FailsAt(0, TransportError::Refused)),
        16,
        16,
        4096,
        1 << 20,
    )
    .err()
    .unwrap();
    assert!(!fault.what.is_empty());
    let _ = (
        CarteError::Device,
        Tirage::Aplat {
            dst: Rect::default(),
            color: 0,
        },
        SurfaceId(0),
    );
    fn is_card<C: Carte>() {}
    is_card::<CarteVulkan<Fake>>();
}
