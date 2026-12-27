//! Peindre dans une mémoire que son auteur peut reprendre à tout instant, et
//! y survivre.
//!
//! `opaled` prête ses tampons au bureau. S'il meurt ou ferme la séance, le
//! pilote les reprend, et l'écriture en cours devient une faute de page. Le
//! bureau, plus fiable que le moteur, ne doit pas en mourir : pendant qu'il
//! écrit ici, et là seulement, la faute revient à cette routine, qui rend
//! [`Refus::Reprise`].
//!
//! Le noyau s'en charge (`thread_set_fault_handler`, Basalte 0.12) : la
//! prochaine faute du fil le fait reprendre à une adresse, sur une pile qu'on
//! lui donne. La nôtre tient en deux mots dans l'appel lui-même, où la copie a
//! rangé son propre pointeur de pile : rien de partagé entre deux fils. Les
//! bornes de la projection y sont aussi : une faute de la copie **ailleurs**
//! (les pixels du client, par exemple) est une vraie faute, et le processus en
//! meurt comme sans relais.

/// Pourquoi rien, ou pas tout, n'est peint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refus {
    /// La zone n'est pas dans la mémoire, ou ses pixels ne sont pas tous
    /// donnés. Rien n'est écrit.
    Bornes,
    /// Le noyau n'a pas posé le relais. Rien n'est écrit.
    Relais,
    /// La mémoire a été reprise ; ce qui en reste projeté est à retirer.
    Reprise,
}

/// Une mémoire prêtée, projetée chez nous en écriture. On n'en lit rien : elle
/// n'est pas en cache.
#[derive(Debug, Clone, Copy)]
pub struct Pretee {
    base: *mut u8,
    len: usize,
}

/// Des pixels à peindre : `size.1` lignes de `size.0` pixels, chacune `row`
/// pixels après la précédente dans `pixels`.
#[derive(Debug, Clone, Copy)]
pub struct Lignes<'a> {
    /// Les pixels, le premier de la zone d'abord.
    pub pixels: &'a [u32],
    /// Pixels d'une ligne à la suivante.
    pub row: usize,
    /// Largeur et hauteur de la zone.
    pub size: (usize, usize),
}

/// La pile du relais : la copie y range la sienne, au mot où le noyau fait
/// commencer le relais (huit octets sous un multiple de seize). Au-dessus, la
/// première adresse de la projection, et celle qui la suit.
#[repr(C, align(16))]
struct Pile([u64; 4]);

impl Pretee {
    /// La mémoire de `len` octets projetée à `base`.
    ///
    /// # Safety
    ///
    /// `base` est multiple de quatre ; ces octets sont ceux d'une projection
    /// inscriptible qu'aucune référence de Rust ne désigne, et la plage n'est
    /// rien d'autre tant que sert cette valeur ou une copie. Le contenu peut en
    /// être repris à tout instant.
    #[allow(unsafe_code)]
    #[must_use]
    pub const unsafe fn new(base: *mut u8, len: usize) -> Self {
        Self { base, len }
    }

    /// Peint ces lignes à partir de l'octet `offset`, chacune `stride` octets
    /// après la précédente. `relais` pose le relais de faute de ce fil (entrée,
    /// haut de pile), ou le retire (0, 0), et dit si c'est fait ; celui que ce
    /// fil aurait déjà est perdu.
    ///
    /// Fini, tout est en mémoire : la carte peut lire.
    ///
    /// # Errors
    ///
    /// [`Refus`].
    #[allow(unsafe_code)]
    pub fn peindre(
        &self,
        place: (usize, usize),
        lignes: Lignes<'_>,
        relais: impl FnMut(u64, u64) -> bool,
    ) -> Result<(), Refus> {
        let pixels = (lignes.pixels.as_ptr(), lignes.pixels.len());
        // SAFETY: une tranche se lit toute.
        unsafe { self.peindre_brut(place, pixels, (lignes.row, lignes.size), relais) }
    }

    /// [`Pretee::peindre`], des pixels à une adresse, `pixels.1` au plus, qu'aucune
    /// tranche n'a à couvrir.
    ///
    /// # Safety
    ///
    /// Ceux que la zone désigne se lisent. Ce qui en manque chez l'appelant est une
    /// faute de page qui l'arrête.
    ///
    /// # Errors
    ///
    /// [`Refus`].
    #[allow(unsafe_code)]
    #[doc(hidden)]
    pub unsafe fn peindre_brut(
        &self,
        (offset, stride): (usize, usize),
        (pixels, count): (*const u32, usize),
        (row, (width, height)): (usize, (usize, usize)),
        mut relais: impl FnMut(u64, u64) -> bool,
    ) -> Result<(), Refus> {
        let last = height.checked_sub(1).ok_or(Refus::Bornes)?;
        let line = width.checked_mul(4).ok_or(Refus::Bornes)?;
        let span = |step: usize, one: usize| step.checked_mul(last)?.checked_add(one);
        let wide = width != 0 && stride >= line && row >= width;
        let whole = offset.is_multiple_of(4) && stride.is_multiple_of(4);
        let end = span(stride, line).and_then(|bytes| offset.checked_add(bytes));
        let inside = end.is_some_and(|end| end <= self.len);
        let given = span(row, width).is_some_and(|given| given <= count);
        if !(wide && whole && inside && given) {
            return Err(Refus::Bornes);
        }
        let from = self.base.expose_provenance() as u64;
        let until = from.checked_add(self.len as u64).ok_or(Refus::Bornes)?;
        let mut pile = Pile([0, 0, from, until]);
        let slot = pile.0.as_mut_ptr().wrapping_add(1);
        let top = slot.wrapping_add(1).expose_provenance() as u64;
        if !relais(copie::relais(), top) {
            return Err(Refus::Relais);
        }
        for rank in 0..height {
            let from = pixels.wrapping_add(rank.wrapping_mul(row));
            let to = offset.wrapping_add(rank.wrapping_mul(stride));
            let to = self.base.wrapping_add(to).cast::<u32>();
            // SAFETY: les `width` pixels de `from` sont parmi les `count`
            // donnés, que l'appelant dit lisibles, et la ligne tient dans la
            // projection, jugées ci-dessus ; `slot` est la place où le
            // relais, posé pour cette pile, reprendra la sienne.
            if !unsafe { copie::ligne(to, from, width, slot) } {
                // Le noyau l'a retiré en s'en servant.
                return Err(Refus::Reprise);
            }
        }
        crate::acces::barriere();
        // Refusé, il n'agirait qu'une fois, et arrêterait le processus : le
        // relais ne reprend que la copie.
        relais(0, 0);
        Ok(())
    }
}

/// La copie, et le relais qui en revient. Hors de l'une, ou d'une faute hors de
/// la projection, l'autre arrête le processus, comme sans relais.
#[cfg(not(miri))]
#[allow(unsafe_code)]
mod copie {
    core::arch::global_asm!(
        ".pushsection .text.opale_pretee, \"ax\", @progbits",
        ".p2align 4",
        ".hidden opale_pretee_ligne",
        ".globl opale_pretee_ligne",
        "opale_pretee_ligne:",
        "push rbx",
        "push rbp",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "mov [rcx], rsp",
        // Un pixel seul jusqu'à huit octets, puis deux à la fois.
        "test dil, 4",
        "jz 2f",
        "mov eax, [rsi]",
        "movnti [rdi], eax",
        "add rsi, 4",
        "add rdi, 4",
        "dec rdx",
        "2:",
        "sub rdx, 2",
        "jb 3f",
        "mov rax, [rsi]",
        "movnti [rdi], rax",
        "add rsi, 8",
        "add rdi, 8",
        "jmp 2b",
        "3:",
        "add rdx, 2",
        "jz 4f",
        "mov eax, [rsi]",
        "movnti [rdi], eax",
        "4:",
        "xor eax, eax",
        "opale_pretee_fin:",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop rbp",
        "pop rbx",
        "ret",
        ".p2align 4",
        ".hidden opale_pretee_relais",
        ".globl opale_pretee_relais",
        "opale_pretee_relais:",
        // `rdi` : l'adresse fautive ; `rsi` : l'instruction ; `[rsp]` : la
        // pile de la copie, puis les bornes de la projection.
        "lea rax, [rip + opale_pretee_ligne]",
        "cmp rsi, rax",
        "jb 5f",
        "lea rax, [rip + opale_pretee_fin]",
        "cmp rsi, rax",
        "jae 5f",
        "cmp rdi, [rsp + 8]",
        "jb 5f",
        "cmp rdi, [rsp + 16]",
        "jae 5f",
        "mov rsp, [rsp]",
        "cld",
        "mov eax, 1",
        "jmp opale_pretee_fin",
        "5:",
        // Pas la nôtre : y retoucher, relais retiré. Absente, la faute revient à
        // cette adresse, et le noyau la dit ; lisible (une écriture y était
        // refusée), on s'arrête ici, sans que rien ne la dise.
        "mov al, [rdi]",
        "ud2",
        ".popsection",
    );

    unsafe extern "sysv64" {
        fn opale_pretee_ligne(to: *mut u32, from: *const u32, count: usize, slot: *mut u64) -> u32;
        fn opale_pretee_relais();
    }

    /// L'entrée du relais.
    pub fn relais() -> u64 {
        (opale_pretee_relais as *const ()).expose_provenance() as u64
    }

    /// Copie `count` pixels ; faux si une faute l'a arrêtée.
    ///
    /// # Safety
    ///
    /// `count` pixels se lisent à `from` ; `to` en désigne autant dans une
    /// projection, que son auteur peut ôter si le relais est posé, sa pile
    /// finissant juste après `slot`, où sont les bornes de la projection.
    pub unsafe fn ligne(to: *mut u32, from: *const u32, count: usize, slot: *mut u64) -> bool {
        // SAFETY: tenu par l'appelant ; les registres que garde l'appelé sont
        // rendus par les deux chemins.
        unsafe { opale_pretee_ligne(to, from, count, slot) == 0 }
    }
}

/// La même, en Rust, sur une mémoire présente.
#[cfg(miri)]
#[allow(unsafe_code)]
mod copie {
    pub fn relais() -> u64 {
        1
    }

    pub unsafe fn ligne(to: *mut u32, from: *const u32, count: usize, slot: *mut u64) -> bool {
        // SAFETY: tenu par l'appelant.
        unsafe { slot.write(1) };
        for at in 0..count {
            // SAFETY: de même.
            unsafe {
                to.wrapping_add(at)
                    .write_volatile(from.wrapping_add(at).read())
            };
        }
        true
    }
}
