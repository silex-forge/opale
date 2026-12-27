//! Une surface partagée, vue de son client : la mémoire que confie `opaled`,
//! projetée ici, et peinte par la seule routine qui survit à sa reprise.
//!
//! **C'est le modèle à recopier.** `opaled` est moins fiable que son client :
//! ce qu'il annonce est borné par la surface demandée, la poignée est fermée
//! quoi qu'il arrive, une projection refusée en route est défaite, et une plage
//! ne ressert qu'une fois son retrait confirmé par le noyau
//! ([`opale_silex::projection`]).

use basalte_sys::{
    ACCESS_READ, ACCESS_REVOCABLE, ACCESS_WRITE, INIT_SELF, MAX_MAP_PAGES, ObjectType,
    handle_close, handle_info, memory_map, memory_unmap, thread_set_fault_handler,
};
use opale_memoire::{Lignes, Pretee, Refus};
use opale_rendu::Partagee;
use opale_scene::Rect;
use opale_silex::image;
use opale_silex::projection::{Plages, Projection};

const PAGE: u64 = 4096;
/// Où les mémoires partagées sont projetées ; rien d'autre ne l'est là.
static PLAGES: Plages = Plages::new(304 << 30, 312 << 30);

/// Une poignée reçue, fermée quand on n'en veut plus. Reprise par son auteur,
/// elle est déjà morte.
struct Poignee(u64);

impl Drop for Poignee {
    fn drop(&mut self) {
        let _ = handle_close(self.0);
    }
}

/// Les tampons d'une surface partagée.
pub struct Peinte {
    memory: Pretee,
    #[cfg_attr(not(feature = "essai-mort"), allow(dead_code))]
    handle: Poignee,
    projection: Option<Projection>,
    place: Partagee,
}

fn unmap(va: u64, pages: u64) -> Result<u64, basalte_sys::Error> {
    memory_unmap(u64::from(INIT_SELF), va, pages)
}

impl Peinte {
    /// Projette la mémoire que dit l'issue d'`OP_SHARE` pour une surface de
    /// cette taille. Refusée, à quelque étape que ce soit, il n'en reste ni
    /// poignée ni projection.
    #[allow(unsafe_code)]
    pub fn new(answer: [u64; 4], handle: u64, size: (u32, u32)) -> Option<Self> {
        let handle = Poignee(handle);
        let place = image::partagee(answer, size)?;
        let bytes = place.bytes();
        let info = handle_info(handle.0, 0).ok()?;
        if info.word & 0xFF != ObjectType::Memory as u64 || info.bytes < bytes {
            return None;
        }
        let access = ACCESS_READ | ACCESS_WRITE | ACCESS_REVOCABLE;
        let own = u64::from(INIT_SELF);
        let len = usize::try_from(bytes).ok()?;
        let projection = Projection::ouvrir(
            &PLAGES,
            bytes / PAGE,
            MAX_MAP_PAGES,
            |va, first, count| memory_map(own, handle.0, va, first, count, access).map(|_| ()),
            unmap,
        )?;
        let base = usize::try_from(projection.va()).unwrap_or(0);
        let base = core::ptr::with_exposed_provenance_mut(base);
        // SAFETY: ces octets viennent d'être projetés en écriture, à une place
        // que rien d'autre n'emploie, et qui ne ressert qu'une fois retirée.
        let memory = unsafe { Pretee::new(base, len) };
        Some(Self {
            memory,
            handle,
            projection: Some(projection),
            place,
        })
    }

    /// Peint cette zone de ce tampon ; `pixels` est toute la surface, de
    /// `width` pixels de large.
    pub fn paint(&self, tampon: u32, zone: Rect, pixels: &[u32], width: u32) -> Result<(), Refus> {
        let corner = u32::try_from(zone.x).ok().zip(u32::try_from(zone.y).ok());
        let (x, y) = corner.ok_or(Refus::Bornes)?;
        let to = self.place.at(tampon, x, y).ok_or(Refus::Bornes)?;
        let to = usize::try_from(to).map_err(|_| Refus::Bornes)?;
        let from = u64::from(y).saturating_mul(u64::from(width));
        let from = usize::try_from(from.saturating_add(u64::from(x)));
        let from = from.map_err(|_| Refus::Bornes)?;
        let side = |side: u32| usize::try_from(side).map_err(|_| Refus::Bornes);
        let lignes = Lignes {
            pixels: pixels.get(from..).ok_or(Refus::Bornes)?,
            row: side(width)?,
            size: (side(zone.w)?, side(zone.h)?),
        };
        let stride = side(self.place.stride)?;
        self.memory.peindre((to, stride), lignes, |entry, stack| {
            thread_set_fault_handler(entry, stack).is_ok()
        })
    }

    /// Les mots qui disent cette zone repeinte.
    pub fn said(number: u32, tampon: u32, zone: Rect) -> Option<[u64; 4]> {
        let name = image::pair(number, tampon);
        Some([image::OP_DAMAGE, name, image::zone(zone)?, 0])
    }
}

#[cfg(feature = "essai-mort")]
impl Peinte {
    /// Vrai si le noyau laisse confier cette mémoire à un autre : par un double
    /// qui en aurait le droit, ou telle quelle, jointe à un appel.
    pub fn confide(&self, buffer: &mut quartz_rt::Buffer) -> bool {
        use basalte_sys::{Rights, handle_duplicate, message_info};
        let shared = Rights::READ.union(Rights::WRITE).union(Rights::MAP);
        let whole = shared.union(Rights::TRANSFER);
        if let Ok(double) = handle_duplicate(self.handle.0, quartz_rt::rights(whole), 0, 0) {
            let _ = handle_close(double);
            return true;
        }
        buffer.attach(self.handle.0, shared);
        let info = message_info(0, 1, image::LABEL, false);
        let words = [image::OP_TRANSFER, PAGE, 0, 0];
        let sent = buffer.call(crate::OPALED, info, words, Some(crate::CALL_NS));
        sent.is_ok()
    }
}

/// Retirée **en entier** quand son client n'en veut plus : le noyau n'en traite
/// qu'une partie par appel. Pas confirmé, sa plage ne ressert pas. La poignée
/// part ensuite.
impl Drop for Peinte {
    fn drop(&mut self) {
        if let Some(projection) = self.projection.take()
            && !projection.fermer(&PLAGES, unmap)
            && !PLAGES.purger(unmap)
        {
            quartz_rt::say(b"presente: projection not removed, its range is not used again\n");
        }
    }
}
