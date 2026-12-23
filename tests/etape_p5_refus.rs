//! Étape P5 : la borne du pas à six bras, les refus et leur ordre, la zone sûre mesurée, et jamais de panique. Valeurs attendues : `references/etape-p5-valeurs.md`, identifiants `V-P5-REF-xx`, `V-P5-STAB-01`, `V-P5-MARGE-01`.

mod etape_p5_commun;

use etape_p5_commun::*;
use givre_lab::dendrite::{Domaine, ErreurDendrite as E, MARGE, ModeU, N_MAX, Reglages};
use givre_lab::dendrite_six::{DendriteSix, dt_borne_six, verifier_six};

fn bon() -> Reglages {
    Reglages { w0: 1.0, tau0: 1.0, lambda: 1.0, d: 1.0, epsilon: 0.02, dx: 1.0, dt: 0.01 }
}

const PHI9: [f64; 9] = [1.0, 0.5, 0.0, 0.5, 0.0, -0.5, 0.0, -0.5, -1.0];
const U9: [f64; 9] = [-0.5; 9];
const NOMS: [&str; 7] = ["w0", "tau0", "lambda", "d", "epsilon", "dx", "dt"];

/// `bon()` avec le réglage numéro `k` (dans l'ordre de `NOMS`) remplacé par `v`.
fn avec(k: usize, v: f64) -> Reglages {
    let mut r = bon();
    match k {
        0 => r.w0 = v,
        1 => r.tau0 = v,
        2 => r.lambda = v,
        3 => r.d = v,
        4 => r.epsilon = v,
        5 => r.dx = v,
        _ => r.dt = v,
    }
    r
}

/// juste : (V-P5-REF-01) la borne de pas à six bras, à la main (« La stabilité »). Avec `w0 = tau0 = lambda = d = dx = 1` et `ε = 1/64` (dyadique) : `s_max = (63/64)(99/64) = 6237/4096`, `tau_min = (63/64)² = 3969/4096` ; `u` gelé,
/// `U = 0` : `dt_phi = (2 · 3969/4096) / (8 · 6237/4096 + 2) = 7938/58088`, donc `dt_borne = 0,5 · (7938/58088)` (le quotient de deux entiers exacts, puis une moitié exacte) ; `u` joué : `dt_u = 1 / (4 + 1/(4 · 3969/4096))`, plus
/// grand que `dt_phi` ici (`dt_u ≈ 0,235`, `dt_phi ≈ 0,137`) : le `min` garde `dt_phi`. **Le `35`** : la même borne avec `15` (celle de P2, `Reglages::dt_borne`) est plus grande, de 1,21 fois ici (`7938/48008`) ; **`|ε|`** : `ε = −1/64`
/// donne les mêmes bits ; `ε = 0` donne les bits de la borne de P2. Pour 200 réglages tirés (`ε` de −0,028 à 0,028, les deux modes) : `dt_borne_six` rend, au bit près, la borne récrite dans les aides (`dt_borne_six_a_la_main`),
/// et `verifier_six` accepte `dt = borne` et refuse le flottant suivant par `PasInstable { dt, dt_borne }`. Quand `dt_u` est le plus petit (`D` grand), le mode compte : `u` gelé rend `0,5 dt_phi`.
///
/// Ne couvre pas : que la borne suffise (voir `la_zone_sure_a_six_bras` : une mesure).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn borne_de_pas_a_six_bras_a_la_main() {
    let r = Reglages { w0: 1.0, tau0: 1.0, lambda: 1.0, d: 1.0, epsilon: 1.0 / 64.0, dx: 1.0, dt: 1.0 };
    let attendu = 0.5 * (7938.0 / 58088.0);
    assert_eq!(dt_borne_six(&r, 0.0, ModeU::Gele), attendu);
    assert_eq!(dt_borne_six(&r, 0.0, ModeU::Joue), attendu, "dt_u est plus grand : le min garde dt_phi");
    assert_eq!(dt_borne_six(&Reglages { epsilon: -1.0 / 64.0, ..r }, 0.0, ModeU::Gele), attendu, "la borne lit |ε|");
    let p2 = r.dt_borne(0.0, ModeU::Gele);
    assert_eq!(p2, 0.5 * (7938.0 / 48008.0));
    assert!(p2 > 1.2 * attendu && p2 < 1.22 * attendu, "la borne de l'ordre 4 ({p2}) est plus grande");
    let zero = Reglages { epsilon: 0.0, ..r };
    assert_eq!(dt_borne_six(&zero, 0.3, ModeU::Joue).to_bits(), zero.dt_borne(0.3, ModeU::Joue).to_bits());
    // D grand : dt_u est le plus petit, et le mode compte
    let diffusif = Reglages { d: 50.0, ..r };
    let dt_u = 1.0 / (200.0 + 1.0 / (4.0 * (3969.0 / 4096.0)));
    assert_eq!(dt_borne_six(&diffusif, 0.0, ModeU::Joue), 0.5 * dt_u);
    assert_eq!(dt_borne_six(&diffusif, 0.0, ModeU::Gele), attendu);
    let mut g = Lcg(35);
    for k in 0..200 {
        let r = Reglages {
            w0: g.entre(0.5, 2.0),
            tau0: g.entre(0.2, 5.0),
            lambda: g.entre(0.1, 10.0),
            d: g.entre(0.1, 5.0),
            epsilon: g.entre(-0.028, 0.028),
            dx: g.entre(0.25, 1.5),
            dt: 1.0,
        };
        let u_max = g.entre(0.0, 1.5);
        let mode = if k % 2 == 0 { ModeU::Joue } else { ModeU::Gele };
        let borne = dt_borne_six_a_la_main(&r, u_max, mode);
        assert_eq!(dt_borne_six(&r, u_max, mode).to_bits(), borne.to_bits(), "tirage {k} : {r:?}");
        assert_eq!(verifier_six(&Reglages { dt: borne, ..r }, u_max, mode), Ok(()));
        assert_eq!(
            verifier_six(&Reglages { dt: borne.next_up(), ..r }, u_max, mode),
            Err(E::PasInstable { dt: borne.next_up(), dt_borne: borne })
        );
    }
}

/// juste : (V-P5-REF-02) les réglages refusés à six bras, et leur ordre (« Les erreurs »). Chaque réglage `w0`, `tau0`, `lambda`, `d`, `dx`, `dt` nul, négatif, NaN ou infini est refusé par `ParametreInvalide(nom)` ; **`ε`** : refusé à
/// `1/35` exactement, à `−1/35`, à 0,03 ; 0,05 et 0,0665 (que P2 accepte), à NaN et à l'infini ; accepté juste sous la borne (le flottant d'avant `1/35`, et son opposé), à 0, à `−0`, à 0,0285, à `−0,02`. Deux réglages fautifs : le
/// premier dans l'ordre `w0`, `tau0`, `lambda`, `d`, `epsilon`, `dx`, `dt` est rendu. Les trois entrées (`verifier_six`, `DendriteSix::new`, `DendriteSix::graine_ronde`) rendent le même refus, avant toute autre erreur (une grille de 2
/// cases, des longueurs fausses, un `delta` nul).
///
/// Ne couvre pas : le refus du pas (voir `borne_de_pas_a_six_bras_a_la_main`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn reglages_refuses_a_six_bras_et_leur_ordre() {
    let borne = 1.0_f64 / 35.0;
    let refus = |r: Reglages, nom: &'static str| {
        let attendu = Some(E::ParametreInvalide(nom));
        assert_eq!(verifier_six(&r, 0.5, ModeU::Joue).err(), attendu, "{r:?}");
        assert_eq!(DendriteSix::new(r, 2, Domaine::Quart, &PHI9, &U9[..4], ModeU::Joue).err(), attendu, "{r:?}");
        assert_eq!(DendriteSix::graine_ronde(r, 2, Domaine::Quart, 0.0, -1.0, ModeU::Joue).err(), attendu, "{r:?}");
    };
    for (k, nom) in NOMS.iter().enumerate() {
        if k == 4 {
            continue;
        }
        for v in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            refus(avec(k, v), nom);
        }
    }
    for v in
        [borne, -borne, borne.next_up(), 0.03, -0.03, 0.05, 0.0665, 1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY]
    {
        refus(avec(4, v), "epsilon");
    }
    for v in [borne.next_down(), -borne.next_down(), 0.0, -0.0, 0.0285, -0.02] {
        let mut r = avec(4, v);
        r.dt = dt_borne_six(&r, 0.5, ModeU::Joue);
        assert_eq!(verifier_six(&r, 0.5, ModeU::Joue), Ok(()), "ε = {v:e}");
        assert!(DendriteSix::new(r, 3, Domaine::Quart, &PHI9, &U9, ModeU::Joue).is_ok(), "ε = {v:e}");
    }
    // l'ordre : le premier réglage fautif
    for (a, premier) in NOMS.iter().enumerate() {
        for b in a + 1..7 {
            let mut r = avec(a, f64::NAN);
            match b {
                4 => r.epsilon = 0.5,
                5 => r.dx = -1.0,
                6 => r.dt = 0.0,
                1 => r.tau0 = 0.0,
                2 => r.lambda = 0.0,
                _ => r.d = 0.0,
            }
            refus(r, premier);
        }
    }
}

/// juste : (V-P5-REF-03) les états de départ refusés, dans l'ordre de la doc. `DendriteSix::new` : (1) un réglage invalide ; (2) `GrilleTropPetite(n)` pour `n` = 0, 1, 2 ; (3) `GrilleTropGrande(n)` pour `n = N_MAX + 1` et
/// `usize::MAX` (sans allocation : les champs donnés ont 9 valeurs) ; (4) `LongueursDifferentes` si `phi` ou `u` n'a pas `n²` valeurs ; (5) `ValeurDeDepart` pour un `φ` ou un `u` NaN ou infini (`u` aussi quand il est gelé), ou un
/// `|φ|` au-dessus de `1 + MARGE` (`1 + MARGE` exactement est accepté) ; (6) `PasInstable` avec le `U` de l'état (un `u` plus grand abaisse la borne). `DendriteSix::graine_ronde` : un réglage invalide, la grille, puis
/// `ParametreInvalide("delta")`, puis `ParametreInvalide("rayon")` (0, négatif, NaN, infini), puis `PasInstable` avec `U = delta`. Chaque refus précède les suivants.
///
/// Ne couvre pas : la graine elle-même (voir `etape_p5_naif.rs`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn etats_de_depart_refuses_a_six_bras_et_leur_ordre() {
    let r = bon();
    let nouveau = |n: usize, phi: &[f64], u: &[f64], mode| DendriteSix::new(r, n, Domaine::Quart, phi, u, mode).err();
    for n in [0_usize, 1, 2] {
        assert_eq!(nouveau(n, &[f64::NAN; 9], &U9[..1], ModeU::Joue), Some(E::GrilleTropPetite(n)));
        assert_eq!(
            DendriteSix::graine_ronde(r, n, Domaine::Entier, -1.0, 0.0, ModeU::Joue).err(),
            Some(E::GrilleTropPetite(n))
        );
    }
    for n in [N_MAX + 1, usize::MAX] {
        assert_eq!(nouveau(n, &PHI9, &U9, ModeU::Joue), Some(E::GrilleTropGrande(n)));
        assert_eq!(
            DendriteSix::graine_ronde(r, n, Domaine::Quart, f64::NAN, 0.0, ModeU::Joue).err(),
            Some(E::GrilleTropGrande(n))
        );
    }
    let nan9 = [f64::NAN; 9];
    assert_eq!(nouveau(3, &nan9[..8], &U9, ModeU::Joue), Some(E::LongueursDifferentes));
    assert_eq!(nouveau(3, &PHI9, &nan9[..4], ModeU::Joue), Some(E::LongueursDifferentes));
    assert_eq!(nouveau(4, &PHI9, &U9, ModeU::Joue), Some(E::LongueursDifferentes));
    let limite = 1.0 + MARGE;
    for mauvais in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, limite.next_up(), -limite.next_up(), 2.0] {
        let mut phi = PHI9;
        phi[4] = mauvais;
        // le pas est trop grand aussi : la valeur de départ passe avant
        let grand = Reglages { dt: 10.0, ..r };
        assert_eq!(
            DendriteSix::new(grand, 3, Domaine::Quart, &phi, &U9, ModeU::Joue).err(),
            Some(E::ValeurDeDepart),
            "φ = {mauvais}"
        );
    }
    for mauvais in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut u = U9;
        u[7] = mauvais;
        for mode in [ModeU::Joue, ModeU::Gele] {
            assert_eq!(nouveau(3, &PHI9, &u, mode), Some(E::ValeurDeDepart), "u = {mauvais}, {mode:?}");
        }
    }
    for signe in [1.0, -1.0] {
        let mut phi = PHI9;
        phi[0] = signe * limite;
        assert!(nouveau(3, &phi, &U9, ModeU::Joue).is_none(), "|φ| = 1 + MARGE est accepté");
    }
    // le pas : la borne avec le U de l'état
    let borne = dt_borne_six(&r, 0.5, ModeU::Joue);
    let juste = Reglages { dt: borne, ..r };
    assert!(DendriteSix::new(juste, 3, Domaine::Quart, &PHI9, &U9, ModeU::Joue).is_ok());
    let mut u = U9;
    u[3] = 2.0;
    let basse = dt_borne_six(&r, 2.0, ModeU::Joue);
    assert!(basse < borne);
    assert_eq!(
        DendriteSix::new(juste, 3, Domaine::Quart, &PHI9, &u, ModeU::Joue).err(),
        Some(E::PasInstable { dt: borne, dt_borne: basse })
    );
    // la graine ronde : delta, puis rayon, puis le pas
    let graine = |delta: f64, rayon: f64, dt: f64| {
        DendriteSix::graine_ronde(Reglages { dt, ..r }, 5, Domaine::Quart, delta, rayon, ModeU::Joue).err()
    };
    for mauvais in [0.0, -0.5, f64::NAN, f64::INFINITY] {
        assert_eq!(graine(mauvais, f64::NAN, 10.0), Some(E::ParametreInvalide("delta")), "delta = {mauvais}");
        assert_eq!(graine(0.5, mauvais, 10.0), Some(E::ParametreInvalide("rayon")), "rayon = {mauvais}");
    }
    let borne = dt_borne_six(&r, 0.7, ModeU::Joue);
    assert_eq!(graine(0.7, 2.0, borne), None);
    assert_eq!(graine(0.7, 2.0, borne.next_up()), Some(E::PasInstable { dt: borne.next_up(), dt_borne: borne }));
    // U = delta même si aucune case n'est liquide (rayon immense)
    assert_eq!(graine(0.7, 1e6, borne.next_up()), Some(E::PasInstable { dt: borne.next_up(), dt_borne: borne }));
}

/// juste : (V-P5-REF-04) des réglages démesurés mais finis ne font pas paniquer, et les pointes se lisent toujours en un temps borné : `w0 = 1e200` ou `dx = 1e-200` : `PasInstable` à borne nulle ; `w0 = dx = 1e200` avec `u` gelé :
/// `PasInstable` à borne NaN (le refus se lit `!(dt <= borne)`) ; avec `u` joué : accepté, puis `Divergence` au premier pas, l'état gardé ; `dx = 1e-150`, `dt` = la borne (minuscule) : accepté, `Divergence`, l'état gardé. Sur chacun des
/// états acceptés, `position_pointe`, `pointe_oblique` et `ecart_des_bras` rendent sans paniquer (le rayon se parcourt en cases : son nombre de points ne dépend pas de `dx`), et `pointe_oblique` d'un quart de `N` cases lit au plus
/// `2,4 N` points (vérifié par le résultat sur un quart tout solide de 300 cases : `None`, en moins d'une seconde).
///
/// Ne couvre pas : la mémoire d'une grille de `N_MAX` cases (aucun test ne l'alloue).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn reglages_demesures_sans_panique_a_six_bras() {
    let (phi, u) = ([0.5; 16], [-0.5; 16]);
    let refus_borne_nulle = |r: Reglages, mode| {
        assert_eq!(
            DendriteSix::new(r, 4, Domaine::Quart, &phi, &u, mode).err(),
            Some(E::PasInstable { dt: 0.01, dt_borne: 0.0 }),
            "{r:?} {mode:?}"
        );
    };
    for mode in [ModeU::Gele, ModeU::Joue] {
        refus_borne_nulle(Reglages { w0: 1e200, ..bon() }, mode);
        refus_borne_nulle(Reglages { dx: 1e-200, ..bon() }, mode);
    }
    let nan = Reglages { w0: 1e200, dx: 1e200, ..bon() };
    match DendriteSix::new(nan, 4, Domaine::Quart, &phi, &u, ModeU::Gele).err() {
        Some(E::PasInstable { dt, dt_borne }) => assert!(dt == 0.01 && dt_borne.is_nan()),
        autre => panic!("PasInstable à borne NaN attendu : {autre:?}"),
    }
    let rampe: Vec<f64> = (0..16).map(|k| 0.9 - 0.1 * (k % 4) as f64 - 0.05 * (k / 4) as f64).collect();
    let mut d = DendriteSix::new(nan, 4, Domaine::Quart, &rampe, &u, ModeU::Joue).unwrap();
    let avant = d.empreinte();
    assert_eq!(d.avancer(3), Err(E::Divergence));
    assert_eq!((d.pas_faits(), d.empreinte()), (0, avant));
    let _ = (d.position_pointe(), d.pointe_oblique(), d.ecart_des_bras());
    for mode in [ModeU::Gele, ModeU::Joue] {
        let mut r = Reglages { dx: 1e-150, ..bon() };
        r.dt = dt_borne_six(&r, 0.5, mode);
        assert!(r.dt > 0.0 && r.dt < 1e-290, "la borne de dx = 1e-150 est {:e}", r.dt);
        let mut d = DendriteSix::new(r, 4, Domaine::Quart, &rampe, &u, mode).unwrap();
        let avant = d.empreinte();
        assert_eq!(d.avancer(2), Err(E::Divergence), "{mode:?}");
        assert_eq!((d.pas_faits(), d.empreinte()), (0, avant));
        let _ = (d.position_pointe(), d.pointe_oblique(), d.ecart_des_bras());
    }
    let mut r = bon();
    r.dt = dt_borne_six(&r, 0.5, ModeU::Gele);
    let plein = DendriteSix::new(r, 300, Domaine::Quart, &vec![1.0; 90_000], &vec![-0.5; 90_000], ModeU::Gele).unwrap();
    assert_eq!((plein.position_pointe(), plein.pointe_oblique(), plein.ecart_des_bras()), (None, None, None));
}

/// Les quatre familles d'états de départ de la zone sûre (quart de 16 cases de côté), tirés avec `g` : (0) un front (rampe circulaire de rayon `4 max(dx, 1)`, bruit `1e-6`) et `u` en rampe de 0 à `-U`, joué ; (1) `φ` tiré dans
/// `[-1, 1]` et `u` tiré dans `[-U, U]`, joué ; (2) le front, `u = -U` partout, GELÉ ; (3) un damier `φ = ±1`, `u = ±U` (le mode le plus raide de la grille), joué. Rend `(φ, u, mode)`.
fn etat_tire(g: &mut Lcg, famille: usize, r: &Reglages, uu: f64) -> (Vec<f64>, Vec<f64>, ModeU) {
    let n = 16;
    let (mut phi, mut u) = (Vec::new(), Vec::new());
    for i in 0..n {
        for j in 0..n {
            let (x, y) = ((j as f64 + 0.5) * r.dx, (i as f64 + 0.5) * r.dx);
            let ray = (x * x + y * y).sqrt();
            let p0 = 0.0 - ((ray - 4.0 * r.dx.max(1.0)) / (r.w0 * std::f64::consts::SQRT_2)).clamp(-1.0, 1.0);
            let (a, b) = match famille {
                0 => (p0 + 1e-6 * (g.suivant() - 0.5), -uu * (1.0 - p0) * 0.5 + 1e-6 * (g.suivant() - 0.5)),
                1 => (2.0 * g.suivant() - 1.0, uu * (2.0 * g.suivant() - 1.0)),
                2 => (p0 + 1e-6 * (g.suivant() - 0.5), -uu),
                _ => {
                    let damier = if (i + j) % 2 == 0 { 1.0 } else { -1.0 };
                    (damier, uu * damier)
                }
            };
            phi.push(a);
            u.push(b);
        }
    }
    (phi, u, if famille == 2 { ModeU::Gele } else { ModeU::Joue })
}

/// régression : (V-P5-STAB-01) la zone sûre à six bras, MESURÉE sur notre schéma (ce n'est pas une démonstration) : sur 80 réglages tirés (`W0` de 0,5 à 2 ; `tau0` de 0,2 à 5 ; `lambda` de 0,1 à 10 (produit de deux tirages) ; `D`
/// de 0,1 à 5 ; **`ε` de −0,0285 à 0,0285** ; `dx` de 0,25 à 1,5 ; `U` de 0,05 à 1,5), quatre familles d'états de départ (voir `etat_tire`), quart de 16 × 16 cases, `dt` = la borne de la doc : (a) la borne est acceptée par
/// `DendriteSix::new` et son flottant suivant refusé ; (b) 1500 pas sans `Err` ; (c) `|φ|` ne dépasse jamais `max(1, |φ| de départ)` de plus de `1e-12` aux relevés, tous les 100 pas (observé : 0, exactement). Ce qui est promis est à
/// l'ÉGALITÉ `dt = dt_borne`, et seulement sur ces tirages ; la dendrite pleine de la page à la borne est dans `etape_p5_bras.rs` et, hors des tests, dans la fiche (V-P5-MES-02 : 42 scénarios jusqu'au mur).
///
/// Ne couvre pas : un `dt` plus grand que la borne ; une autre famille d'états ; une grille plus grande.
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn la_zone_sure_a_six_bras() {
    let mut g = Lcg(20_261_218);
    for k in 0..80 {
        let w0 = g.entre(0.5, 2.0);
        let tau0 = g.entre(0.2, 5.0);
        let lambda = (g.entre(0.0, 10.0) * g.suivant()).max(0.1);
        let d = g.entre(0.1, 5.0);
        let epsilon = g.entre(-0.0285, 0.0285);
        let dx = g.entre(0.25, 1.5);
        let uu = g.entre(0.05, 1.5);
        for famille in 0..4 {
            let r0 = Reglages { w0, tau0, lambda, d, epsilon, dx, dt: 1.0 };
            let (phi, u, mode) = etat_tire(&mut g, famille, &r0, uu);
            let u_max = u.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
            let borne = dt_borne_six(&r0, u_max, mode);
            assert!(borne > 0.0 && borne.is_finite(), "tirage {k} : la borne est {borne}");
            let r = Reglages { dt: borne, ..r0 };
            let trop = Reglages { dt: borne.next_up(), ..r0 };
            assert_eq!(
                DendriteSix::new(trop, 16, Domaine::Quart, &phi, &u, mode).err(),
                Some(E::PasInstable { dt: borne.next_up(), dt_borne: borne }),
                "tirage {k} famille {famille}"
            );
            let mut s = DendriteSix::new(r, 16, Domaine::Quart, &phi, &u, mode)
                .unwrap_or_else(|e| panic!("tirage {k} famille {famille} : {e:?} pour {r:?}"));
            let depart = phi.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
            for _ in 0..15 {
                s.avancer(100)
                    .unwrap_or_else(|e| panic!("tirage {k} famille {famille} : {e:?} pour {r:?} U = {u_max}"));
                let m = s.phi().iter().fold(0.0_f64, |m, v| m.max(v.abs()));
                assert!(m <= depart + 1e-12, "tirage {k} famille {famille} : |phi| = {m} > {depart}");
            }
            assert_eq!(s.pas_faits(), 1500);
        }
    }
}

/// juste : (V-P5-MARGE-01) un pas qui franchit la marge de `φ` (`MARGE = 0,001`) est refusé SANS gâter l'état : une cellule uniforme (`λ = 1000`, `u = ∓1` gelé, `ε = 0,02`, quart de 4 cases) poussée hors de `[-1, 1]` : depuis
/// `|φ| = 1 + MARGE − 2,5e-6` le pas fautif est au moins le deuxième, depuis `1 + MARGE` c'est le premier ; le naïf dit lequel ; pas à pas, la bibliothèque a les bits du naïf jusqu'au pas d'avant, puis rend `Divergence` : le nombre de
/// pas et l'empreinte sont ceux d'avant le pas fautif ; en un seul appel de plus de pas, le même état (les pas d'avant restent faits) ; `avancer(0)` ne fait rien. Avec `u` joué, un `u` neuf non fini est une `Divergence` (`u = 1e308`,
/// `λ = 1e-300`) et ne l'est pas quand `u` est gelé.
///
/// Ne couvre pas : une divergence de la dendrite de la page (jamais vue : fiche, V-P5-MES-02).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn un_pas_qui_diverge_garde_l_etat_d_avant() {
    let mut r = Reglages { w0: 1.0, tau0: 1.0, lambda: 1000.0, d: 1.0, epsilon: 0.02, dx: 1.0, dt: 1.0 };
    r.dt = pas_de_temps_six(&r, 1.0, ModeU::Gele);
    let limite = 1.0 + MARGE;
    for (depart, premier, signe) in [
        (limite - 2.5e-6, None, 1.0),
        (limite, Some(1_u64), 1.0),
        (limite - 2.5e-6, None, -1.0),
        (limite, Some(1), -1.0),
    ] {
        let (phi, u) = (vec![signe * depart; 16], vec![-signe; 16]);
        let mut k = 0;
        let mut avant = naif_six(&r, 4, &phi, &u, ModeU::Gele, 0, None);
        loop {
            let apres = naif_six(&r, 4, &phi, &u, ModeU::Gele, k + 1, None);
            if apres.phi.iter().any(|x| x.abs() > limite) {
                break;
            }
            avant = apres;
            k += 1;
            assert!(k < 200, "la cellule ne franchit pas la marge");
        }
        let k = k + 1; // le pas fautif
        if let Some(p) = premier {
            assert_eq!(k, p);
        } else {
            assert!(k >= 2, "le pas fautif devait être au moins le deuxième (k = {k})");
        }
        let mut s = DendriteSix::new(r, 4, Domaine::Quart, &phi, &u, ModeU::Gele).unwrap();
        for _ in 0..k - 1 {
            s.avancer(1).unwrap();
        }
        assert_eq!(bits(s.phi()), bits(&avant.phi));
        let (emp, pas) = (s.empreinte(), s.pas_faits());
        assert_eq!(s.avancer(1), Err(E::Divergence));
        assert_eq!((s.pas_faits(), s.empreinte()), (pas, emp.clone()), "l'état doit être celui d'avant le pas fautif");
        assert_eq!(pas, k - 1);
        let mut t = DendriteSix::new(r, 4, Domaine::Quart, &phi, &u, ModeU::Gele).unwrap();
        assert_eq!(t.avancer(k + 5), Err(E::Divergence));
        assert_eq!((t.pas_faits(), t.empreinte()), (k - 1, emp));
        assert_eq!(t.avancer(0), Ok(()));
        assert_eq!(t.pas_faits(), k - 1);
    }
    let r = Reglages { lambda: 1e-300, dt: 1e-9, ..bon() };
    let phi = [0.5; 16];
    let mut d = DendriteSix::new(r, 4, Domaine::Quart, &phi, &[1e308; 16], ModeU::Joue).unwrap();
    let avant = d.empreinte();
    assert_eq!(d.avancer(1), Err(E::Divergence));
    assert_eq!((d.pas_faits(), d.empreinte()), (0, avant));
    let mut d = DendriteSix::new(r, 4, Domaine::Quart, &phi, &[1e308; 16], ModeU::Gele).unwrap();
    assert_eq!(d.avancer(1), Ok(()));
    assert_eq!(d.pas_faits(), 1);
}
