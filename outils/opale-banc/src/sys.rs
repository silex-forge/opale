//! Les seuls appels au système de l'outil qui demandent `unsafe` : recevoir
//! un descripteur de fichier par la prise, et projeter une mémoire partagée.
//!
//! Limite dite : la mémoire projetée est un fichier que le serveur tient
//! aussi. Sa taille est vérifiée avant la projection, mais un serveur qui le
//! rétrécirait ensuite tuerait l'outil (SIGBUS). C'est une limite de cet
//! outil de l'hôte ; sur Silex la mémoire partagée vient du noyau.
#![allow(unsafe_code)]

use opale_venus::ring::Shared;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicU32, Ordering};

/// Nombre maximal de descripteurs qu'un message peut porter sans être
/// tronqué par le noyau : tous sont pris en charge (et fermés), un seul est
/// admis.
const MAX_FDS: usize = 4;

/// Tampon de contrôle, aligné comme un `cmsghdr`.
#[repr(C)]
union Control {
    bytes: [u8; 64],
    _align: libc::cmsghdr,
}

/// Reçoit l'octet qui accompagne un descripteur, et le descripteur.
///
/// Un message sans descripteur, tronqué, ou qui en porte plusieurs, est
/// refusé ; les descripteurs reçus en trop sont fermés.
pub fn recv_fd(stream: &UnixStream) -> io::Result<OwnedFd> {
    let mut byte = 0u8;
    let mut iov = libc::iovec {
        iov_base: (&raw mut byte).cast(),
        iov_len: 1,
    };
    let mut control = Control { bytes: [0; 64] };
    // SAFETY: `msghdr` est une structure C de données simples, valide à zéro.
    let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
    msg.msg_iov = &raw mut iov;
    msg.msg_iovlen = 1;
    msg.msg_control = (&raw mut control).cast();
    msg.msg_controllen = size_of::<Control>() as _;
    // SAFETY: `msg` décrit un tampon d'un octet et un tampon de contrôle,
    // tous deux vivants et de la taille dite, pour la durée de l'appel.
    let got = unsafe { libc::recvmsg(stream.as_raw_fd(), &raw mut msg, libc::MSG_CMSG_CLOEXEC) };
    if got < 0 {
        return Err(io::Error::last_os_error());
    }
    let mut fds = Vec::new();
    // SAFETY: `msg` vient d'être rempli par `recvmsg` ; les macros ne
    // parcourent que `msg_controllen` octets du tampon de contrôle.
    let mut cmsg = unsafe { libc::CMSG_FIRSTHDR(&raw const msg) };
    while !cmsg.is_null() {
        // SAFETY: `cmsg` est non nul et rendu par `CMSG_FIRSTHDR`/`NXTHDR` :
        // il désigne un en-tête entier dans le tampon de contrôle.
        let header = unsafe { cmsg.read_unaligned() };
        if header.cmsg_level == libc::SOL_SOCKET && header.cmsg_type == libc::SCM_RIGHTS {
            // SAFETY: calcul de taille sans accès mémoire.
            let base = unsafe { libc::CMSG_LEN(0) } as usize;
            let count = (header.cmsg_len as usize).saturating_sub(base) / size_of::<libc::c_int>();
            // SAFETY: `cmsg` est un en-tête valide du tampon.
            let data = unsafe { libc::CMSG_DATA(cmsg) }.cast::<libc::c_int>();
            for i in 0..count.min(MAX_FDS * 4) {
                // SAFETY: le noyau a écrit `count` descripteurs à la suite
                // de l'en-tête, dans le tampon ; chacun est à nous.
                let fd = unsafe { data.add(i).read_unaligned() };
                // SAFETY: descripteur ouvert que le noyau vient de nous
                // donner, et que personne d'autre ne tient.
                fds.push(unsafe { OwnedFd::from_raw_fd(fd) });
            }
        }
        // SAFETY: `msg` et `cmsg` valides comme ci-dessus.
        cmsg = unsafe { libc::CMSG_NXTHDR(&raw const msg, cmsg) };
    }
    let refuse = |why: &str| Err(io::Error::new(io::ErrorKind::InvalidData, why.to_owned()));
    if got != 1 {
        return refuse("le serveur a fermé la prise au lieu de donner un descripteur");
    }
    if msg.msg_flags & (libc::MSG_CTRUNC | libc::MSG_TRUNC) != 0 {
        return refuse("message de contrôle tronqué : trop de descripteurs");
    }
    if fds.len() != 1 {
        return refuse("un descripteur attendu, et un seul");
    }
    fds.pop()
        .map_or_else(|| refuse("un descripteur attendu"), Ok)
}

/// Envoie un octet accompagné de descripteurs (pour les essais : c'est le
/// rôle du serveur).
#[cfg(test)]
pub fn send_fds(stream: &UnixStream, fds: &[std::os::fd::RawFd]) -> io::Result<()> {
    let mut byte = 0u8;
    let mut iov = libc::iovec {
        iov_base: (&raw mut byte).cast(),
        iov_len: 1,
    };
    let mut control = Control { bytes: [0; 64] };
    // SAFETY: structure C de données simples, valide à zéro.
    let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
    msg.msg_iov = &raw mut iov;
    msg.msg_iovlen = 1;
    if !fds.is_empty() {
        let bytes = u32::try_from(size_of_val(fds)).map_err(io::Error::other)?;
        msg.msg_control = (&raw mut control).cast();
        // SAFETY: calculs de taille sans accès mémoire.
        msg.msg_controllen = unsafe { libc::CMSG_SPACE(bytes) } as _;
        // SAFETY: le tampon de contrôle est assez grand pour un en-tête et
        // `fds.len()` descripteurs (au plus quatre dans les essais).
        unsafe {
            let cmsg = libc::CMSG_FIRSTHDR(&raw const msg);
            (*cmsg).cmsg_level = libc::SOL_SOCKET;
            (*cmsg).cmsg_type = libc::SCM_RIGHTS;
            (*cmsg).cmsg_len = libc::CMSG_LEN(bytes) as _;
            std::ptr::copy_nonoverlapping(fds.as_ptr(), libc::CMSG_DATA(cmsg).cast(), fds.len());
        }
    }
    // SAFETY: `msg` décrit des tampons vivants de la taille dite.
    if unsafe { libc::sendmsg(stream.as_raw_fd(), &raw const msg, 0) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Une mémoire partagée avec le serveur, projetée en lecture et écriture.
pub struct Mapping {
    ptr: *mut u8,
    len: usize,
    /// Mémoire de la carte : ses lectures et ses écritures chassent les
    /// caches du processeur (voir [`Mapping::flush`]).
    card: bool,
}

impl Mapping {
    /// Projette les `len` premiers octets du fichier, après avoir vérifié
    /// qu'il les a.
    pub fn new(fd: &OwnedFd, len: usize) -> io::Result<Self> {
        if len == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "projection vide",
            ));
        }
        // SAFETY: appel système sur un descripteur que nous tenons.
        let end = unsafe { libc::lseek(fd.as_raw_fd(), 0, libc::SEEK_END) };
        if end < 0 {
            return Err(io::Error::last_os_error());
        }
        if u64::try_from(end).unwrap_or(0) < len as u64 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("le serveur donne un fichier de {end} octets pour {len} demandés"),
            ));
        }
        // SAFETY: projection neuve, à une adresse choisie par le noyau, d'un
        // fichier dont la taille vient d'être vérifiée.
        let ptr = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                fd.as_raw_fd(),
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            ptr: ptr.cast(),
            len,
            card: false,
        })
    }

    /// Projette une mémoire de la carte.
    pub fn card(fd: &OwnedFd, len: usize) -> io::Result<Self> {
        let mut mapping = Self::new(fd, len)?;
        mapping.card = true;
        Ok(mapping)
    }

    /// Octets projetés.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Chasse ces octets des caches du processeur, dans les deux sens : ce
    /// qu'on vient d'écrire part en mémoire, ce qu'on va lire en reviendra.
    ///
    /// Sans cela, sur une carte Intel qui ne partage pas le dernier niveau
    /// de cache avec le processeur, une mémoire de la carte projetée par son
    /// descripteur (projection ordinaire, à cache) n'est pas cohérente : la
    /// carte écrit en mémoire sans que le cache le sache, et on relit
    /// l'image d'avant (mesuré le 2026-12-24 sans la purge : 13 à 54
    /// relectures fausses sur 300 ; avec : 0). Le pilote Vulkan de l'hôte
    /// fait de même pour ses propres projections.
    fn flush(&self, offset: usize, len: usize) {
        const LINE: usize = 64;
        // `OPALE_SANS_PURGE=1` : expérience de contrôle seulement, pour
        // mesurer ce que la purge corrige (README, « Le banc »).
        static WITHOUT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let without = *WITHOUT.get_or_init(|| std::env::var_os("OPALE_SANS_PURGE").is_some());
        if !self.card || without {
            return;
        }
        let start = offset - offset % LINE;
        let end = offset + len;
        // SAFETY: `mfence` n'a pas d'opérande ; `clflush` ne lit ni n'écrit,
        // et chaque adresse est dans la projection (`start ≤ at < end ≤ len`,
        // vérifié par l'appelant).
        unsafe {
            core::arch::x86_64::_mm_mfence();
            for at in (start..end).step_by(LINE) {
                core::arch::x86_64::_mm_clflush(self.ptr.add(at).cast_const());
            }
            core::arch::x86_64::_mm_mfence();
        }
    }

    /// Le mot à ce décalage, s'il est aligné et dans la projection.
    fn word(&self, offset: usize) -> Option<&AtomicU32> {
        if !offset.is_multiple_of(4) || offset.checked_add(4)? > self.len {
            return None;
        }
        // SAFETY: le décalage est aligné (la projection l'est sur une page)
        // et dans la projection, qui vit autant que `self` ; un mot partagé
        // avec un autre processus se lit et s'écrit par opérations atomiques.
        Some(unsafe { AtomicU32::from_ptr(self.ptr.add(offset).cast()) })
    }
}

impl Shared for Mapping {
    fn load(&self, offset: usize) -> Option<u32> {
        Some(self.word(offset)?.load(Ordering::SeqCst))
    }

    fn store(&mut self, offset: usize, value: u32) -> Option<()> {
        self.word(offset)?.store(value, Ordering::SeqCst);
        Some(())
    }

    fn write(&mut self, offset: usize, bytes: &[u8]) -> Option<()> {
        if offset.checked_add(bytes.len())? > self.len {
            return None;
        }
        for (i, byte) in bytes.iter().enumerate() {
            // SAFETY: `offset + i` est dans la projection (vérifié). L'écriture
            // est volatile : un autre processus lit cette mémoire, le
            // compilateur ne doit rien supposer de ce qu'elle contient.
            unsafe { self.ptr.add(offset + i).write_volatile(*byte) };
        }
        self.flush(offset, bytes.len());
        Some(())
    }

    fn read(&self, offset: usize, out: &mut [u8]) -> Option<()> {
        if offset.checked_add(out.len())? > self.len {
            return None;
        }
        self.flush(offset, out.len());
        for (i, byte) in out.iter_mut().enumerate() {
            // SAFETY: `offset + i` est dans la projection (vérifié). La
            // lecture est volatile : le serveur peut écrire au même instant,
            // et chaque octet n'est lu qu'une fois. On obtient alors des
            // octets quelconques, que l'appelant juge de toute façon comme
            // hostiles ; le compilateur, lui, ne suppose rien.
            *byte = unsafe { self.ptr.add(offset + i).read_volatile() };
        }
        Some(())
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: la projection est la nôtre, de cette taille, et plus
        // personne n'y accède après `drop`.
        unsafe { libc::munmap(self.ptr.cast(), self.len) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// Un fichier anonyme en mémoire, rempli de 7.
    fn file(len: usize) -> OwnedFd {
        // SAFETY: nom C constant ; le descripteur rendu est à nous.
        let fd = unsafe { libc::memfd_create(c"opale-essai".as_ptr(), libc::MFD_CLOEXEC) };
        assert!(fd >= 0);
        // SAFETY: descripteur neuf que personne d'autre ne tient.
        let mut f = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
        f.write_all(&vec![7u8; len]).unwrap();
        f.into()
    }

    #[test]
    fn a_mapping_is_bounded_and_words_are_aligned() {
        let fd = file(8192);
        let mut map = Mapping::new(&fd, 4096).unwrap();
        assert_eq!(map.load(0), Some(0x0707_0707));
        map.store(4092, 0xDEAD_BEEF).unwrap();
        assert_eq!(map.load(4092), Some(0xDEAD_BEEF));
        assert_eq!(map.load(4093), None, "mot non aligné");
        assert_eq!(map.load(4096), None, "mot hors bornes");
        assert_eq!(map.store(usize::MAX - 1, 0), None);
        map.write(10, &[1, 2, 3]).unwrap();
        let mut out = [0; 5];
        map.read(9, &mut out).unwrap();
        assert_eq!(out, [7, 1, 2, 3, 7]);
        assert_eq!(map.write(4094, &[0; 3]), None);
        assert_eq!(map.read(4095, &mut [0; 2]), None);
    }

    #[test]
    fn a_file_smaller_than_asked_is_refused() {
        let fd = file(100);
        assert!(Mapping::new(&fd, 4096).is_err());
        assert!(Mapping::new(&fd, 0).is_err());
        assert!(Mapping::new(&fd, 100).is_ok());
    }

    #[test]
    fn exactly_one_descriptor_is_accepted() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let fd = file(16);
        send_fds(&theirs, &[fd.as_raw_fd()]).unwrap();
        assert!(recv_fd(&ours).is_ok());
        // Aucun descripteur.
        send_fds(&theirs, &[]).unwrap();
        assert!(recv_fd(&ours).is_err());
        // Deux descripteurs : refusés (et fermés).
        send_fds(&theirs, &[fd.as_raw_fd(), fd.as_raw_fd()]).unwrap();
        assert!(recv_fd(&ours).is_err());
        // Prise fermée.
        drop(theirs);
        assert!(recv_fd(&ours).is_err());
    }
}
