//! Écrivain de bits des tests, pour fabriquer des données à lire.

/// Table Huffman des codes d'objets, recopiée à part de celle du décodeur : symbole, code
/// (bit de poids fort d'abord), longueur.
pub const CODES_HUFFMAN: [(char, u32, u32); 37] = [
    ('0', 0b11111011, 8),
    (' ', 0b10, 2),
    ('1', 0b1111100, 7),
    ('2', 0b001100, 6),
    ('3', 0b1101101, 7),
    ('4', 0b11111010, 8),
    ('5', 0b00010110, 8),
    ('6', 0b1101111, 7),
    ('7', 0b01111, 5),
    ('8', 0b000100, 6),
    ('9', 0b01110, 5),
    ('a', 0b11110, 5),
    ('b', 0b0101, 4),
    ('c', 0b01000, 5),
    ('d', 0b110001, 6),
    ('e', 0b110000, 6),
    ('f', 0b010011, 6),
    ('g', 0b11010, 5),
    ('h', 0b00011, 5),
    ('i', 0b1111110, 7),
    ('j', 0b000101110, 9),
    ('k', 0b010010, 6),
    ('l', 0b11101, 5),
    ('m', 0b01101, 5),
    ('n', 0b001101, 6),
    ('o', 0b1111111, 7),
    ('p', 0b11001, 5),
    ('q', 0b11011001, 8),
    ('r', 0b11100, 5),
    ('s', 0b0010, 4),
    ('t', 0b01100, 5),
    ('u', 0b00001, 5),
    ('v', 0b1101110, 7),
    ('w', 0b00000, 5),
    ('x', 0b00111, 5),
    ('y', 0b0001010, 7),
    ('z', 0b11011000, 8),
];

/// Écrit des bits à la suite, dans des octets remplis par le bit de poids faible d'abord.
#[derive(Default)]
pub struct EcrivainBits {
    pub octets: Vec<u8>,
    utilises: u32,
}

impl EcrivainBits {
    /// Écrit les `nombre` bits de poids faible de `valeur`, bit de poids faible d'abord.
    pub fn ecrire(mut self, valeur: u64, nombre: u32) -> EcrivainBits {
        for i in 0..nombre {
            self = self.bit((valeur >> i) & 1);
        }
        self
    }

    /// Écrit un code Huffman de `longueur` bits, bit de poids fort d'abord (comme le jeu).
    pub fn ecrire_poids_fort_d_abord(mut self, code: u32, longueur: u32) -> EcrivainBits {
        for i in (0..longueur).rev() {
            self = self.bit(u64::from((code >> i) & 1));
        }
        self
    }

    /// Écrit le texte en codes Huffman, tel quel (sans compléter à 4 caractères).
    pub fn ecrire_code(self, texte: &str) -> EcrivainBits {
        texte.chars().fold(self, |ecrivain, symbole| {
            let &(_, code, longueur) = CODES_HUFFMAN
                .iter()
                .find(|(s, _, _)| *s == symbole)
                .unwrap();
            ecrivain.ecrire_poids_fort_d_abord(code, longueur)
        })
    }

    /// Écrit une chaîne UTF-8 en octets, suivie d'un nul.
    pub fn ecrire_chaine_8_bits(self, texte: &str) -> EcrivainBits {
        texte
            .bytes()
            .chain([0])
            .fold(self, |ecrivain, octet| ecrivain.ecrire(u64::from(octet), 8))
    }

    /// Écrit une chaîne ASCII en caractères de 7 bits, suivie d'un nul.
    pub fn ecrire_chaine_7_bits(self, texte: &str) -> EcrivainBits {
        texte
            .bytes()
            .chain([0])
            .fold(self, |ecrivain, octet| ecrivain.ecrire(u64::from(octet), 7))
    }

    fn bit(mut self, bit: u64) -> EcrivainBits {
        if self.utilises == 0 {
            self.octets.push(0);
        }
        *self.octets.last_mut().unwrap() |= (bit as u8) << self.utilises;
        self.utilises = (self.utilises + 1) % 8;
        self
    }
}
