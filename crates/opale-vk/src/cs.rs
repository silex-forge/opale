//! Flux de commandes : l'écriture et la lecture des valeurs élémentaires de
//! `VK_EXT_command_serialization`.
//!
//! Tout est petit-boutiste et aligné sur 32 bits. L'écriture va dans une
//! tranche bornée fournie par l'appelant ; la lecture se fait sur une copie
//! privée de ce que l'hôte a écrit, et chaque lecture est bornée.

/// Refus d'écriture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// La tranche de sortie est pleine.
    Full,
    /// Un tableau n'a pas la longueur que dit son compte.
    Count,
    /// Une chaîne contient un octet nul.
    Text,
    /// Une structure chaînée par `p_next` n'étend pas celle-ci.
    Chain,
}

/// Refus de lecture : la réponse de l'hôte n'a pas la forme attendue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// La réponse est plus courte que ce qu'elle annonce.
    Short,
    /// Le type de commande ou de structure n'est pas celui attendu.
    Type,
    /// Un compte dépasse ce que l'appelant peut recevoir, ou diffère de la
    /// taille fixe du tableau.
    Count,
    /// Un pointeur attendu est absent, ou un pointeur inattendu est présent.
    Pointer,
    /// L'hôte rend un autre identifiant d'objet que celui que l'invité a
    /// choisi.
    Handle,
}

/// Plus grand compte qu'une réponse peut annoncer (cartes, familles de
/// files, extensions…) : aucune énumération dont Opale se sert n'en approche.
/// Un hôte qui annonce davantage est refusé ([`DecodeError::Count`]), même
/// quand aucun tableau ne l'accompagne.
pub const MAX_REPLY_COUNT: u64 = 1024;

/// Écrit des valeurs à la suite dans une tranche bornée.
#[derive(Debug)]
pub struct Encoder<'a> {
    buffer: &'a mut [u8],
    len: usize,
}

impl<'a> Encoder<'a> {
    /// Écrit depuis le début de `buffer`.
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer, len: 0 }
    }

    /// Octets écrits.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Rien n'est encore écrit.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Ce qui est écrit.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        self.buffer.get(..self.len).unwrap_or(&[])
    }

    fn put(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        let end = self.len.checked_add(bytes.len()).ok_or(EncodeError::Full)?;
        self.buffer
            .get_mut(self.len..end)
            .ok_or(EncodeError::Full)?
            .copy_from_slice(bytes);
        self.len = end;
        Ok(())
    }

    /// Un `uint32_t`.
    pub fn u32(&mut self, value: u32) -> Result<(), EncodeError> {
        self.put(&value.to_le_bytes())
    }

    /// Un `int32_t` (tout énuméré).
    pub fn i32(&mut self, value: i32) -> Result<(), EncodeError> {
        self.put(&value.to_le_bytes())
    }

    /// Un `uint64_t` (poignée, taille, `size_t`).
    pub fn u64(&mut self, value: u64) -> Result<(), EncodeError> {
        self.put(&value.to_le_bytes())
    }

    /// Un `int64_t`.
    pub fn i64(&mut self, value: i64) -> Result<(), EncodeError> {
        self.put(&value.to_le_bytes())
    }

    /// Un `float` : ses bits.
    pub fn f32(&mut self, value: f32) -> Result<(), EncodeError> {
        self.u32(value.to_bits())
    }

    /// Un `double` : ses bits.
    pub fn f64(&mut self, value: f64) -> Result<(), EncodeError> {
        self.u64(value.to_bits())
    }

    /// Un `uint8_t` seul, complété à 32 bits.
    pub fn u8(&mut self, value: u8) -> Result<(), EncodeError> {
        self.u32(u32::from(value))
    }

    /// Un `uint16_t` seul, complété à 32 bits.
    pub fn u16(&mut self, value: u16) -> Result<(), EncodeError> {
        self.u32(u32::from(value))
    }

    /// Le compte qui précède les valeurs d'un pointeur ou d'un tableau.
    pub fn array_size(&mut self, count: usize) -> Result<(), EncodeError> {
        self.u64(u64::try_from(count).map_err(|_| EncodeError::Count)?)
    }

    /// Un pointeur vers une seule valeur : 1 s'il est présent, 0 sinon.
    pub fn simple_pointer(&mut self, present: bool) -> Result<(), EncodeError> {
        self.u64(u64::from(present))
    }

    /// Des octets à la suite, complétés par des zéros jusqu'à 32 bits.
    pub fn blob(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        self.put(bytes)?;
        let padding = bytes.len().wrapping_neg() & 3;
        self.put([0u8; 3].get(..padding).unwrap_or(&[]))
    }

    /// Une chaîne : son compte (zéro final compris), ses octets, le zéro.
    pub fn string(&mut self, text: &str) -> Result<(), EncodeError> {
        if text.as_bytes().contains(&0) {
            return Err(EncodeError::Text);
        }
        let size = text.len().checked_add(1).ok_or(EncodeError::Full)?;
        self.array_size(size)?;
        self.put(text.as_bytes())?;
        let padding = size.wrapping_neg() & 3;
        // Le zéro final, puis le bourrage.
        self.put([0u8; 4].get(..padding.wrapping_add(1)).unwrap_or(&[]))
    }
}

/// Lit des valeurs à la suite dans une copie privée d'une réponse.
#[derive(Debug)]
pub struct Decoder<'a> {
    rest: &'a [u8],
}

impl<'a> Decoder<'a> {
    /// Lit depuis le début de `bytes`.
    #[must_use]
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { rest: bytes }
    }

    /// Octets non encore lus.
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.rest.len()
    }

    fn take<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        let (head, tail) = self
            .rest
            .split_first_chunk::<N>()
            .ok_or(DecodeError::Short)?;
        self.rest = tail;
        Ok(*head)
    }

    /// Un `uint32_t`.
    pub fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_le_bytes(self.take()?))
    }

    /// Un `int32_t`.
    pub fn i32(&mut self) -> Result<i32, DecodeError> {
        Ok(i32::from_le_bytes(self.take()?))
    }

    /// Un `uint64_t`.
    pub fn u64(&mut self) -> Result<u64, DecodeError> {
        Ok(u64::from_le_bytes(self.take()?))
    }

    /// Un `int64_t`.
    pub fn i64(&mut self) -> Result<i64, DecodeError> {
        Ok(i64::from_le_bytes(self.take()?))
    }

    /// Un `float`.
    pub fn f32(&mut self) -> Result<f32, DecodeError> {
        Ok(f32::from_bits(self.u32()?))
    }

    /// Un `double`.
    pub fn f64(&mut self) -> Result<f64, DecodeError> {
        Ok(f64::from_bits(self.u64()?))
    }

    /// Un `uint8_t` seul : l'octet bas du mot, le reste est du bourrage.
    pub fn u8(&mut self) -> Result<u8, DecodeError> {
        let [low, ..] = self.take::<4>()?;
        Ok(low)
    }

    /// Un `uint16_t` seul : les deux octets bas du mot.
    pub fn u16(&mut self) -> Result<u16, DecodeError> {
        let [a, b, ..] = self.take::<4>()?;
        Ok(u16::from_le_bytes([a, b]))
    }

    /// Le compte d'un tableau, refusé au-delà de `max`.
    pub fn array_size(&mut self, max: usize) -> Result<usize, DecodeError> {
        let count = usize::try_from(self.u64()?).map_err(|_| DecodeError::Count)?;
        if count > max {
            return Err(DecodeError::Count);
        }
        Ok(count)
    }

    /// Un pointeur vers une seule valeur : présent ou non, rien d'autre.
    pub fn simple_pointer(&mut self) -> Result<bool, DecodeError> {
        match self.u64()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DecodeError::Pointer),
        }
    }

    /// Remplit `out` d'octets, puis saute le bourrage jusqu'à 32 bits.
    pub fn blob(&mut self, out: &mut [u8]) -> Result<(), DecodeError> {
        let (head, tail) = self
            .rest
            .split_at_checked(out.len())
            .ok_or(DecodeError::Short)?;
        out.copy_from_slice(head);
        let padding = out.len().wrapping_neg() & 3;
        self.rest = tail.get(padding..).ok_or(DecodeError::Short)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalars_are_little_endian_and_padded_to_32_bits() {
        let mut buffer = [0xAAu8; 64];
        let mut enc = Encoder::new(&mut buffer);
        assert!(enc.is_empty());
        enc.u32(0x0403_0201).unwrap();
        enc.i32(-2).unwrap();
        enc.u64(0x0807_0605_0403_0201).unwrap();
        enc.f32(1.0).unwrap();
        enc.u8(7).unwrap();
        enc.u16(0x0102).unwrap();
        enc.i64(-1).unwrap();
        enc.f64(2.0).unwrap();
        assert_eq!(
            enc.bytes(),
            [
                1, 2, 3, 4, 0xFE, 0xFF, 0xFF, 0xFF, 1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0x80, 0x3F, 7, 0,
                0, 0, 2, 1, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0, 0,
                0, 0x40
            ]
        );
        assert_eq!(enc.len(), 44);
        let written = enc.len();
        let mut dec = Decoder::new(&buffer[..written]);
        assert_eq!(dec.u32(), Ok(0x0403_0201));
        assert_eq!(dec.i32(), Ok(-2));
        assert_eq!(dec.u64(), Ok(0x0807_0605_0403_0201));
        assert_eq!(dec.f32(), Ok(1.0));
        assert_eq!(dec.u8(), Ok(7));
        assert_eq!(dec.u16(), Ok(0x0102));
        assert_eq!(dec.i64(), Ok(-1));
        assert_eq!(dec.f64(), Ok(2.0));
        assert_eq!(dec.remaining(), 0);
        assert_eq!(dec.u32(), Err(DecodeError::Short));
    }

    #[test]
    fn strings_carry_their_terminator_and_blobs_are_padded_with_zeros() {
        let mut buffer = [0xAAu8; 64];
        let mut enc = Encoder::new(&mut buffer);
        enc.string("abc").unwrap();
        enc.string("abcd").unwrap();
        enc.string("").unwrap();
        enc.blob(&[1, 2, 3, 4, 5]).unwrap();
        enc.blob(&[]).unwrap();
        assert_eq!(
            enc.bytes(),
            [
                4, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c', 0, // « abc » : 4 octets
                5, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c', b'd', 0, 0, 0,
                0, // 5, complétés à 8
                1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // chaîne vide : le zéro seul
                1, 2, 3, 4, 5, 0, 0, 0,
            ]
        );
        assert_eq!(enc.string("a\0b"), Err(EncodeError::Text));
    }

    #[test]
    fn a_full_buffer_refuses_and_writes_nothing_more() {
        let mut buffer = [0u8; 6];
        let mut enc = Encoder::new(&mut buffer);
        enc.u32(1).unwrap();
        assert_eq!(enc.u32(2), Err(EncodeError::Full));
        assert_eq!(enc.blob(&[1, 2, 3]), Err(EncodeError::Full));
        assert_eq!(enc.len(), 4);
    }

    #[test]
    fn hostile_counts_and_pointers_are_refused() {
        let mut dec = Decoder::new(&[5, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(dec.array_size(4), Err(DecodeError::Count));
        let mut dec = Decoder::new(&[4, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(dec.array_size(4), Ok(4));
        let mut dec = Decoder::new(&[0xFF; 8]);
        assert_eq!(dec.array_size(usize::MAX - 1), Err(DecodeError::Count));
        let mut dec = Decoder::new(&[2, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(dec.simple_pointer(), Err(DecodeError::Pointer));
        let mut dec = Decoder::new(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(dec.simple_pointer(), Ok(true));
        assert_eq!(dec.simple_pointer(), Ok(false));
    }

    #[test]
    fn blobs_skip_their_padding_and_refuse_a_short_answer() {
        let mut dec = Decoder::new(&[1, 2, 3, 4, 5, 9, 9, 9, 7, 0, 0, 0]);
        let mut out = [0u8; 5];
        dec.blob(&mut out).unwrap();
        assert_eq!(out, [1, 2, 3, 4, 5]);
        assert_eq!(dec.u32(), Ok(7));
        let mut dec = Decoder::new(&[1, 2, 3, 4, 5, 9]);
        assert_eq!(dec.blob(&mut out), Err(DecodeError::Short));
        let mut dec = Decoder::new(&[1, 2]);
        assert_eq!(dec.blob(&mut out), Err(DecodeError::Short));
    }
}
