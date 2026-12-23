//! Étape P5 : les cas à solution connue de la dendrite à six bras : le cube `C6` et le facteur `H6` à la main et contre la formule trigonométrique du modèle, l'ancre `ε = 0` (les bits de P2) et les deux fronts droits (la vitesse EXACTE
//! du front poussé de P1). Valeurs attendues : `references/etape-p5-valeurs.md`, identifiants `V-P5-H-xx`, `V-P5-ZERO-xx`, `V-P5-AXE-xx`.

mod etape_p5_commun;

use etape_p5_commun::*;
use givre_lab::dendrite::{Dendrite, Domaine, ModeU, Reglages};
use givre_lab::dendrite_six::{DendriteSix, EPSILON_BORNE as BORNE_LIB, SIN_60, c6, dt_borne_six, facteur_h6};

/// juste : (V-P5-H-01) le cube `C6(s, t) = s³ − 15 s² t + 15 s t² − t³` et le facteur `H6(s, t, e, k)` de la doc, à la main, avec `ε = 1/64` (`k = 12/64 = 3/16` : tout est dyadique, donc exact). `C6(1, 0) = 1`, `C6(0, 1) = −1`,
/// `C6(1, 1) = 0`, `C6(3, 1) = −64` (`θ = 30°` : `cos 6θ = −1`, `r³ = 64`), `C6(1, 3) = 64` (`θ = 60°` : `cos 6θ = 1`), `C6(2, 5) = 333`. Le long de `x` (`e`, `k`) : `H6(1, 0) = (1 + ε)² = 4225/4096` (la normale selon `x`) ;
/// `H6(0, 1) = (1 − ε)(1 + 35 ε) = 6237/4096` (la raideur MAXIMALE : c'est le `s_max` de la borne du pas) ; `H6(1, 1) = 1 − 6 ε = 29/32` (à 45° : `a = 1`, `a' = 6 ε`) ; `H6(3, 1) = (1 − ε)² = 3969/4096` (à 30°, le creux, terme croisé
/// nul) ; `H6(1, 3) = (1 + ε)² = 4225/4096` (à 60°, **le second bras** : même valeur que sur l'axe). Le long de `y` (`−e`, `−k`) : `H6(1, 0) = (1 − ε)² = 3969/4096` (la normale selon `y` : le creux), `H6(0, 1) = (1 + ε)(1 − 35 ε) = 1885/4096`
/// (la raideur MINIMALE, positive tant que `ε < 1/35`), `H6(3, 1) = (1 + ε)²` (la normale à 60° de `x`, vue depuis `y`). Avec `ε = 0` : `H6 = 1` partout. La garde : `H6 = 1` si `s + t < 1e-24` (strict), le calcul normal à `1e-24`.
/// Les constantes : `EPSILON_BORNE = 1/35`, `SIN_60 = √3/2` (le flottant de `3.0_f64.sqrt() * 0.5`).
///
/// Ne couvre pas : les gradients d'un état réel (voir le naïf et les fronts droits) ; un angle quelconque (voir `h6_est_la_formule_du_modele`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn facteur_h6_a_la_main() {
    assert_eq!(BORNE_LIB.to_bits(), (1.0_f64 / 35.0).to_bits());
    assert_eq!(SIN_60.to_bits(), sin_60().to_bits());
    assert_eq!(SIN_60, 0.866_025_403_784_438_6);
    for (s, t, attendu) in
        [(1.0, 0.0, 1.0), (0.0, 1.0, -1.0), (1.0, 1.0, 0.0), (3.0, 1.0, -64.0), (1.0, 3.0, 64.0), (2.0, 5.0, 333.0)]
    {
        assert_eq!(c6(s, t), attendu, "C6({s}, {t})");
    }
    let (e, k) = (1.0 / 64.0, 3.0 / 16.0);
    for (s, t, attendu) in [
        (1.0, 0.0, 4225.0 / 4096.0),
        (0.0, 1.0, 6237.0 / 4096.0),
        (1.0, 1.0, 29.0 / 32.0),
        (3.0, 1.0, 3969.0 / 4096.0),
        (1.0, 3.0, 4225.0 / 4096.0),
        (1e-24, 0.0, 4225.0 / 4096.0),
        (5e-25, 0.0, 1.0),
        (0.0, 5e-25, 1.0),
        (0.0, 0.0, 1.0),
    ] {
        assert_eq!(facteur_h6(s, t, e, k), attendu, "le long de x : H6({s}, {t})");
    }
    for (s, t, attendu) in [
        (1.0, 0.0, 3969.0 / 4096.0),
        (0.0, 1.0, 1885.0 / 4096.0),
        (1.0, 1.0, 35.0 / 32.0),
        (3.0, 1.0, 4225.0 / 4096.0),
        (1.0, 3.0, 3969.0 / 4096.0),
        (5e-25, 0.0, 1.0),
    ] {
        assert_eq!(facteur_h6(s, t, -e, -k), attendu, "le long de y : H6({s}, {t})");
    }
    for (s, t) in [(1.0, 0.0), (0.0, 1.0), (2.0, 3.0), (1e-30, 0.0)] {
        assert_eq!(facteur_h6(s, t, 0.0, 0.0), 1.0, "epsilon = 0 : H6({s}, {t})");
        assert_eq!(facteur_h6(s, t, -0.0, -0.0), 1.0, "epsilon = -0 : H6({s}, {t})");
    }
}

/// juste : (V-P5-H-02) `C6` et `H6` sont le modèle : pour 2000 gradients tirés (`|∇φ|` de 0,01 à 3, `θ` de 0 à 360°, `ε` de −0,028 à 0,028), avec `s = φx²`, `t = φy²` : `C6(s, t) / r³ = cos 6θ` à `1e-12` près ; le facteur du flux
/// le long de `x` est `a (a − a' tan θ)` et celui le long de `y` est `a (a + a' / tan θ)`, avec `a = 1 + ε cos 6θ` et `a' = −6 ε sin 6θ` (la dérivée du modèle continu, écrite ici en fonctions trigonométriques, sans le polynôme de la
/// doc : `∂a/∂φx = −a' φy / |∇φ|²`, `∂a/∂φy = a' φx / |∇φ|²`), à `1e-9` près en relatif sur le flux (`H6 · composante`, pour ne pas diviser par une composante nulle). Et **l'antisymétrie est exacte** : `C6(t, s)` a les bits de
/// `−C6(s, t)`, et `C6(s, t)` ne dépend que de `s` et `t`.
///
/// Ne couvre pas : le schéma (voir le naïf) ; la discrétisation.
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn h6_est_la_formule_du_modele() {
    let mut g = Lcg(20_261_218);
    let (mut pire_c, mut pire_f) = (0.0_f64, 0.0_f64);
    for _ in 0..2000 {
        let module = g.entre(0.01, 3.0);
        let theta = g.entre(0.0, std::f64::consts::TAU);
        let e = g.entre(-0.028, 0.028);
        let (gx, gy) = (module * theta.cos(), module * theta.sin());
        let (s, t) = (gx * gx, gy * gy);
        let r3 = (s + t).powi(3);
        pire_c = pire_c.max((c6(s, t) / r3 - (6.0 * theta).cos()).abs());
        assert_eq!(c6(t, s).to_bits(), (-c6(s, t)).to_bits(), "l'antisymétrie de C6({s}, {t})");
        let a = 1.0 + e * (6.0 * theta).cos();
        let ap = -6.0 * e * (6.0 * theta).sin();
        // flux = W0² (a² φx − a a' φy) le long de x, W0² (a² φy + a a' φx) le long de y
        let fx = a * a * gx - a * ap * gy;
        let fy = a * a * gy + a * ap * gx;
        let hx = facteur_h6(s, t, e, 12.0 * e) * gx;
        let hy = facteur_h6(t, s, -e, -(12.0 * e)) * gy;
        pire_f = pire_f.max((hx - fx).abs() / module).max((hy - fy).abs() / module);
    }
    assert!(pire_c < 1e-12, "C6 / r³ s'écarte de cos 6θ de {pire_c:e}");
    assert!(pire_f < 1e-9, "le flux s'écarte de celui du modèle de {pire_f:e}");
}

/// juste : (V-P5-ZERO-01) **à `ε = 0`, la dendrite à six bras et celle de P2 donnent les mêmes bits** (`H6 = 1`, `ac = 1`, la même borne du pas). Pour 12 graines (côté de 3 à 17, domaine entier ou quart, `u` joué ou gelé, réglages
/// tirés, `dt` de 0,3 à 1 fois la borne) : `dt_borne_six` rend les bits de `Reglages::dt_borne` (P2) ; depuis le même état tiré, `DendriteSix` et `Dendrite` (la bibliothèque de P2, que les tests de P2 tiennent) ont les mêmes `φ` et `u`
/// au bit près après 1, 7 et 40 pas, et ce sont ceux du naïf **de P2** (`etape_p2_commun::naif`) ; de même avec `ε = −0` ; de même depuis la graine ronde (les mêmes bits de départ, puis 60 pas). Les écritures canoniques des deux ne
/// diffèrent que par leurs six premiers octets (`P5SIX\n` contre `P2DEN\n`).
///
/// Ne couvre pas : `ε ≠ 0` (voir le naïf à six bras).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn a_epsilon_nul_les_bits_de_p2() {
    let mut g = Lcg(5_000_006);
    for graine in 0..12 {
        let n = 3 + (graine * 5) % 15;
        let domaine = if graine % 2 == 0 { Domaine::Entier } else { Domaine::Quart };
        let mode = if graine % 3 == 0 { ModeU::Gele } else { ModeU::Joue };
        let epsilon = if graine % 4 == 3 { -0.0 } else { 0.0 };
        let base = Reglages {
            w0: g.entre(0.5, 2.0),
            tau0: g.entre(0.5, 3.0),
            lambda: g.entre(0.2, 4.0),
            d: g.entre(0.2, 3.0),
            epsilon,
            dx: g.entre(0.3, 1.2),
            dt: 1.0,
        };
        let phi: Vec<f64> = (0..n * n).map(|_| g.entre(-1.0, 1.0)).collect();
        let u: Vec<f64> = (0..n * n).map(|_| g.entre(-1.0, 0.3)).collect();
        let u_max = u.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let p2 = Reglages { epsilon: 0.0, ..base };
        assert_eq!(dt_borne_six(&base, u_max, mode).to_bits(), p2.dt_borne(u_max, mode).to_bits(), "graine {graine}");
        let dt = g.entre(0.3, 1.0) * p2.dt_borne(u_max, mode);
        let (r6, r4) = (Reglages { dt, ..base }, Reglages { dt, ..p2 });
        for pas in [1_u64, 7, 40] {
            let mut six = DendriteSix::new(r6, n, domaine, &phi, &u, mode).unwrap();
            let mut quatre = Dendrite::new(r4, n, domaine, &phi, &u, mode).unwrap();
            six.avancer(pas).unwrap();
            quatre.avancer(pas).unwrap();
            assert_eq!(bits(six.phi()), bits(quatre.phi()), "graine {graine}, {pas} pas : φ");
            assert_eq!(bits(six.u()), bits(quatre.u()), "graine {graine}, {pas} pas : u");
            let naif = p2::naif(&r4, n, &phi, &u, mode, pas, None);
            assert_eq!(bits(six.phi()), bits(&naif.phi), "graine {graine}, {pas} pas : φ contre le naïf de P2");
            assert_eq!(bits(six.u()), bits(&naif.u), "graine {graine}, {pas} pas : u contre le naïf de P2");
            let (a, b) = (six.ecriture_canonique(), quatre.ecriture_canonique());
            assert_eq!((&a[..6], &b[..6]), (&b"P5SIX\n"[..], &b"P2DEN\n"[..]));
            assert_eq!(a[6..], b[6..], "graine {graine}, {pas} pas : les octets après l'étiquette");
        }
    }
    for domaine in [Domaine::Entier, Domaine::Quart] {
        let mut r = Reglages::depuis_capillarite(1.0, 0.5, 1.0, 0.0, 0.8, 1.0);
        r.dt = r.dt_borne(0.65, ModeU::Joue);
        let mut six = DendriteSix::graine_ronde(r, 20, domaine, 0.65, 6.0, ModeU::Joue).unwrap();
        let mut quatre = Dendrite::graine_ronde(r, 20, domaine, 0.65, 6.0, ModeU::Joue).unwrap();
        assert_eq!((bits(six.phi()), bits(six.u())), (bits(quatre.phi()), bits(quatre.u())), "la graine, {domaine:?}");
        six.avancer(60).unwrap();
        quatre.avancer(60).unwrap();
        assert_eq!((bits(six.phi()), bits(six.u())), (bits(quatre.phi()), bits(quatre.u())), "60 pas, {domaine:?}");
        assert_eq!(six.position_pointe().map(f64::to_bits), quatre.position_pointe().map(f64::to_bits));
        assert_eq!((six.pas_faits(), six.temps().to_bits()), (60, quatre.temps().to_bits()));
    }
}

/// Les cas des fronts droits : `(lambda, lambda Delta)`.
const CAS_AXE: [(f64, f64); 2] = [(2.0, 0.1), (1.0, 1.0)];
/// L'anisotropie des fronts droits.
const EPS_AXE: f64 = 0.02;

/// Les tolérances MESURÉES des fronts droits (sur le prototype, boîte 24, `t_a = 10`, `ε = 0,02`) : pour chaque direction (0 : normale `x`, `a = 1 + ε` ; 1 : normale `y`, `a = 1 − ε`) et chaque cas de `CAS_AXE`,
/// `(dx, tolérance sur |v / v_exacte − 1|)`. Observé, normale `x` : -4,8877e-2 ; -8,0691e-3 ; -1,9662e-3 pour `(2 ; 0,1)` et -5,3408e-2 ; -1,3625e-2 ; -3,1670e-3 pour `(1 ; 1)` ; normale `y` : -5,4525e-2 ; -8,8302e-3 ; -2,1169e-3 et
/// -5,5226e-2 ; -1,3990e-2 ; -3,4424e-3. La tolérance est de 1,15 à 1,17 fois l'observé, arrondie vers le haut.
const TOL_AXE: [[[(f64, f64); 3]; 2]; 2] = [
    [[(1.0, 5.7e-2), (0.5, 9.3e-3), (0.25, 2.3e-3)], [(1.0, 6.2e-2), (0.5, 1.57e-2), (0.25, 3.7e-3)]],
    [[(1.0, 6.3e-2), (0.5, 1.02e-2), (0.25, 2.45e-3)], [(1.0, 6.4e-2), (0.5, 1.61e-2), (0.25, 4.0e-3)]],
];

/// juste : (V-P5-AXE-01) les deux fronts droits : (a) un état qui ne dépend que de `x` le reste, au bit près (toutes les lignes égales), et de même un état qui ne dépend que de `y` (toutes les colonnes égales) : domaine entier,
/// `u = −Delta` gelé ; (b) la vitesse du front de normale `x` est celle, EXACTE, du front poussé du modèle 1D de P1 (`etape_p2_commun::C_EXACT`, la fiche de P1) avec `W = W0 (1 + ε)` et `τ = τ0 (1 + ε)²`, soit
/// `v = c W0 / (τ0 (1 + ε))`, et celle du front de normale `y` avec `1 − ε` : **l'axe `y` est un creux de `a`, pas un bras** ; `W0 = 1,25`, `τ0 = 2`, `D = 1`, `ε = 0,02`, `(λ, λ Δ) = (2 ; 0,1)` et `(1 ; 1)`, `dx` = 1 ; 0,5 ; 0,25 (boîte
/// de 24, front en 6, `dt` la borne de la doc ; la vitesse est mesurée entre `t = 10` et `10 + T`, `T = max(10, 1,5 / v_exacte)`) ; (c) l'écart relatif est sous la tolérance mesurée (`TOL_AXE`) à chaque pas de grille, et il est
/// d'ORDRE 2 : le rapport des écarts de `dx = 0,5` à `0,25` est entre 3,7 et 4,6 (observé : 4,10 ; 4,30 ; 4,17 ; 4,06). (d) Une anisotropie qui ne distinguerait pas les deux axes (celle de l'ordre 4) donnerait la même vitesse aux deux
/// fronts : ici, à `dx = 0,25`, les deux écarts relatifs (chacun à SA vitesse exacte) diffèrent de moins de `6e-4` (observé : 1,5e-4 et 2,8e-4), donc le rapport des deux vitesses mesurées est `(1 + ε) / (1 − ε)` (1,0408 : le front de
/// normale `y`, où `a` est le plus petit, est le plus rapide) à `6e-4` près.
///
/// Ne couvre pas : un front courbe ; les termes croisés (nuls sur ces fronts : voir `h6_est_la_formule_du_modele` et le naïf) ; un `dx` plus fin que 0,25.
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn fronts_droits_a_la_vitesse_exacte_de_p1() {
    // les douze fronts (deux cas, deux directions, trois pas de grille) en parallèle, un fil chacun
    let mesures: Vec<Vec<Vec<(f64, bool)>>> = std::thread::scope(|fils| {
        let taches: Vec<Vec<Vec<_>>> = (0..2_usize)
            .map(|k| {
                (0..2_u8)
                    .map(|direction| {
                        TOL_AXE[direction as usize][k]
                            .iter()
                            .map(|&(dx, _)| {
                                let (lambda, ld) = CAS_AXE[k];
                                fils.spawn(move || {
                                    front_droit_six(Moteur::Lib, EPS_AXE, dx, 24.0, 10.0, lambda, ld, direction)
                                })
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        taches
            .into_iter()
            .map(|d| {
                d.into_iter().map(|t| t.into_iter().map(|f| f.join().expect("un front droit")).collect()).collect()
            })
            .collect()
    });
    for (k, &(_, ld)) in CAS_AXE.iter().enumerate() {
        let mut fins = [0.0_f64; 2];
        for direction in 0..2_usize {
            let mut ecarts = Vec::new();
            for (&(dx, tol), &(ecart, egales)) in TOL_AXE[direction][k].iter().zip(&mesures[k][direction]) {
                assert!(
                    egales,
                    "λΔ = {ld}, dx = {dx}, direction {direction} : l'état devait rester invariant le long du front"
                );
                assert!(
                    ecart.abs() <= tol,
                    "λΔ = {ld}, dx = {dx}, direction {direction} : écart {ecart:e} hors de la tolérance {tol:e}"
                );
                ecarts.push(ecart);
            }
            let rapport = ecarts[1].abs() / ecarts[2].abs();
            assert!(
                (3.7..=4.6).contains(&rapport),
                "λΔ = {ld}, direction {direction} : rapport des écarts de 0,5 à 0,25 = {rapport} (ordre 2 : 4)"
            );
            fins[direction] = ecarts[2];
        }
        // les deux écarts relatifs, chacun à sa vitesse exacte, sont voisins : le rapport des vitesses mesurées est celui des vitesses exactes
        assert!(
            (fins[0] - fins[1]).abs() < 6e-4,
            "λΔ = {ld} : les deux axes s'écartent de {:e} et {:e}",
            fins[0],
            fins[1]
        );
    }
}
