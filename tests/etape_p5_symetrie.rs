//! Étape P5 : les symétries de la dendrite à six bras, au bit près : les deux miroirs (exacts), la transposition (qui change `ε` en `−ε`, exactement), le quart (qui est le quart du domaine entier), et la preuve que les écritures
//! par paires sont nécessaires. Valeurs attendues : `references/etape-p5-valeurs.md`, identifiants `V-P5-SYM-xx`, `V-P5-QUART-01`.

mod etape_p5_commun;

use etape_p5_commun::*;
use givre_lab::dendrite::{Domaine, ModeU, Reglages};
use givre_lab::dendrite_six::DendriteSix;

/// juste : (V-P5-SYM-01) les deux miroirs (`x → −x`, `y → −y`) et leur composée sont exacts au bit près : depuis un état tiré à huit symétries (`etape_p2_commun::depart_symetrique`, des flottants à mantisse pleine), domaine entier de
/// 8 et 9 cases, sels 1 à 4, `ε` = 0,02 et −0,0275, `u` joué, la bibliothèque garde après 1, 2, 3, 10, 100 et 300 pas un état dont **chaque case a les bits de ses trois images** (`φ` et `u`). **Et la transposition n'est plus une
/// symétrie** : sur chacun des seize cas, au moins une case diffère de sa transposée à l'un de ces points (à l'ordre 4 de P2 elle était exacte : c'est ce que l'ordre 6 perd sur une grille carrée). À `ε = 0`, la transposition est
/// exacte aussi (c'est P2).
///
/// Ne couvre pas : un état de départ sans symétrie (voir `la_transposition_change_le_signe_d_epsilon`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn deux_miroirs_exacts_et_la_transposition_perdue() {
    for epsilon in [0.02, -0.0275, 0.0] {
        let r = reglages_de_symetrie(epsilon);
        for n in [8_usize, 9] {
            for sel in 1..=4_u64 {
                let (phi, u) = p2::depart_symetrique(n, sel);
                let mut d = DendriteSix::new(r, n, Domaine::Entier, &phi, &u, ModeU::Joue).unwrap();
                let mut transposition_perdue = false;
                let mut faits = 0;
                for pas in [1_u64, 2, 3, 10, 100, 300] {
                    d.avancer(pas - faits).unwrap();
                    faits = pas;
                    assert_eq!(
                        defauts_des_miroirs(n, d.phi()),
                        [0; 3],
                        "ε = {epsilon}, n = {n}, sel {sel}, {pas} pas : φ"
                    );
                    assert_eq!(
                        defauts_des_miroirs(n, d.u()),
                        [0; 3],
                        "ε = {epsilon}, n = {n}, sel {sel}, {pas} pas : u"
                    );
                    transposition_perdue |= defauts_de_la_transposition(n, d.phi()) > 0;
                }
                assert_eq!(
                    transposition_perdue,
                    epsilon != 0.0,
                    "ε = {epsilon}, n = {n}, sel {sel} : la transposition"
                );
            }
        }
    }
}

/// juste : (V-P5-SYM-02) **la transposition change `ε` en `−ε`, au bit près** : depuis un état tiré SANS symétrie (`φ` dans `[-1, 1]`, `u` dans `[-1, 0,2]`), pour 12 graines (côté de 5 à 14, domaine entier ou quart, `u` joué ou gelé,
/// `ε` de 0,005 à 0,028), l'état `X` joué avec `ε` puis transposé a exactement les bits du transposé de `X` joué avec `−ε`, après 1, 5 et 60 pas (`φ` et `u`) ; et joué avec le même `ε`, le transposé donne d'autres bits (les
/// deux bras ne sont pas interchangeables). C'est la symétrie `θ → 90° − θ` du modèle (`cos 6(90° − θ) = −cos 6θ`), que le schéma tient exactement parce que `C6(t, s) = −C6(s, t)` au bit près et que la face `y` se joue avec `−e`.
///
/// Ne couvre pas : la page, qui n'offre que `ε > 0` (le signe négatif n'existe que dans la bibliothèque).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn la_transposition_change_le_signe_d_epsilon() {
    let mut g = Lcg(60_090_030);
    for graine in 0..12 {
        let n = 5 + (graine * 4) % 10;
        let domaine = if graine % 2 == 0 { Domaine::Entier } else { Domaine::Quart };
        let mode = if graine % 3 == 0 { ModeU::Gele } else { ModeU::Joue };
        let epsilon = g.entre(0.005, 0.028);
        let phi: Vec<f64> = (0..n * n).map(|_| g.entre(-1.0, 1.0)).collect();
        let u: Vec<f64> = (0..n * n).map(|_| g.entre(-1.0, 0.2)).collect();
        let mut plus = Reglages { w0: 1.1, tau0: 1.3, lambda: 1.2, d: 0.8, epsilon, dx: 0.6, dt: 1.0 };
        plus.dt = pas_de_temps_six(&plus, 1.0, mode);
        let moins = Reglages { epsilon: -epsilon, ..plus };
        assert_eq!(pas_de_temps_six(&moins, 1.0, mode).to_bits(), plus.dt.to_bits(), "la borne ne dépend que de |ε|");
        let (phi_t, u_t) = (transposer(n, &phi), transposer(n, &u));
        for pas in [1_u64, 5, 60] {
            let a = simuler_six(&plus, n, domaine, &phi, &u, mode, pas);
            let b = simuler_six(&moins, n, domaine, &phi_t, &u_t, mode, pas);
            assert_eq!(bits(&transposer(n, &a.phi)), bits(&b.phi), "graine {graine}, {pas} pas : φ");
            assert_eq!(bits(&transposer(n, &a.u)), bits(&b.u), "graine {graine}, {pas} pas : u");
            let c = simuler_six(&plus, n, domaine, &phi_t, &u_t, mode, pas);
            assert_ne!(
                bits(&transposer(n, &a.phi)),
                bits(&c.phi),
                "graine {graine}, {pas} pas : le même ε ne commute pas"
            );
        }
    }
}

/// juste : (V-P5-SYM-03) les deux miroirs sont exacts sur la graine ronde au centre du domaine entier (`m` = 10, 13 et 24 cases de côté, `ε` = 0,025, les réglages de la page, graine de rayon `m dx / 5`) : chaque case a les bits de
/// ses trois images après 0, 50 et 400 pas (`φ` et `u`).
///
/// Ne couvre pas : une grande grille (le quart de la page est, lui, comparé au domaine entier : `le_quart_est_le_quart_du_domaine_entier_a_six_bras`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn deux_miroirs_exacts_sur_la_graine_ronde() {
    for m in [10_usize, 13, 24] {
        let r = reglages_de_la_page(0.025);
        let rayon = m as f64 * r.dx / 5.0;
        let mut d = DendriteSix::graine_ronde(r, m, Domaine::Entier, 0.65, rayon, ModeU::Joue).unwrap();
        for pas in [0_u64, 50, 350] {
            d.avancer(pas).unwrap();
            assert_eq!(defauts_des_miroirs(m, d.phi()), [0; 3], "m = {m}, après {} pas : φ", d.pas_faits());
            assert_eq!(defauts_des_miroirs(m, d.u()), [0; 3], "m = {m}, après {} pas : u", d.pas_faits());
        }
    }
}

/// juste : (V-P5-SYM-04) la règle des paires est NÉCESSAIRE : le naïf écrit SANS paires (la somme des quatre voisines de `u` en chaîne, ou le gradient transverse en chaîne) perd les miroirs sur au moins 6 des 8 couples (`n` = 8 ou
/// 9, sel 1 à 4, `ε = 0,02`, aux points 1, 2, 3, 10 et 100 pas) ; le naïf de la doc n'en perd aucun.
///
/// Ne couvre pas : les autres fautes (voir `etape_p5_fautes.rs`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn sans_paires_perd_les_miroirs() {
    assert_eq!(symetries_perdues(None), (vec![false; 8], vec![false; 8]), "le naïf de la doc garde tout");
    for faute in [Faute::SansPairesU, Faute::SansPairesGt] {
        let (miroirs, _) = symetries_perdues(Some(faute));
        let perdus = miroirs.iter().filter(|p| **p).count();
        assert!(perdus >= 6, "{faute:?} : les miroirs ne sont perdus que sur {perdus} couples sur 8");
    }
}

/// Le quart supérieur droit d'un champ entier de côté `2 n`.
fn quart_de(entier: &[f64], n: usize) -> Vec<f64> {
    let mut q = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            q.push(entier[(n + i) * (2 * n) + (n + j)]);
        }
    }
    q
}

/// juste : (V-P5-QUART-01) le quart calculé SEUL est, au bit près, le quart supérieur droit du domaine entier de côté `2 n` : la graine ronde de la page (`ε` = 0,0275 ; `Δ` = 0,65 ; rayon 6 ; `u` joué) dans un quart de 20 cases et
/// dans un domaine entier de 40, après 0, 1, 100 et 500 pas (`φ` et `u`) ; de même pour `ε = −0,02` et `u` gelé. C'est ce qui permet à la page de ne calculer que le quart et de montrer **les six bras** par miroir.
///
/// Ne couvre pas : un état de départ asymétrique (le quart n'a alors pas de sens).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn le_quart_est_le_quart_du_domaine_entier_a_six_bras() {
    for (epsilon, mode) in [(0.0275, ModeU::Joue), (-0.02, ModeU::Gele)] {
        let r = reglages_de_la_page(epsilon);
        let n = 20;
        let mut quart = DendriteSix::graine_ronde(r, n, Domaine::Quart, 0.65, 6.0, mode).unwrap();
        let mut entier = DendriteSix::graine_ronde(r, 2 * n, Domaine::Entier, 0.65, 6.0, mode).unwrap();
        for pas in [0_u64, 1, 99, 400] {
            quart.avancer(pas).unwrap();
            entier.avancer(pas).unwrap();
            assert_eq!(
                bits(quart.phi()),
                bits(&quart_de(entier.phi(), n)),
                "ε = {epsilon}, {} pas : φ",
                quart.pas_faits()
            );
            assert_eq!(bits(quart.u()), bits(&quart_de(entier.u(), n)), "ε = {epsilon}, {} pas : u", quart.pas_faits());
        }
        assert!(quart.phi().iter().filter(|p| **p > 0.0).count() > 60, "le cristal a poussé");
    }
}
