//! Ce que les fichiers de test de la vitrine et de la page de l'étape P5 (les six bras du métal) partagent : les constantes de la doc de `vitrine` (« Les six bras »), **écrites ici à la main** d'après la fiche
//! `references/etape-p5-valeurs.md` ; le six bras **natif** en face (une `DendriteSix` construite directement par la bibliothèque, jouée par une boucle simple qui suit la règle du mur et des relevés de la doc, jamais par `vitrine`) ;
//! la suite des appels absurdes ; le lancement de Node. Les aides de P4 (`tests/etape_p4_commun` : le métal natif à quatre bras, l'image du métal de `docs/lecture.js` réécrite en Rust, les tirages, la lecture de la page) servent
//! telles quelles.
//!
//! Ce fichier n'est pas un test : il ne contient aucune fonction `#[test]`. Il est gelé avec les tests.
#![allow(dead_code)]

use givre_lab::dendrite::{Domaine, ModeU, Reglages};
use givre_lab::dendrite_six::DendriteSix;
use givre_lab::empreinte::sha256_hex;

/// Les aides de l'étape P4 (qui reprennent celles de V7, D3 et de l'étape 5).
#[path = "../etape_p4_commun/mod.rs"]
pub mod p4;

#[allow(unused_imports)]
pub use p4::{ABSENT, Xorshift, e5, hache_des_champs, hexa, memes_bits, v7};

// ---------------------------------------------------------------------------------------------------------------
// Les constantes de la doc (V-P5-V-01), écrites à la main.
// ---------------------------------------------------------------------------------------------------------------

/// `ε` à six bras, en millionièmes : de 0,02 à 0,0275 (les deux bornes permises).
pub const SIX_EPSILON_MIN: u32 = 20_000;
pub const SIX_EPSILON_MAX: u32 = 27_500;
/// Les réglages du métal de P4, que le six bras reprend : la surfusion, la longueur capillaire, la diffusivité, la largeur d'interface, le pas de grille, le rayon de la graine.
pub const DELTA: f64 = 0.65;
pub const D0: f64 = 0.5;
pub const DIFFUSIVITE: f64 = 1.0;
pub const W0: f64 = 1.0;
pub const DX: f64 = 0.8;
pub const RAYON: f64 = 15.0;
/// Les côtés permis du quart, la limite du mur en pourcentage du côté, la durée et l'intervalle des relevés, en pas.
pub const COTE_MIN: u32 = 128;
pub const COTE_MAX: u32 = 256;
pub const MUR_POURCENT: u32 = 55;
pub const PAS: u32 = 60_000;
pub const RELEVE: u64 = 500;
/// `1/35`, la borne de la raideur à six bras.
pub const EPSILON_BORNE: f64 = 1.0 / 35.0;

/// La borne de pas de la doc de `dendrite_six` (« La stabilité »), `u` joué, recalculée à la main.
pub fn dt_borne_six_a_la_main(r: &Reglages, u_max: f64) -> f64 {
    let ea = if r.epsilon < 0.0 { -r.epsilon } else { r.epsilon };
    let s_max = (r.w0 * r.w0) * ((1.0 - ea) * (1.0 + 35.0 * ea));
    let tau_min = r.tau0 * ((1.0 - ea) * (1.0 - ea));
    let dx2 = r.dx * r.dx;
    let dt_phi = (2.0 * tau_min) / ((8.0 * s_max) / dx2 + 2.0 + (1.54 * r.lambda) * u_max);
    0.5 * dt_phi.min(1.0 / ((4.0 * r.d) / dx2 + r.lambda / (4.0 * tau_min)))
}

/// Les réglages de la doc pour `epsilon_ppm` : `epsilon = epsilon_ppm / 10⁶`, `depuis_capillarite(1, 0,5, 1, ε, 0,8, 1)`, puis `dt` = la borne de P5 pour `Δ = 0,65`, `u` joué.
pub fn reglages_six_de(epsilon_ppm: u32) -> Reglages {
    let epsilon = f64::from(epsilon_ppm) / 1_000_000.0;
    let mut r = Reglages::depuis_capillarite(W0, D0, DIFFUSIVITE, epsilon, DX, 1.0);
    r.dt = dt_borne_six_a_la_main(&r, DELTA);
    r
}

/// La limite du mur de la doc : `⌊cote · 55 / 100⌋ × 0,8`.
pub fn limite_de(cote: u32) -> f64 {
    f64::from(cote * MUR_POURCENT / 100) * DX
}

/// Un relevé : le temps et les deux pointes.
#[derive(Clone, Copy, Debug)]
pub struct Releve {
    pub temps: f64,
    pub axe: Option<f64>,
    pub oblique: Option<f64>,
}

/// Le six bras natif : la dendrite, la limite, les deux derniers relevés et la divergence, joués par une boucle d'un pas à la fois qui suit la doc mot pour mot.
#[derive(Clone)]
pub struct SixNatif {
    pub dendrite: DendriteSix,
    pub cote: u32,
    pub limite: f64,
    pub avant: Option<Releve>,
    pub dernier: Releve,
    pub diverge: bool,
}

fn relever(d: &DendriteSix) -> Releve {
    Releve { temps: d.temps(), axe: d.position_pointe(), oblique: d.pointe_oblique() }
}

/// La vitesse d'une pointe entre deux relevés, ou `NaN`.
pub fn vitesse(avant: Option<(f64, Option<f64>)>, apres: (f64, Option<f64>)) -> f64 {
    match (avant, apres) {
        (Some((ta, Some(a))), (tb, Some(b))) => {
            let v = (b - a) / (tb - ta);
            if v.is_finite() { v } else { f64::NAN }
        }
        _ => f64::NAN,
    }
}

impl SixNatif {
    /// Le six bras au pas 0 : la graine ronde (`Domaine::Quart`, `Δ`, rayon 15, `u` joué) et le relevé du pas 0.
    pub fn new(epsilon_ppm: u32, cote: u32) -> SixNatif {
        let dendrite = DendriteSix::graine_ronde(
            reglages_six_de(epsilon_ppm),
            cote as usize,
            Domaine::Quart,
            DELTA,
            RAYON,
            ModeU::Joue,
        )
        .expect("une graine valide");
        let dernier = relever(&dendrite);
        SixNatif { dendrite, cote, limite: limite_de(cote), avant: None, dernier, diverge: false }
    }

    /// Au mur : pas de pointe d'axe, ou la pointe d'axe à la limite ou au-delà.
    pub fn au_mur(&self) -> bool {
        match self.dendrite.position_pointe() {
            None => true,
            Some(x) => x >= self.limite,
        }
    }

    /// Joue au plus `n` pas (et jamais au-delà de la durée), en vérifiant avant chaque pas le mur et la divergence ; relève les deux pointes après chaque pas qui porte le compte à un multiple de 500. Rend les pas joués.
    pub fn avancer(&mut self, n: u32) -> u32 {
        let mut joues = 0;
        while joues < n && self.dendrite.pas_faits() < u64::from(PAS) {
            if self.diverge || self.au_mur() {
                break;
            }
            if self.dendrite.avancer(1).is_err() {
                self.diverge = true;
                break;
            }
            joues += 1;
            if self.dendrite.pas_faits().is_multiple_of(RELEVE) {
                self.avant = Some(self.dernier);
                self.dernier = relever(&self.dendrite);
            }
        }
        joues
    }

    /// Les onze mesures de la doc (« Les mesures du six bras »), `NaN` quand elles n'existent pas.
    pub fn mesures(&self) -> [f64; 11] {
        let d = &self.dendrite;
        let ou_nan = |x: Option<f64>| x.unwrap_or(f64::NAN);
        [
            ou_nan(d.position_pointe()),
            d.temps(),
            if self.au_mur() { 1.0 } else { 0.0 },
            if self.diverge { 1.0 } else { 0.0 },
            ou_nan(d.pointe_oblique()),
            ou_nan(d.ecart_des_bras()),
            self.dernier.temps,
            ou_nan(self.dernier.axe),
            ou_nan(self.dernier.oblique),
            vitesse(self.avant.map(|r| (r.temps, r.axe)), (self.dernier.temps, self.dernier.axe)),
            vitesse(self.avant.map(|r| (r.temps, r.oblique)), (self.dernier.temps, self.dernier.oblique)),
        ]
    }

    /// Les quatorze réglages de la doc (« Les réglages du six bras »).
    pub fn reglages(&self) -> [f64; 14] {
        let r = self.dendrite.reglages();
        [
            r.epsilon,
            DELTA,
            D0,
            r.d,
            r.w0,
            r.lambda,
            r.tau0,
            r.dx,
            r.dt,
            RAYON,
            f64::from(self.cote),
            self.limite,
            f64::from(PAS),
            RELEVE as f64,
        ]
    }

    /// Le nombre de cases du quart où `φ > 0`, et celui de la ligne 0.
    pub fn sites_et_rayon(&self) -> (u32, u32) {
        let n = self.cote as usize;
        let phi = self.dendrite.phi();
        (phi.iter().filter(|p| **p > 0.0).count() as u32, phi[..n].iter().filter(|p| **p > 0.0).count() as u32)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Node.
// ---------------------------------------------------------------------------------------------------------------

/// Lance un script de `tests/etape_p5/` avec ces arguments.
pub fn lancer_le_script(script: &str, arguments: &[&str]) -> std::process::Output {
    std::process::Command::new("node")
        .arg(p4::racine().join("tests").join("etape_p5").join(script))
        .args(arguments)
        .output()
        .unwrap_or_else(|erreur| panic!("le lancement de Node échoue : {erreur}"))
}

// ---------------------------------------------------------------------------------------------------------------
// Les appels absurdes (V-P5-V-09) : la suite de `tests/etape_p5/six-absurde.mjs`, rejouée sur le code natif.
// ---------------------------------------------------------------------------------------------------------------

/// Une des seize valeurs absurdes du script (si `tirer(19) < 16`), sinon un `u32` tiré.
pub fn argument(x: &mut Xorshift) -> u32 {
    const VALEURS: [u32; 16] = [0, 1, 2, 5, 13, 14, 127, 128, 129, 256, 257, 19_999, 20_000, 27_500, 27_501, u32::MAX];
    let r = x.tirer(19) as usize;
    if r < VALEURS.len() { VALEURS[r] } else { x.suivant() }
}

/// Ce que `six-absurde.mjs` doit écrire : la même suite de 500 tours rejouée sur les fonctions **natives** de la vitrine (dans l'ordre où le script tire ses nombres), chaque nombre rendu écrit comme le script l'écrit (un `u32` en
/// décimal, un `f64` par `hexa`), puis `appels`, `exceptions=0` et le SHA-256 de la suite. Ce n'est pas un test de justesse des valeurs : c'est le module contre le code natif, sur des appels absurdes, sans panique. **Prend l'état
/// global de la vitrine** : l'appelant tient le verrou de son fichier.
pub fn attendu_de_l_absurde() -> String {
    use givre_lab::vitrine::*;
    let mut x = Xorshift(2_463_534_242);
    let mut journal: Vec<(bool, u32, f64)> = Vec::new();
    for _ in 0..500 {
        match x.tirer(12) {
            0 | 1 => {
                let e = [20_000, 25_000, 27_500, argument(&mut x)][x.tirer(4) as usize];
                let c = [128, 129, argument(&mut x)][x.tirer(3) as usize];
                journal.push((true, givre_six_demarrer(e, c), 0.0));
            }
            2 => journal.push((true, givre_avancer(x.tirer(6)), 0.0)),
            3 => {
                journal.push((false, 0, givre_six_reglage(argument(&mut x))));
                journal.push((false, 0, givre_metal_reglage(argument(&mut x))));
            }
            4 => {
                journal.push((false, 0, givre_six_mesure(argument(&mut x))));
                journal.push((false, 0, givre_metal_mesure(argument(&mut x))));
            }
            5 => {
                let champ = argument(&mut x);
                let i = argument(&mut x);
                journal.push((false, 0, givre_six_case(champ, i)));
                journal.push((false, 0, givre_metal_case(champ, i)));
            }
            6 => {
                let e = [50_000, 20_000, argument(&mut x)][x.tirer(3) as usize];
                journal.push((true, givre_metal_demarrer(e, 128), 0.0));
            }
            7 => {
                let modele = [0, 1, 2, 8, u32::MAX][x.tirer(5) as usize];
                let graine = argument(&mut x);
                journal.push((true, givre_demarrer(modele, graine), 0.0));
            }
            8 => {
                journal.push((true, givre_temps(), 0.0));
                journal.push((true, givre_duree(), 0.0));
                journal.push((true, givre_sites(), 0.0));
                journal.push((true, givre_rayon(), 0.0));
            }
            9 => {
                journal.push((false, 0, givre_compacite()));
                let px = argument(&mut x);
                let py = argument(&mut x);
                journal.push((true, givre_pixel(px, py), 0.0));
                journal.push((true, givre_largeur(), 0.0));
                journal.push((true, givre_empreinte_mot(x.tirer(10)), 0.0));
            }
            10 => {
                let a = argument(&mut x);
                let cote = [2, 64, a][x.tirer(3) as usize];
                journal.push((true, givre_nette_preparer(cote, 1), 0.0));
                journal.push((true, givre_mesurer(), 0.0));
                journal.push((false, 0, givre_dimension()));
            }
            _ => {
                if x.tirer(3) == 0 {
                    journal.push((true, givre_neige_demarrer(0, 400_000, 1_300_000, 3000, 70_000), 0.0));
                }
                journal.push((true, givre_neige_masses_preparer(), 0.0));
                journal.push((true, givre_neige_masse(argument(&mut x)), 0.0));
                journal.push((true, givre_neige_mesure(argument(&mut x)), 0.0));
            }
        }
    }
    let rendus: Vec<String> =
        journal.iter().map(|(entier, v, f)| if *entier { v.to_string() } else { hexa(*f) }).collect();
    format!("appels={}\nexceptions=0\nhache={}\n", rendus.len(), sha256_hex(rendus.join(",").as_bytes()))
}
