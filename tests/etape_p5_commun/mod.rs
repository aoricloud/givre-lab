//! Les aides communes des tests du cœur de l'étape P5 (la dendrite à six bras, `src/dendrite_six.rs`) : le simulateur NAÏF à six bras (le schéma de la doc du module en boucles simples, une case à la fois, **récrit ici en entier**,
//! constantes comprises), ses fautes volontaires, la borne du pas à la main, la pointe du bras à 60° à la main, les miroirs et la transposition, les fronts droits. Les aides de P2 (`tests/etape_p2_commun`) servent telles quelles pour
//! ce qui est commun aux deux étapes : la graine ronde à la main, les départs tirés à huit symétries, le congruentiel, les vitesses exactes du front de P1, et le naïf **de P2** (pour l'ancre `ε = 0`).
//!
//! Ce fichier n'est pas un test : il ne contient aucune fonction `#[test]`. Il est gelé avec les tests.
#![allow(dead_code)]

use givre_lab::dendrite::{Domaine, ModeU, Reglages};
use givre_lab::dendrite_six::DendriteSix;

/// Les aides de l'étape P2.
#[path = "../etape_p2_commun/mod.rs"]
pub mod p2;

pub use p2::{Etat, Lcg, bits};

/// Le seuil de la garde de la doc (`|∇φ|² < 1e-24`).
pub const GARDE: f64 = 1e-24;
/// La borne de l'anisotropie d'ordre 6 de la doc (`|ε| < 1/35`).
pub const EPSILON_BORNE: f64 = 1.0 / 35.0;

/// `√3/2`, calculé ici (la doc écrit le flottant `0.8660254037844386`).
pub fn sin_60() -> f64 {
    3.0_f64.sqrt() * 0.5
}

/// Les fautes volontaires du naïf à six bras (voir `etape_p5_fautes.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Faute {
    /// `ε` change de signe partout : le cristal est tourné de 30°.
    SigneAnisotropie,
    /// la face `y` jouée avec `(e, k12)` comme la face `x` (le signe de la transposition oublié).
    FaceYMemeSigne,
    /// `ac` (le `a(n)` du centre) calculé avec `-e`.
    CentreSigneFaux,
    /// le terme croisé de l'ordre 4 (celui de P2) : `b = (16 e (t (s - t))) / (r r)`.
    CroiseDeQuatreBras,
    /// le terme croisé de signe contraire : `a (a - b)`.
    CroiseSigneFaux,
    /// `+ 10 s t` au lieu de `- 10 s t` dans le terme croisé.
    DixPositif,
    /// `6 e` au lieu de `12 e` devant le terme croisé.
    SixPourDouze,
    /// les termes croisés oubliés : `H6 = a a`.
    TermesCroisesOublies,
    /// `ε` sur `W` mais pas sur `τ` : `dφ = r0 · rate`.
    TauSansAnisotropie,
    /// le seuil de la garde `1e-12` au lieu de `1e-24`.
    GardeSeuilFaux,
    /// `C6` écrit en chaîne `((s³ - 15 s² t) + 15 s t²) - t³` au lieu des deux différences de la doc.
    CubeEnChaine,
    /// la somme des quatre voisines de `u` en chaîne `((e + o) + n) + s`.
    SansPairesU,
    /// le gradient transverse en chaîne `((a + b) - c) - d`.
    SansPairesGt,
}

pub const TOUTES_LES_FAUTES: [Faute; 13] = [
    Faute::SigneAnisotropie,
    Faute::FaceYMemeSigne,
    Faute::CentreSigneFaux,
    Faute::CroiseDeQuatreBras,
    Faute::CroiseSigneFaux,
    Faute::DixPositif,
    Faute::SixPourDouze,
    Faute::TermesCroisesOublies,
    Faute::TauSansAnisotropie,
    Faute::GardeSeuilFaux,
    Faute::CubeEnChaine,
    Faute::SansPairesU,
    Faute::SansPairesGt,
];

/// La borne de pas de la doc (« La stabilité »), recalculée à la main : `0,5 min(dt_phi, dt_u)` (`dt_u` seulement si `u` est joué), avec `|ε|` et `35`.
pub fn dt_borne_six_a_la_main(r: &Reglages, u_max: f64, mode: ModeU) -> f64 {
    let ea = if r.epsilon < 0.0 { -r.epsilon } else { r.epsilon };
    let s_max = (r.w0 * r.w0) * ((1.0 - ea) * (1.0 + 35.0 * ea));
    let tau_min = r.tau0 * ((1.0 - ea) * (1.0 - ea));
    let dx2 = r.dx * r.dx;
    let dt_phi = (2.0 * tau_min) / ((8.0 * s_max) / dx2 + 2.0 + (1.54 * r.lambda) * u_max);
    let m =
        if mode == ModeU::Joue { dt_phi.min(1.0 / ((4.0 * r.d) / dx2 + r.lambda / (4.0 * tau_min))) } else { dt_phi };
    0.5 * m
}

/// Le pas de temps des cas : la borne de la doc, après avoir vérifié que `dt_borne_six` rend bien celle-là **au bit près** : une borne fausse fait ÉCHOUER le cas au lieu de le faire tourner sans fin.
pub fn pas_de_temps_six(r: &Reglages, u_max: f64, mode: ModeU) -> f64 {
    let attendu = dt_borne_six_a_la_main(r, u_max, mode);
    let rendu = givre_lab::dendrite_six::dt_borne_six(r, u_max, mode);
    assert_eq!(rendu.to_bits(), attendu.to_bits(), "dt_borne_six() rend {rendu:e}, la doc attend {attendu:e}");
    attendu
}

/// Le cube `C6` de la doc, à la main.
pub fn c6_naif(s: f64, t: f64, faute: Option<Faute>) -> f64 {
    if faute == Some(Faute::CubeEnChaine) {
        return ((((s * s) * s) - 15.0 * ((s * s) * t)) + 15.0 * (s * (t * t))) - ((t * t) * t);
    }
    let cubes = ((s * s) * s) - ((t * t) * t);
    let mixte = (15.0 * (s * t)) * (t - s);
    cubes + mixte
}

/// Le naïf à six bras : le schéma de la doc, une boucle par case, un tableau par champ. `n` est le côté ; les voisines hors de la grille sont les cases du bord par miroir. Rend l'état après `pas` pas, avec la faute éventuelle.
pub fn naif_six(r: &Reglages, n: usize, phi0: &[f64], u0: &[f64], mode: ModeU, pas: u64, faute: Option<Faute>) -> Etat {
    let e = if faute == Some(Faute::SigneAnisotropie) { -r.epsilon } else { r.epsilon };
    let k12 = if faute == Some(Faute::SixPourDouze) { 6.0 * e } else { 12.0 * e };
    let garde = if faute == Some(Faute::GardeSeuilFaux) { 1e-12 } else { GARDE };
    let ig = 1.0 / r.dx;
    let ig2 = 0.5 * ig;
    let ig4 = 0.25 * ig;
    let w2 = r.w0 * r.w0;
    let r0 = r.dt / r.tau0;
    let c_u = (r.d * r.dt) / (r.dx * r.dx);
    let joue = mode == ModeU::Joue;
    let ni = n as isize;
    let lire = |t: &[f64], i: isize, j: isize| -> f64 { t[(i.clamp(0, ni - 1) * ni + j.clamp(0, ni - 1)) as usize] };
    // H6(s, t, e, k) de la doc
    let h6 = |s: f64, t: f64, e: f64, k: f64| -> f64 {
        let somme = s + t;
        if somme < garde {
            return 1.0;
        }
        let r3 = (somme * somme) * somme;
        let a = 1.0 + (e * c6_naif(s, t, faute)) / r3;
        if faute == Some(Faute::TermesCroisesOublies) {
            return a * a;
        }
        let b = if faute == Some(Faute::CroiseDeQuatreBras) {
            ((16.0 * e) * (t * (s - t))) / (somme * somme)
        } else if faute == Some(Faute::DixPositif) {
            (k * (t * ((3.0 * ((s * s) + (t * t))) + (10.0 * (s * t))))) / r3
        } else {
            (k * (t * ((3.0 * ((s * s) + (t * t))) - (10.0 * (s * t))))) / r3
        };
        if faute == Some(Faute::CroiseSigneFaux) { a * (a - b) } else { a * (a + b) }
    };
    let mut phi = phi0.to_vec();
    let mut u = u0.to_vec();
    for _ in 0..pas {
        let mut nphi = phi.clone();
        let mut nu = u.clone();
        for i in 0..ni {
            for j in 0..ni {
                let lp = |a: isize, b: isize| lire(&phi, a, b);
                let fx = |a: isize, b: isize| -> f64 {
                    let gt = if faute == Some(Faute::SansPairesGt) {
                        (((lp(a + 1, b) + lp(a + 1, b + 1)) - lp(a - 1, b)) - lp(a - 1, b + 1)) * ig4
                    } else {
                        ((lp(a + 1, b) + lp(a + 1, b + 1)) - (lp(a - 1, b) + lp(a - 1, b + 1))) * ig4
                    };
                    let gn = (lp(a, b + 1) - lp(a, b)) * ig;
                    (w2 * h6(gn * gn, gt * gt, e, k12)) * gn
                };
                let fy = |a: isize, b: isize| -> f64 {
                    let gt = if faute == Some(Faute::SansPairesGt) {
                        (((lp(a, b + 1) + lp(a + 1, b + 1)) - lp(a, b - 1)) - lp(a + 1, b - 1)) * ig4
                    } else {
                        ((lp(a, b + 1) + lp(a + 1, b + 1)) - (lp(a, b - 1) + lp(a + 1, b - 1))) * ig4
                    };
                    let gn = (lp(a + 1, b) - lp(a, b)) * ig;
                    if faute == Some(Faute::FaceYMemeSigne) {
                        (w2 * h6(gn * gn, gt * gt, e, k12)) * gn
                    } else {
                        (w2 * h6(gn * gn, gt * gt, -e, -k12)) * gn
                    }
                };
                let ph = lp(i, j);
                let dxx = fx(i, j) - fx(i, j - 1);
                let dyy = fy(i, j) - fy(i - 1, j);
                let div = (dxx + dyy) * ig;
                let gxc = (lp(i, j + 1) - lp(i, j - 1)) * ig2;
                let gyc = (lp(i + 1, j) - lp(i - 1, j)) * ig2;
                let (p, q) = (gxc * gxc, gyc * gyc);
                let rs = p + q;
                let ec = if faute == Some(Faute::CentreSigneFaux) { -e } else { e };
                let ac = if rs < garde { 1.0 } else { 1.0 + (ec * c6_naif(p, q, faute)) / ((rs * rs) * rs) };
                let f = ph - (ph * ph) * ph;
                let qq = 1.0 - ph * ph;
                let k = (i * ni + j) as usize;
                let g = (r.lambda * u[k]) * (qq * qq);
                let rate = div + (f - g);
                let dphi = if faute == Some(Faute::TauSansAnisotropie) { r0 * rate } else { (r0 * rate) / (ac * ac) };
                nphi[k] = ph + dphi;
                if joue {
                    let (est, ouest) = (lire(&u, i, j + 1), lire(&u, i, j - 1));
                    let (nord, sud) = (lire(&u, i - 1, j), lire(&u, i + 1, j));
                    let lap = if faute == Some(Faute::SansPairesU) {
                        (((est + ouest) + sud) + nord) - 4.0 * u[k]
                    } else {
                        ((est + ouest) + (sud + nord)) - 4.0 * u[k]
                    };
                    nu[k] = u[k] + (c_u * lap + 0.5 * dphi);
                }
            }
        }
        phi = nphi;
        u = nu;
    }
    Etat { phi, u }
}

/// Fait tourner la bibliothèque à six bras : l'état après `pas` pas.
pub fn simuler_six(r: &Reglages, n: usize, domaine: Domaine, phi: &[f64], u: &[f64], mode: ModeU, pas: u64) -> Etat {
    let mut d = DendriteSix::new(*r, n, domaine, phi, u, mode).expect("départ valide");
    d.avancer(pas).expect("pas");
    Etat { phi: d.phi().to_vec(), u: d.u().to_vec() }
}

/// Le moteur d'un cas : la bibliothèque, ou le naïf avec une faute éventuelle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moteur {
    Lib,
    Naif(Option<Faute>),
}

#[allow(clippy::too_many_arguments)]
pub fn simuler(m: Moteur, r: &Reglages, n: usize, dom: Domaine, phi: &[f64], u: &[f64], mode: ModeU, pas: u64) -> Etat {
    match m {
        Moteur::Lib => simuler_six(r, n, dom, phi, u, mode, pas),
        Moteur::Naif(f) => naif_six(r, n, phi, u, mode, pas, f),
    }
}

/// La pointe du bras à 60° de la doc (« Les deux pointes »), à la main sur un quart de côté `n` : `φ` au point `k` du rayon par l'interpolation de la doc, le premier `k` avec `v_k > 0` et `v_{k+1} <= 0`.
pub fn pointe_oblique_naive(n: usize, phi: &[f64], dx: f64) -> Option<f64> {
    let s60 = sin_60();
    let valeur = |k: u64| -> Option<f64> {
        let c = k as f64 * 0.5;
        let fj = c * 0.5 - 0.5;
        let fi = c * s60 - 0.5;
        let (j0, i0) = (fj.floor(), fi.floor());
        let (tj, ti) = (fj - j0, fi - i0);
        let (jb, ib) = (j0 as i64 + 1, i0 as i64 + 1);
        if jb > n as i64 - 1 || ib > n as i64 - 1 {
            return None;
        }
        let (ja, ia) = ((j0 as i64).max(0) as usize, (i0 as i64).max(0) as usize);
        let (jb, ib) = (jb as usize, ib as usize);
        let bas = phi[ia * n + ja] + tj * (phi[ia * n + jb] - phi[ia * n + ja]);
        let haut = phi[ib * n + ja] + tj * (phi[ib * n + jb] - phi[ib * n + ja]);
        Some(bas + ti * (haut - bas))
    };
    let mut k = 0;
    loop {
        let v = valeur(k)?;
        let w = valeur(k + 1)?;
        if v > 0.0 && w <= 0.0 {
            return Some((k as f64 * 0.5 + 0.5 * (v / (v - w))) * dx);
        }
        k += 1;
    }
}

/// Le transposé d'un champ `n × n` (`x ↔ y`).
pub fn transposer(n: usize, c: &[f64]) -> Vec<f64> {
    let mut t = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            t[j * n + i] = c[i * n + j];
        }
    }
    t
}

/// Le nombre de cases dont le flottant diffère (au bit) de son image par chacun des deux miroirs et par leur composée : `[est-ouest, nord-sud, rotation de 180°]`.
pub fn defauts_des_miroirs(n: usize, c: &[f64]) -> [usize; 3] {
    let mut d = [0; 3];
    for i in 0..n {
        for j in 0..n {
            let ici = c[i * n + j].to_bits();
            for (k, (gi, gj)) in [(i, n - 1 - j), (n - 1 - i, j), (n - 1 - i, n - 1 - j)].into_iter().enumerate() {
                if c[gi * n + gj].to_bits() != ici {
                    d[k] += 1;
                }
            }
        }
    }
    d
}

/// Le nombre de cases qui diffèrent (au bit) de leur image par la transposition.
pub fn defauts_de_la_transposition(n: usize, c: &[f64]) -> usize {
    let t = transposer(n, c);
    (0..n * n).filter(|&k| t[k].to_bits() != c[k].to_bits()).count()
}

/// Les réglages des tests de symétrie : `W0 = 1,1`, `tau0 = 1,3`, `lambda = 1,2`, `D = 0,8`, `dx = 0,6`, `u` joué, `dt` la borne de la doc pour `U = 1`.
pub fn reglages_de_symetrie(epsilon: f64) -> Reglages {
    let mut r = Reglages { w0: 1.1, tau0: 1.3, lambda: 1.2, d: 0.8, epsilon, dx: 0.6, dt: 1.0 };
    r.dt = pas_de_temps_six(&r, 1.0, ModeU::Joue);
    r
}

/// Pour une faute (ou `None`) : `(miroirs perdus, transposition perdue)` sur huit couples (`n` = 8 ou 9, sel 1 à 4), le naïf joué depuis un départ tiré à huit symétries (`p2::depart_symetrique`), `ε = 0,02`, aux points 1, 2, 3, 10 et
/// 100 pas. « Miroirs perdus » : au moins une case de `φ` ou de `u` diffère de l'une de ses trois images. « Transposition perdue » : l'état joué avec `−ε` n'est pas, au bit près, le transposé de l'état joué avec `ε` (le départ est
/// son propre transposé).
pub fn symetries_perdues(faute: Option<Faute>) -> (Vec<bool>, Vec<bool>) {
    let plus = reglages_de_symetrie(0.02);
    let moins = Reglages { epsilon: -0.02, ..plus };
    let (mut miroirs, mut transposition) = (Vec::new(), Vec::new());
    for n in [8_usize, 9] {
        for sel in 1..=4_u64 {
            let (phi, u) = p2::depart_symetrique(n, sel);
            let (mut m, mut t) = (false, false);
            for pas in [1_u64, 2, 3, 10, 100] {
                let a = naif_six(&plus, n, &phi, &u, ModeU::Joue, pas, faute);
                let b = naif_six(&moins, n, &phi, &u, ModeU::Joue, pas, faute);
                m |= defauts_des_miroirs(n, &a.phi).iter().sum::<usize>()
                    + defauts_des_miroirs(n, &a.u).iter().sum::<usize>()
                    > 0;
                t |= bits(&transposer(n, &a.phi)) != bits(&b.phi) || bits(&transposer(n, &a.u)) != bits(&b.u);
            }
            miroirs.push(m);
            transposition.push(t);
        }
    }
    (miroirs, transposition)
}

/// Les trois petits cas de comparaison bit à bit : `(réglages, n, domaine, φ, u, mode, pas)`.
type CasDeBits = (Reglages, usize, Domaine, Vec<f64>, Vec<f64>, ModeU, u64);

pub fn cas_de_bits() -> Vec<CasDeBits> {
    let mut cas = Vec::new();
    // alpha : un départ tiré, domaine entier, u joué, 25 pas
    let mut g = Lcg(7);
    let (phi, u): (Vec<f64>, Vec<f64>) =
        ((0..100).map(|_| g.entre(-1.0, 1.0)).collect(), (0..100).map(|_| g.entre(-1.0, 0.2)).collect());
    let umax = u.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    let base = Reglages::depuis_capillarite(1.2, 0.7, 0.9, 0.02, 0.5, 1.0);
    let dt = 0.7 * pas_de_temps_six(&base, umax, ModeU::Joue);
    cas.push((Reglages { dt, ..base }, 10, Domaine::Entier, phi, u, ModeU::Joue, 25));
    // beta : la graine ronde au coin d'un quart (des zones exactement plates), 150 pas
    let base = Reglages::depuis_capillarite(1.0, 0.5, 1.0, 0.025, 0.8, 1.0);
    let dt = pas_de_temps_six(&base, 0.65, ModeU::Joue);
    let (phi, u) = p2::graine_ronde_naive(&base, 16, Domaine::Quart, 0.65, 5.0);
    cas.push((Reglages { dt, ..base }, 16, Domaine::Quart, phi, u, ModeU::Joue, 150));
    // gamma : un gradient minuscule (`|∇φ|²` entre 1e-24 et 1e-12 : sous le seuil faux, au-dessus du vrai), `u` gelé, 30 pas
    let (phi, u): (Vec<f64>, Vec<f64>) =
        ((0..144).map(|k| -1.0 + 1e-8 * (1 + (k / 12) * 3 + (k % 12) * 7) as f64).collect(), vec![-0.3; 144]);
    let base = Reglages::depuis_capillarite(1.0, 0.5, 1.0, -0.02, 0.8, 1.0);
    let dt = pas_de_temps_six(&base, 0.3, ModeU::Gele);
    cas.push((Reglages { dt, ..base }, 12, Domaine::Entier, phi, u, ModeU::Gele, 30));
    cas
}

/// Vrai si le naïf avec cette faute donne, sur au moins un des trois petits cas, des bits différents de ceux de la bibliothèque.
pub fn bits_differents(faute: Option<Faute>) -> bool {
    cas_de_bits().iter().any(|(r, n, dom, phi, u, mode, pas)| {
        let a = simuler_six(r, *n, *dom, phi, u, *mode, *pas);
        let b = naif_six(r, *n, phi, u, *mode, *pas, faute);
        bits(&a.phi) != bits(&b.phi) || bits(&a.u) != bits(&b.u)
    })
}

/// Un front droit de normale `x` (`direction = 0` : toutes les lignes égales, `a = 1 + ε`) ou de normale `y` (`direction = 1` : toutes les colonnes égales, `a = 1 − ε`). Les réglages : `W0 = 1,25`, `tau0 = 2`, `D = 1`, `epsilon`,
/// `lambda`, `u = -Delta` gelé, `Delta = lambda_delta / lambda`, domaine ENTIER de côté `largeur / dx` cases ; le pas de temps est la borne de la doc. Le front part sur le profil de repos `φ = -tanh(s / (sqrt 2 W))` avec
/// `W = W0 (1 ± epsilon)`, `s` la distance au front (en `6`) le long de la normale. La vitesse est mesurée entre `t_a` et `t_a + T`, `T = max(t_a, 1,5 / v_exacte)`, sur la ligne (ou la colonne) `n/2`, par l'interpolation de la pointe
/// (`p2::position_ligne`). Rend `(v mesurée / v_exacte - 1, tout l'état invariant le long du front au bit près)`, `v_exacte = c_exact(lambda_delta) W0 / (tau0 (1 ± epsilon))` (la vitesse EXACTE du front poussé de P1, `p2::c_exact`).
#[allow(clippy::too_many_arguments)]
pub fn front_droit_six(
    m: Moteur,
    epsilon: f64,
    dx: f64,
    largeur: f64,
    t_a: f64,
    lambda: f64,
    lambda_delta: f64,
    direction: u8,
) -> (f64, bool) {
    let (w0, tau0, d) = (1.25, 2.0, 1.0);
    let delta = lambda_delta / lambda;
    let n = (largeur / dx).round() as usize;
    let signe = if direction == 0 { 1.0 } else { -1.0 };
    let w = w0 * (1.0 + signe * epsilon);
    let v_exacte = p2::c_exact(lambda_delta) * w0 / (tau0 * (1.0 + signe * epsilon));
    let mut r = Reglages { w0, tau0, lambda, d, epsilon, dx, dt: 1.0 };
    r.dt = pas_de_temps_six(&r, delta, ModeU::Gele);
    let mut phi = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            let k = if direction == 0 { j } else { i };
            let s = (k as f64 + 0.5) * dx - 6.0;
            phi[i * n + j] = -(s / (w * 2f64.sqrt())).tanh();
        }
    }
    let u = vec![-delta; n * n];
    let duree = (1.5 / v_exacte).max(t_a);
    let pas_a = (t_a / r.dt).round() as u64;
    let pas_b = ((t_a + duree) / r.dt).round() as u64;
    let a = simuler(m, &r, n, Domaine::Entier, &phi, &u, ModeU::Gele, pas_a);
    let b = simuler(m, &r, n, Domaine::Entier, &phi, &u, ModeU::Gele, pas_b);
    let coupe = |e: &Etat| -> Vec<f64> {
        if direction == 0 {
            e.phi[(n / 2) * n..(n / 2) * n + n].to_vec()
        } else {
            (0..n).map(|i| e.phi[i * n + n / 2]).collect()
        }
    };
    let egales = (0..n).all(|i| {
        (0..n).all(|j| {
            let reference = if direction == 0 { b.phi[j] } else { b.phi[i * n] };
            b.phi[i * n + j].to_bits() == reference.to_bits()
        })
    });
    let (Some(xa), Some(xb)) = (p2::position_ligne(&coupe(&a), dx), p2::position_ligne(&coupe(&b), dx)) else {
        return (f64::NAN, egales);
    };
    let v = (xb - xa) / ((pas_b - pas_a) as f64 * r.dt);
    (v / v_exacte - 1.0, egales)
}

/// Les réglages de la page (ceux du métal de P4, lus dans la doc de `vitrine`) pour `epsilon` : `depuis_capillarite(1, 0,5, 1, ε, 0,8, 1)`, puis `dt` = la borne de P5 pour `Δ = 0,65`, `u` joué.
pub fn reglages_de_la_page(epsilon: f64) -> Reglages {
    let mut r = Reglages::depuis_capillarite(1.0, 0.5, 1.0, epsilon, 0.8, 1.0);
    r.dt = pas_de_temps_six(&r, 0.65, ModeU::Joue);
    r
}

/// Le six bras de la page, natif : la graine ronde de rayon 15 dans un quart de `cote` cases, `Δ = 0,65`, `u` joué.
pub fn six_de_la_page(epsilon: f64, cote: usize) -> DendriteSix {
    DendriteSix::graine_ronde(reglages_de_la_page(epsilon), cote, Domaine::Quart, 0.65, 15.0, ModeU::Joue)
        .expect("une graine valide")
}
