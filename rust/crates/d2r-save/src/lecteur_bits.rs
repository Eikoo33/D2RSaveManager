//! Lecteur de bits, bit de poids faible d'abord (ordre de toutes les structures des
//! sauvegardes de Diablo II).

use crate::erreur::ErreurLecture;

/// Lecteur de bits sur des octets en mémoire.
pub struct LecteurBits<'a> {
    donnees: &'a [u8],
    position: u64,
}

impl<'a> LecteurBits<'a> {
    /// Lecteur placé au début des données.
    pub fn nouveau(donnees: &'a [u8]) -> LecteurBits<'a> {
        LecteurBits {
            donnees,
            position: 0,
        }
    }

    /// Position de lecture, en bits.
    pub fn position_bits(&self) -> u64 {
        self.position
    }

    /// Position de lecture, en octets entiers (les bits d'un octet entamé ne comptent pas).
    pub fn position_octet(&self) -> usize {
        (self.position / 8) as usize
    }

    /// Place la lecture au début de l'octet donné.
    pub fn placer_a_l_octet(&mut self, octet: usize) {
        self.position = octet as u64 * 8;
    }

    /// Bits restant à lire ; 0 au-delà de la fin.
    pub fn bits_restants(&self) -> u64 {
        (self.donnees.len() as u64 * 8).saturating_sub(self.position)
    }

    /// Lit `nombre` bits (32 au plus), bit de poids faible d'abord ; lire 0 bit rend 0,
    /// même au-delà de la fin. En cas d'erreur, la position ne bouge pas.
    pub fn lire_bits(&mut self, nombre: u32) -> Result<u32, ErreurLecture> {
        if nombre > 32 {
            return Err(ErreurLecture::NombreDeBitsInvalide { nombre });
        }
        if u64::from(nombre) > self.bits_restants() {
            return Err(ErreurLecture::FinDeFichier { bit: self.position });
        }
        let mut valeur = 0;
        for i in 0..nombre {
            let bit = self.position + u64::from(i);
            let octet = u32::from(self.donnees[(bit / 8) as usize]);
            // `+` plutôt que `|` : les bits ne se recouvrent pas, et `^` serait un mutant
            // équivalent.
            valeur += ((octet >> (bit % 8)) & 1) << i;
        }
        self.position += u64::from(nombre);
        Ok(valeur)
    }

    /// Comme [`lire_bits`](Self::lire_bits), sans avancer.
    pub fn apercu_bits(&mut self, nombre: u32) -> Result<u32, ErreurLecture> {
        let position = self.position;
        let valeur = self.lire_bits(nombre);
        self.position = position;
        valeur
    }

    /// Lit un bit.
    pub fn lire_booleen(&mut self) -> Result<bool, ErreurLecture> {
        self.lire_bits(1).map(|bit| bit != 0)
    }

    /// Lit 8 bits.
    pub fn lire_u8(&mut self) -> Result<u8, ErreurLecture> {
        self.lire_bits(8).map(|valeur| valeur as u8)
    }

    /// Lit 16 bits.
    pub fn lire_u16(&mut self) -> Result<u16, ErreurLecture> {
        self.lire_bits(16).map(|valeur| valeur as u16)
    }

    /// Lit 32 bits.
    pub fn lire_u32(&mut self) -> Result<u32, ErreurLecture> {
        self.lire_bits(32)
    }

    /// Lit 64 bits : 32 bits de poids faible, puis 32 de poids fort.
    pub fn lire_u64(&mut self) -> Result<u64, ErreurLecture> {
        let bas = self.lire_u32()?;
        let haut = self.lire_u32()?;
        // `+` plutôt que `|`, pour la même raison que dans `lire_bits`
        Ok((u64::from(haut) << 32) + u64::from(bas))
    }

    /// Avance de `nombre` bits, sans contrôle.
    pub fn sauter_bits(&mut self, nombre: u64) {
        self.position += nombre;
    }

    /// Avance de `nombre` octets, sans contrôle.
    pub fn sauter_octets(&mut self, nombre: usize) {
        self.position += nombre as u64 * 8;
    }

    /// Avance jusqu'au début de l'octet suivant, sauf si la lecture y est déjà.
    pub fn aligner_sur_octet(&mut self) {
        self.position = self.position.next_multiple_of(8);
    }

    /// Chaîne UTF-8 de `longueur` octets, coupée au premier octet nul ; une séquence
    /// invalide devient U+FFFD, comme en Java.
    pub fn lire_chaine_fixe(&mut self, longueur: usize) -> Result<String, ErreurLecture> {
        let mut octets = Vec::with_capacity(longueur);
        for _ in 0..longueur {
            octets.push(self.lire_u8()?);
        }
        let fin = octets
            .iter()
            .position(|&octet| octet == 0)
            .unwrap_or(longueur);
        Ok(utf8(&octets[..fin]))
    }

    /// Chaîne UTF-8 terminée par un nul, d'au plus 64 octets (sauvegardes D2R après la v97).
    pub fn lire_chaine_8_bits(&mut self) -> Result<String, ErreurLecture> {
        let mut octets = Vec::new();
        while octets.len() < 64 {
            let octet = self.lire_u8()?;
            if octet == 0 {
                break;
            }
            octets.push(octet);
        }
        Ok(utf8(&octets))
    }

    /// Chaîne de caractères de 7 bits terminée par un nul, d'au plus 32 caractères (anciens
    /// formats).
    pub fn lire_chaine_7_bits(&mut self) -> Result<String, ErreurLecture> {
        let mut chaine = String::new();
        while chaine.len() < 32 {
            let caractere = self.lire_bits(7)?;
            if caractere == 0 {
                break;
            }
            chaine.push(char::from(caractere as u8));
        }
        Ok(chaine)
    }
}

/// Décode de l'UTF-8 comme `new String(octets, UTF_8)` de Java : une séquence invalide
/// devient U+FFFD.
fn utf8(octets: &[u8]) -> String {
    String::from_utf8_lossy(octets).into_owned()
}

#[cfg(test)]
mod tests {
    use super::LecteurBits;
    use crate::erreur::ErreurLecture;

    /// Écriture bit de poids faible d'abord, pour fabriquer des données de test.
    #[derive(Default)]
    struct EcrivainBits {
        octets: Vec<u8>,
        utilises: u32,
    }

    impl EcrivainBits {
        fn ecrire(mut self, valeur: u64, nombre: u32) -> EcrivainBits {
            for i in 0..nombre {
                if self.utilises == 0 {
                    self.octets.push(0);
                }
                let bit = ((valeur >> i) & 1) as u8;
                *self.octets.last_mut().unwrap() |= bit << self.utilises;
                self.utilises = (self.utilises + 1) % 8;
            }
            self
        }
    }

    #[test]
    fn lit_les_bits_de_poids_faible_d_abord() {
        // 0b1011_0101 : bits lus dans l'ordre 1, 0, 1, 0, 1, 1, 0, 1
        let donnees = [0b1011_0101];
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(lecteur.lire_booleen(), Ok(true));
        assert_eq!(lecteur.lire_booleen(), Ok(false));
        assert_eq!(lecteur.lire_bits(2), Ok(0b01));
        assert_eq!(lecteur.lire_bits(4), Ok(0b1011));
        assert_eq!(lecteur.position_bits(), 8);
        assert_eq!(lecteur.bits_restants(), 0);
    }

    #[test]
    fn lit_une_valeur_a_cheval_sur_deux_octets() {
        let donnees = [0xF0, 0x0F];
        let mut lecteur = LecteurBits::nouveau(&donnees);
        lecteur.sauter_bits(4);
        assert_eq!(lecteur.bits_restants(), 12);
        assert_eq!(lecteur.lire_bits(8), Ok(0xFF));
        assert_eq!(lecteur.position_bits(), 12);
        assert_eq!(lecteur.position_octet(), 1);
    }

    #[test]
    fn lit_les_entiers_petit_boutistes() {
        let donnees = [
            0xAB, 0x34, 0x12, 0x78, 0x56, 0x34, 0x12, 1, 0, 0, 0, 2, 0, 0, 0,
        ];
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(lecteur.lire_u8(), Ok(0xAB));
        assert_eq!(lecteur.lire_u16(), Ok(0x1234));
        assert_eq!(lecteur.lire_u32(), Ok(0x1234_5678));
        assert_eq!(lecteur.lire_u64(), Ok(0x0000_0002_0000_0001));
    }

    #[test]
    fn lit_32_bits_mais_pas_plus() {
        let donnees = [1, 0, 0, 0x80, 0];
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(lecteur.lire_bits(32), Ok(0x8000_0001));
        assert_eq!(
            lecteur.lire_bits(33),
            Err(ErreurLecture::NombreDeBitsInvalide { nombre: 33 })
        );
        assert_eq!(lecteur.position_bits(), 32);
    }

    #[test]
    fn lit_un_u32_de_bits_a_un() {
        let donnees = [0xFF; 4];
        assert_eq!(LecteurBits::nouveau(&donnees).lire_u32(), Ok(0xFFFF_FFFF));
    }

    #[test]
    fn l_apercu_n_avance_pas() {
        let donnees = [0x2A];
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(lecteur.apercu_bits(8), Ok(0x2A));
        assert_eq!(lecteur.position_bits(), 0);
        assert_eq!(
            lecteur.apercu_bits(9),
            Err(ErreurLecture::FinDeFichier { bit: 0 })
        );
        assert_eq!(lecteur.position_bits(), 0);
        assert_eq!(lecteur.lire_u8(), Ok(0x2A));
    }

    #[test]
    fn s_aligne_et_se_deplace() {
        let donnees = [0; 4];
        let mut lecteur = LecteurBits::nouveau(&donnees);
        lecteur.sauter_bits(3);
        lecteur.aligner_sur_octet();
        assert_eq!(lecteur.position_bits(), 8);
        lecteur.aligner_sur_octet();
        assert_eq!(lecteur.position_bits(), 8);
        lecteur.placer_a_l_octet(3);
        assert_eq!(lecteur.position_bits(), 24);
        lecteur.sauter_bits(5);
        assert_eq!(lecteur.position_octet(), 3);
        lecteur.sauter_octets(2);
        assert_eq!(lecteur.position_bits(), 45);
        assert_eq!(lecteur.bits_restants(), 0);
    }

    #[test]
    fn lire_zero_bit_rend_zero_meme_au_dela_de_la_fin() {
        assert_eq!(LecteurBits::nouveau(&[]).lire_bits(0), Ok(0));
        let donnees = [0];
        let mut lecteur = LecteurBits::nouveau(&donnees);
        lecteur.sauter_bits(20);
        assert_eq!(lecteur.lire_bits(0), Ok(0));
        assert_eq!(lecteur.position_bits(), 20);
        assert_eq!(lecteur.bits_restants(), 0);
    }

    #[test]
    fn signale_la_fin_des_donnees_avec_la_position() {
        let donnees = [1];
        let mut lecteur = LecteurBits::nouveau(&donnees);
        lecteur.sauter_bits(3);
        assert_eq!(
            lecteur.lire_bits(6),
            Err(ErreurLecture::FinDeFichier { bit: 3 })
        );
        assert_eq!(lecteur.position_bits(), 3);
        // exactement les bits restants : pas d'erreur
        assert_eq!(lecteur.lire_bits(5), Ok(0));
        lecteur.sauter_bits(2);
        assert_eq!(
            lecteur.lire_bits(1),
            Err(ErreurLecture::FinDeFichier { bit: 10 })
        );
    }

    #[test]
    fn les_lectures_typees_signalent_la_fin_des_donnees() {
        let donnees = [0; 3];
        let mut lecteur = LecteurBits::nouveau(&donnees);
        lecteur.sauter_octets(3);
        let fin = || ErreurLecture::FinDeFichier { bit: 24 };
        assert_eq!(lecteur.lire_booleen(), Err(fin()));
        assert_eq!(lecteur.lire_u8(), Err(fin()));
        assert_eq!(lecteur.lire_u16(), Err(fin()));
        assert_eq!(lecteur.lire_u32(), Err(fin()));
        assert_eq!(lecteur.lire_u64(), Err(fin()));
        // les 32 bits de poids faible lus, ceux de poids fort manquent
        let donnees = [0; 4];
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(
            lecteur.lire_u64(),
            Err(ErreurLecture::FinDeFichier { bit: 32 })
        );
    }

    #[test]
    fn lit_une_chaine_fixe_jusqu_au_premier_nul() {
        let donnees = *b"Azula\0xx";
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(lecteur.lire_chaine_fixe(8), Ok("Azula".to_owned()));
        assert_eq!(lecteur.position_octet(), 8);
        let donnees = "héé".as_bytes();
        assert_eq!(
            LecteurBits::nouveau(donnees).lire_chaine_fixe(5),
            Ok("héé".to_owned())
        );
        assert_eq!(
            LecteurBits::nouveau(b"abc").lire_chaine_fixe(4),
            Err(ErreurLecture::FinDeFichier { bit: 24 })
        );
    }

    #[test]
    fn remplace_l_utf8_invalide_comme_java() {
        // octet invalide, puis séquence tronquée (début de « é » sans sa suite)
        let donnees = [b'a', 0xFF, b'b', 0xC3, 0];
        assert_eq!(
            LecteurBits::nouveau(&donnees).lire_chaine_fixe(5),
            Ok("a\u{FFFD}b\u{FFFD}".to_owned())
        );
        assert_eq!(
            LecteurBits::nouveau(&donnees).lire_chaine_8_bits(),
            Ok("a\u{FFFD}b\u{FFFD}".to_owned())
        );
    }

    #[test]
    fn lit_une_chaine_8_bits_terminee_par_un_nul() {
        let donnees = *b"Ella\0Z";
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(lecteur.lire_chaine_8_bits(), Ok("Ella".to_owned()));
        assert_eq!(lecteur.lire_u8(), Ok(b'Z'));
        assert_eq!(
            LecteurBits::nouveau(b"Ell").lire_chaine_8_bits(),
            Err(ErreurLecture::FinDeFichier { bit: 24 })
        );
    }

    #[test]
    fn coupe_une_chaine_8_bits_apres_64_octets() {
        // 70 octets sans nul : la lecture s'arrête au 64e, le suivant reste à lire
        let mut donnees = [b'a'; 70];
        donnees[64] = b'b';
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(lecteur.lire_chaine_8_bits(), Ok("a".repeat(64)));
        assert_eq!(lecteur.position_octet(), 64);
        assert_eq!(lecteur.lire_u8(), Ok(b'b'));
    }

    #[test]
    fn lit_une_chaine_7_bits_terminee_par_un_nul() {
        let donnees = EcrivainBits::default()
            .ecrire(u64::from(b'H'), 7)
            .ecrire(u64::from(b'i'), 7)
            .ecrire(0, 7)
            .octets;
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(lecteur.lire_chaine_7_bits(), Ok("Hi".to_owned()));
        assert_eq!(lecteur.position_bits(), 21);
        let donnees = EcrivainBits::default().ecrire(u64::from(b'H'), 7).octets;
        assert_eq!(
            LecteurBits::nouveau(&donnees).lire_chaine_7_bits(),
            Err(ErreurLecture::FinDeFichier { bit: 7 })
        );
    }

    #[test]
    fn coupe_une_chaine_7_bits_apres_32_caracteres() {
        let mut ecrivain = EcrivainBits::default();
        for _ in 0..32 {
            ecrivain = ecrivain.ecrire(u64::from(b'k'), 7);
        }
        let donnees = ecrivain.ecrire(u64::from(b'z'), 7).octets;
        let mut lecteur = LecteurBits::nouveau(&donnees);
        assert_eq!(lecteur.lire_chaine_7_bits(), Ok("k".repeat(32)));
        assert_eq!(lecteur.position_bits(), 32 * 7);
        assert_eq!(lecteur.lire_bits(7), Ok(u32::from(b'z')));
    }
}
