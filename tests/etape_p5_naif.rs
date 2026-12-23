//! Étape P5 : la dendrite à six bras de la bibliothèque contre le naïf écrit d'après la doc (`etape_p5_commun::naif_six`), au bit près ; la graine ronde, les deux pointes, l'écart des bras et l'écriture canonique à la main.
//! Valeurs attendues : `references/etape-p5-valeurs.md`, identifiants `V-P5-NAIF-xx`, `V-P5-POINTE-xx`, `V-P5-EMP-01`.

mod etape_p5_commun;

use etape_p5_commun::*;
use givre_lab::dendrite::{Dendrite, Domaine, ModeU, Reglages};
use givre_lab::dendrite_six::{DendriteSix, PAS_DU_RAYON};
use givre_lab::empreinte::sha256_hex;

/// juste : (V-P5-NAIF-01) pour 24 graines (côté `n` de 3 à 17, domaine entier ou quart, `W0` de 0,5 à 2, `tau0` de 0,5 à 3, `lambda` de 0,2 à 4, `D` de 0,2 à 3, **`ε` de −0,028 à 0,028** (les deux signes), `dx` de 0,3 à 1,2, `u` joué
/// ou gelé, `dt` de 0,3 à 1 fois la borne de la doc), depuis un état tiré (`φ` dans `[-1, 1]`, `u` dans `[-1, 0,3]`), la bibliothèque donne après 1, 2, 9 et 30 pas **exactement les bits** du naïf écrit dans les aides d'après la doc
/// du module (« Le schéma, à la lettre » : une boucle par case, les flux recalculés case par case, les constantes recalculées). Un `u` gelé garde ses bits. Le naïf ne partage aucune ligne avec la bibliothèque.
///
/// Ne couvre pas : la justesse du schéma lui-même (voir `etape_p5_exact.rs` : le modèle, l'ancre `ε = 0`, les fronts droits) ; les grandes grilles (voir `etape_p5_bras.rs`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn six_egale_au_naif_bit_pour_bit() {
    let mut g = Lcg(20_261_218_006);
    for graine in 0..24 {
        let n = 3 + (graine * 7) % 15;
        let domaine = if graine % 2 == 0 { Domaine::Entier } else { Domaine::Quart };
        let mode = if graine % 3 == 0 { ModeU::Gele } else { ModeU::Joue };
        let base = Reglages {
            w0: g.entre(0.5, 2.0),
            tau0: g.entre(0.5, 3.0),
            lambda: g.entre(0.2, 4.0),
            d: g.entre(0.2, 3.0),
            epsilon: g.entre(-0.028, 0.028),
            dx: g.entre(0.3, 1.2),
            dt: 1.0,
        };
        let phi: Vec<f64> = (0..n * n).map(|_| g.entre(-1.0, 1.0)).collect();
        let u: Vec<f64> = (0..n * n).map(|_| g.entre(-1.0, 0.3)).collect();
        let u_max = u.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let r = Reglages { dt: g.entre(0.3, 1.0) * pas_de_temps_six(&base, u_max, mode), ..base };
        for pas in [1_u64, 2, 9, 30] {
            let lib = simuler_six(&r, n, domaine, &phi, &u, mode, pas);
            let naif = naif_six(&r, n, &phi, &u, mode, pas, None);
            assert_eq!(bits(&lib.phi), bits(&naif.phi), "graine {graine} ({r:?}, n = {n}, {mode:?}), {pas} pas : φ");
            assert_eq!(bits(&lib.u), bits(&naif.u), "graine {graine}, {pas} pas : u");
            if mode == ModeU::Gele {
                assert_eq!(bits(&lib.u), bits(&u), "graine {graine} : u gelé a changé");
            }
        }
    }
}

/// juste : (V-P5-NAIF-02) la graine ronde à six bras **est celle de P2** : pour le quart et le domaine entier, `n` = 9, 12 et 31, `DendriteSix::graine_ronde` rend les bits de la graine recalculée à la main d'après la doc
/// (`etape_p2_commun::graine_ronde_naive`) et ceux de `Dendrite::graine_ronde` (P2), zéro pas fait ; les accesseurs rendent ce qui a été donné (`n`, les réglages, le domaine, le mode, `temps = pas × dt`).
///
/// Ne couvre pas : les refus de la graine (voir `etape_p5_refus.rs`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn graine_ronde_a_six_bras_est_celle_de_p2() {
    for domaine in [Domaine::Quart, Domaine::Entier] {
        for n in [9_usize, 12, 31] {
            let r = reglages_de_la_page(0.02);
            let d = DendriteSix::graine_ronde(r, n, domaine, 0.65, 5.5, ModeU::Joue).unwrap();
            let (phi, u) = p2::graine_ronde_naive(&r, n, domaine, 0.65, 5.5);
            assert_eq!((bits(d.phi()), bits(d.u())), (bits(&phi), bits(&u)), "{domaine:?}, n = {n}");
            // la graine de P2 avec les mêmes réglages (P2 accepte ce dt : sa borne, celle de l'ordre 4, est plus grande)
            let quatre = Dendrite::graine_ronde(r, n, domaine, 0.65, 5.5, ModeU::Joue).unwrap();
            assert_eq!((bits(d.phi()), bits(d.u())), (bits(quatre.phi()), bits(quatre.u())));
            assert_eq!(
                (d.n(), d.reglages(), d.domaine(), d.mode(), d.pas_faits(), d.temps()),
                (n, r, domaine, ModeU::Joue, 0, 0.0)
            );
        }
    }
    let r = reglages_de_la_page(0.025);
    let mut d = DendriteSix::graine_ronde(r, 12, Domaine::Quart, 0.65, 5.5, ModeU::Gele).unwrap();
    d.avancer(7).unwrap();
    assert_eq!((d.pas_faits(), d.temps().to_bits(), d.mode()), (7, (7.0 * r.dt).to_bits(), ModeU::Gele));
}

/// juste : (V-P5-POINTE-01) les deux pointes et l'écart, à la lettre de la doc (« Les deux pointes et l'écart des bras »). (a) Sur un champ **linéaire le long du rayon à 60°** (`φ[i][j] = (R − ((j + 0,5) · 0,5 + (i + 0,5) · √3/2)) / R`
/// ramené dans `[-1, 1]`, quart de 40 cases, `R` = 7 ; 12,3 et 18 cases) : l'interpolation entre les centres est exacte pour un champ linéaire, donc `pointe_oblique() = R · dx` à `1e-12` près (`dx` = 0,8 et 0,37), et la pointe
/// d'axe vaut `(2 R − √3/2) · dx` (le zéro du même champ sur la ligne 0, `y = 0,5` case) à `1e-12` près, d'où l'écart `(oblique − axe) / axe` **au bit près** de ces deux nombres. (b) Sur 6 états d'une croissance (la graine ronde de la
/// page dans un quart de 48 cases, `ε` = 0,0275 et −0,02, après 0, 150 et 400 pas) : `position_pointe()` est, au bit près, le zéro de la ligne 0 par l'interpolation de P2 (`etape_p2_commun::position_ligne`), `pointe_oblique()` est, au
/// bit près, celle du naïf des aides (`pointe_oblique_naive`), et `ecart_des_bras()` vaut `(oblique − axe) / axe` au bit près. (c) Le pas du rayon est `PAS_DU_RAYON = 0,5` case. (d) `None` : dans le domaine entier (les trois
/// fonctions) ; pour un quart tout solide (pas de zéro : le rayon sort du quart) ; pour un quart tout liquide. (e) Le premier zéro compte : un anneau solide plus loin sur le rayon n'est pas regardé. (f) Le zéro est LARGE : un point du rayon où `φ` vaut exactement 0
/// (une marche `1` puis `+0.0`) est un croisement, et la pointe est ce point.
///
/// Ne couvre pas : que le rayon à 60° passe par la pointe du bras (elle en est à 0,75° à 1,5°, mesuré hors des tests : `MODELE.md`, étape P5).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn les_deux_pointes_a_la_lettre() {
    assert_eq!(PAS_DU_RAYON, 0.5);
    let n = 40;
    let s60 = sin_60();
    let plat = |r: f64| -> Vec<f64> {
        (0..n * n)
            .map(|k| {
                let (i, j) = (k / n, k % n);
                ((r - ((j as f64 + 0.5) * 0.5 + (i as f64 + 0.5) * s60)) / r).clamp(-1.0, 1.0)
            })
            .collect()
    };
    for dx in [0.8, 0.37] {
        for rayon in [7.0, 12.3, 18.0] {
            let mut r = Reglages::depuis_capillarite(1.0, 0.5, 1.0, 0.02, dx, 1.0);
            r.dt = pas_de_temps_six(&r, 0.5, ModeU::Gele);
            let d = DendriteSix::new(r, n, Domaine::Quart, &plat(rayon), &vec![-0.5; n * n], ModeU::Gele).unwrap();
            let oblique = d.pointe_oblique().expect("une pointe à 60°");
            let axe = d.position_pointe().expect("une pointe d'axe");
            assert!((oblique - rayon * dx).abs() < 1e-12, "R = {rayon}, dx = {dx} : oblique {oblique}");
            assert!((axe - (2.0 * rayon - s60) * dx).abs() < 1e-12, "R = {rayon}, dx = {dx} : axe {axe}");
            assert_eq!(d.ecart_des_bras().map(f64::to_bits), Some(((oblique - axe) / axe).to_bits()));
            assert_eq!(oblique.to_bits(), pointe_oblique_naive(n, d.phi(), dx).unwrap().to_bits());
        }
    }
    for epsilon in [0.0275, -0.02] {
        let mut d = six_de_la_page(epsilon, 48);
        for pas in [0_u64, 150, 250] {
            d.avancer(pas).unwrap();
            let axe = d.position_pointe();
            assert_eq!(axe.map(f64::to_bits), p2::position_ligne(&d.phi()[..48], 0.8).map(f64::to_bits), "{pas} pas");
            let oblique = d.pointe_oblique();
            assert_eq!(
                oblique.map(f64::to_bits),
                pointe_oblique_naive(48, d.phi(), 0.8).map(f64::to_bits),
                "{pas} pas"
            );
            let (axe, oblique) = (axe.expect("un bras d'axe"), oblique.expect("un bras à 60°"));
            assert!(oblique > 14.0 && oblique < 30.0 && axe > 14.0 && axe < 30.0, "{axe} {oblique}");
            assert_eq!(d.ecart_des_bras().map(f64::to_bits), Some(((oblique - axe) / axe).to_bits()));
        }
    }
    let r = reglages_de_la_page(0.02);
    let entier = DendriteSix::graine_ronde(r, 48, Domaine::Entier, 0.65, 15.0, ModeU::Joue).unwrap();
    assert_eq!((entier.position_pointe(), entier.pointe_oblique(), entier.ecart_des_bras()), (None, None, None));
    for valeur in [1.0, -1.0, 0.0] {
        let d = DendriteSix::new(r, 9, Domaine::Quart, &[valeur; 81], &[-0.65; 81], ModeU::Joue).unwrap();
        assert_eq!((d.position_pointe(), d.pointe_oblique(), d.ecart_des_bras()), (None, None, None), "φ = {valeur}");
    }
    // un anneau : solide jusqu'à 5 cases, liquide jusqu'à 12, solide au-delà : le premier zéro seul compte
    let anneau: Vec<f64> = (0..n * n)
        .map(|k| {
            let (i, j) = (k / n, k % n);
            let c = (j as f64 + 0.5) * 0.5 + (i as f64 + 0.5) * s60;
            if c > 12.0 { 1.0 } else { ((5.0 - c) / 5.0).clamp(-1.0, 1.0) }
        })
        .collect();
    let d = DendriteSix::new(r, n, Domaine::Quart, &anneau, &vec![-0.65; n * n], ModeU::Joue).unwrap();
    assert!((d.pointe_oblique().unwrap() - 5.0 * 0.8).abs() < 1e-12);
    // un zéro EXACT sur le rayon : φ = 1 sur les lignes 0 à 5, +0.0 au-dessus ; le premier point dont les deux lignes lues sont nulles vaut exactement 0 (large : `<= 0`), et le zéro interpolé tombe sur ce point
    let marche: Vec<f64> = (0..n * n).map(|k| if k / n < 6 { 1.0 } else { 0.0 }).collect();
    let d = DendriteSix::new(r, n, Domaine::Quart, &marche, &vec![-0.65; n * n], ModeU::Joue).unwrap();
    let m = (1..200_u32)
        .find(|m| (f64::from(*m) * 0.5 * s60 - 0.5).floor() >= 6.0)
        .expect("un point au-dessus de la ligne 6");
    assert_eq!(
        d.pointe_oblique().map(f64::to_bits),
        Some(((f64::from(m) * 0.5) * 0.8).to_bits()),
        "le zéro exact au point {m}"
    );
}

/// juste : (V-P5-EMP-01) l'écriture canonique à six bras, octet par octet, recalculée à la main : l'étiquette ASCII `P5SIX\n` (6 octets), `n` et le nombre de pas en `u64` petit-boutistes, un octet de domaine (0 entier, 1 quart), un
/// octet de mode (0 gelé, 1 joué), puis les `n²` valeurs de `φ` et les `n²` de `u`, chacune `to_bits()` sur 8 octets petit-boutistes ; l'empreinte est le SHA-256 de ces octets. Un quart de 5 cases après 3 pas (`u` joué), un domaine
/// entier de 4 cases après 0 pas (`u` gelé). Le signe d'un zéro est dans l'écriture (`+0.0` et `-0.0` donnent des octets différents).
///
/// Ne couvre pas : les empreintes de référence (voir `etape_p5_bras.rs`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn ecriture_canonique_a_six_bras_a_la_main() {
    let r = reglages_de_la_page(0.025);
    for (n, domaine, mode, pas) in [(5_usize, Domaine::Quart, ModeU::Joue, 3_u64), (4, Domaine::Entier, ModeU::Gele, 0)]
    {
        let mut d = DendriteSix::graine_ronde(r, n, domaine, 0.65, 2.0, mode).unwrap();
        d.avancer(pas).unwrap();
        let mut attendu = b"P5SIX\n".to_vec();
        attendu.extend_from_slice(&(n as u64).to_le_bytes());
        attendu.extend_from_slice(&pas.to_le_bytes());
        attendu.push(u8::from(domaine == Domaine::Quart));
        attendu.push(u8::from(mode == ModeU::Joue));
        for v in d.phi().iter().chain(d.u().iter()) {
            attendu.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        assert_eq!(attendu.len(), 6 + 8 + 8 + 2 + 16 * n * n);
        assert_eq!(d.ecriture_canonique(), attendu, "{domaine:?}");
        assert_eq!(d.empreinte(), sha256_hex(&attendu));
    }
    let plus = DendriteSix::new(r, 3, Domaine::Quart, &[0.0; 9], &[0.0; 9], ModeU::Gele).unwrap();
    let moins = DendriteSix::new(r, 3, Domaine::Quart, &[-0.0; 9], &[0.0; 9], ModeU::Gele).unwrap();
    assert_ne!(plus.empreinte(), moins.empreinte());
}
