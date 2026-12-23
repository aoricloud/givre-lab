//! Étape P5 : les fautes plausibles du schéma à six bras se voient. Le naïf des aides sait commettre treize fautes ; ce fichier affirme, pour chacune, ce qu'elle change : les bits (contre la bibliothèque), les miroirs, la
//! transposition `ε ↔ −ε`, la vitesse des fronts droits. Valeurs attendues : `references/etape-p5-valeurs.md`, identifiants `V-P5-FAUTE-xx`.

mod etape_p5_commun;

use etape_p5_commun::*;

/// Ce qu'une faute change : `[les bits d'un petit cas, les miroirs (au moins un couple sur huit), la transposition ε ↔ −ε (au moins un couple), la vitesse d'un front droit hors tolérance]`.
fn vues(f: Faute) -> [bool; 4] {
    let (miroirs, transposition) = symetries_perdues(Some(f));
    [
        bits_differents(Some(f)),
        miroirs.iter().any(|p| *p),
        transposition.iter().any(|p| *p),
        front_hors_tolerance(Some(f)),
    ]
}

/// Vrai si le naïf avec cette faute sort de la tolérance d'un des deux fronts droits (`dx = 0,5`, `(λ, λΔ) = (2 ; 0,1)`, boîte 24, `t_a = 10`, `ε = 0,02` : les tolérances 9,3e-3 et 1,02e-2 de `etape_p5_exact.rs`), ou si le front
/// disparaît (NaN).
fn front_hors_tolerance(faute: Option<Faute>) -> bool {
    [(0_u8, 9.3e-3), (1, 1.02e-2)].iter().any(|&(direction, tol)| {
        let (e, _) = front_droit_six(Moteur::Naif(faute), 0.02, 0.5, 24.0, 10.0, 2.0, 0.1, direction);
        e.is_nan() || e.abs() > tol
    })
}

/// La table attendue, écrite à la main d'après ce que chaque faute fait (fiche, V-P5-FAUTE-01).
fn attendue() -> Vec<(Faute, [bool; 4])> {
    vec![
        // ε → −ε partout : un autre état, les deux fronts échangent leurs vitesses (écart de 4 %) ; reste cohérent avec ses symétries
        (Faute::SigneAnisotropie, [true, false, false, true]),
        // la face y comme la face x : le front de normale y prend la vitesse du front de normale x ; la transposition ε ↔ −ε se perd
        (Faute::FaceYMemeSigne, [true, false, true, true]),
        // ac de signe faux : τ faux sur les deux fronts (écarts de +7,5 % et −8,5 %) ; la faute est la même des deux côtés de la transposition, qui tient donc
        (Faute::CentreSigneFaux, [true, false, false, true]),
        // les termes croisés sont nuls sur un front droit : aucune de ces quatre fautes ne s'y voit ; elles gardent les symétries
        (Faute::CroiseDeQuatreBras, [true, false, false, false]),
        (Faute::CroiseSigneFaux, [true, false, false, false]),
        (Faute::DixPositif, [true, false, false, false]),
        (Faute::SixPourDouze, [true, false, false, false]),
        (Faute::TermesCroisesOublies, [true, false, false, false]),
        // τ sans anisotropie : la vitesse des deux fronts est fausse de 2 %
        (Faute::TauSansAnisotropie, [true, false, false, true]),
        // la garde à 1e-12 : seul le cas du gradient minuscule la voit
        (Faute::GardeSeuilFaux, [true, false, false, false]),
        // C6 en chaîne : d'autres arrondis ; C6(t, s) n'est plus −C6(s, t) au bit près
        (Faute::CubeEnChaine, [true, false, true, false]),
        // sans paires : les miroirs se perdent ; la somme de u en chaîne perd aussi la transposition, le gradient transverse en chaîne non (sa chaîne est écrite de la même façon sur les deux faces)
        (Faute::SansPairesU, [true, true, true, false]),
        (Faute::SansPairesGt, [true, true, false, false]),
    ]
}

/// juste : (V-P5-FAUTE-01) la table des fautes est AFFIRMÉE EN ENTIER : pour chacune des treize fautes de `TOUTES_LES_FAUTES`, dans l'ordre, ce qu'elle change est exactement ce que la table écrite à la main dit : les bits d'un des
/// trois petits cas (toutes), les miroirs (les deux fautes sans paires seulement), la transposition `ε ↔ −ε` (la face `y` de même signe, `C6` en chaîne, la somme de `u` sans paires), la vitesse d'un front droit (le signe
/// de `ε`, la face `y` de même signe, `ac` de signe faux, `τ` sans anisotropie). Les cinq fautes du terme croisé ne se voient que par les bits : sur un front droit le terme croisé est nul (c'est `h6_est_la_formule_du_modele` qui tient
/// sa formule). Le naïf sans faute ne change rien (`[false; 4]`).
///
/// Ne couvre pas : une faute qui ne serait pas dans la liste (les mutants du juge en éprouvent d'autres : `MODELE.md`, étape P5).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn la_table_des_fautes_a_six_bras_en_entier() {
    assert!(!bits_differents(None), "le naïf de la doc donne les bits de la bibliothèque");
    assert!(!front_hors_tolerance(None), "le naïf de la doc tient les fronts droits");
    let attendue = attendue();
    assert_eq!(attendue.iter().map(|(f, _)| *f).collect::<Vec<_>>(), TOUTES_LES_FAUTES.to_vec());
    // une faute par fil : le test dure le temps de la plus longue
    let observee: Vec<(Faute, [bool; 4])> = std::thread::scope(|fils| {
        let taches: Vec<_> = TOUTES_LES_FAUTES.iter().map(|f| fils.spawn(move || (*f, vues(*f)))).collect();
        taches.into_iter().map(|t| t.join().expect("le calcul d'une faute")).collect()
    });
    assert_eq!(observee, attendue);
}
