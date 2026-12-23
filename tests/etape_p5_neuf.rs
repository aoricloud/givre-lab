//! Étape P5 : le six bras **avant tout démarrage**, dans un processus neuf (ce fichier n'a qu'un test : l'état global de la vitrine n'y a jamais été posé). Valeurs attendues : `references/etape-p5-valeurs.md`, identifiant `V-P5-V-10`.

use givre_lab::vitrine::*;

/// juste : avant tout démarrage (V-P5-V-10), `givre_six_reglage`, `givre_six_mesure` et `givre_six_case` rendent `NaN` pour tous leurs champs (de 0 à 15 et `u32::MAX`) ; un `givre_six_demarrer` refusé (codes 1 et 2) ne démarre
/// rien : le temps et la durée restent 0, les lecteurs `NaN`, l'empreinte nulle, `givre_avancer` ne joue rien ; les lecteurs du métal à quatre bras rendent `NaN` aussi. Puis un démarrage accepté pose l'état : le temps 0, la durée
/// 60 000, `ε` = 0,0225 lu au bit près (`22 500 / 10⁶`), le côté 128.
///
/// Ne couvre pas : le module WebAssembly neuf (voir `etape_p5_module.rs`, sous Node).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn avant_tout_demarrage_a_six_bras() {
    let rien = || {
        for champ in (0..16).chain([u32::MAX]) {
            assert!(givre_six_reglage(champ).is_nan(), "givre_six_reglage({champ})");
            assert!(givre_six_mesure(champ).is_nan(), "givre_six_mesure({champ})");
            assert!(givre_six_case(champ, 0).is_nan() && givre_six_case(0, champ).is_nan(), "givre_six_case, {champ}");
            assert!(givre_metal_reglage(champ).is_nan() && givre_metal_mesure(champ).is_nan());
        }
        assert_eq!((givre_temps(), givre_duree(), givre_sites(), givre_rayon(), givre_avancer(5)), (0, 0, 0, 0, 0));
        assert!((0..8).all(|i| givre_empreinte_mot(i) == 0));
    };
    rien();
    for (e, c, code) in
        [(19_999, 128, 1), (27_501, 128, 1), (0, 0, 1), (25_000, 127, 2), (25_000, 257, 2), (u32::MAX, u32::MAX, 1)]
    {
        assert_eq!(givre_six_demarrer(e, c), code, "givre_six_demarrer({e}, {c})");
    }
    rien();
    assert_eq!(givre_six_demarrer(22_500, 128), 0);
    assert_eq!((givre_temps(), givre_duree()), (0, 60_000));
    assert_eq!(givre_six_reglage(0).to_bits(), (22_500.0_f64 / 1_000_000.0).to_bits());
    assert_eq!(
        (givre_six_reglage(10), givre_six_mesure(1), givre_six_mesure(2), givre_six_mesure(3)),
        (128.0, 0.0, 0.0, 0.0)
    );
    assert!(givre_metal_reglage(0).is_nan());
}
