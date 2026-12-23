//! Étape P5 : le module commité `docs/givre.wasm` joue le métal à six bras du code natif, **au bit près** (« même empreinte partout »). Valeurs attendues : `references/etape-p5-valeurs.md`, identifiants `V-P5-M-xx`.
//!
//! Le module est lu sous Node (`tests/etape_p5/six-wasm.mjs`), par `docs/lecture.js` comme la page le lit, et comparé au six bras natif (`etape_p5_page_commun::SixNatif` : la bibliothèque, jamais `vitrine`). La CI joue ces tests sous
//! Linux et sous Windows : le même module y rend les mêmes bits que le code natif de chacun ; trois empreintes écrites (celles de `etape_p5_bras.rs`) relient les trois : natif Linux = natif Windows = module.
//! Étiquettes : « juste » = comparé au code natif et à la doc ; la forme du module est de la forme. Sans Node (hors de la CI), les tests qui le lancent ne vérifient rien.

mod etape_p5_page_commun;

use std::io::Write;
use std::process::{Command, Stdio};

use etape_p5_page_commun::p4::{MetalNatif, chemin_de_lecture, chemin_du_module, image_du_metal, racine};
use etape_p5_page_commun::{ABSENT, PAS, SixNatif, e5, hache_des_champs, hexa, lancer_le_script};
use givre_lab::empreinte::sha256_hex;

/// Ce que `six-wasm.mjs` doit écrire pour ces arguments : le six bras natif joué morceau par morceau, lu comme le script le lit (voir son en-tête).
fn attendu_du_script(epsilon: u32, cote: u32, morceaux: &[u32], taille: usize) -> String {
    let nan = hexa(f64::NAN);
    let mut lignes = vec![
        format!("avant={nan},{nan},{nan},0,0,null,null,null"),
        "refus=1,1,2,2,1,1".to_string(),
        format!("apres_refus={nan},{nan},{nan},0,0"),
        "demarre=0".to_string(),
    ];
    let mut six = SixNatif::new(epsilon, cote);
    lignes.push(format!("reglages={}", six.reglages().iter().map(|x| hexa(*x)).collect::<Vec<_>>().join(",")));
    lignes.push(format!("quatre={nan},{nan},{nan},null,null,null"));
    for &morceau in morceaux {
        let joue = six.avancer(morceau);
        let (sites, rayon) = six.sites_et_rayon();
        lignes.push(format!(
            "morceau={joue};{};{PAS};{};{};{};{sites},{rayon};0,0,{ABSENT},{nan},1,{ABSENT},{ABSENT}",
            six.dendrite.pas_faits(),
            six.dendrite.empreinte(),
            six.mesures().iter().map(|x| hexa(*x)).collect::<Vec<_>>().join(","),
            hache_des_champs(six.dendrite.phi(), six.dendrite.u()),
        ));
    }
    let n = cote as usize * cote as usize;
    let (phi, u) = (six.dendrite.phi(), six.dendrite.u());
    lignes.push(format!("cases={},{},{nan},{nan},{nan},{nan},{nan},{nan}", hexa(phi[n - 1]), hexa(u[n - 1])));
    let image = image_du_metal(cote as usize, phi, u, 0.65, taille);
    lignes.push(format!("image={taille}x{taille},Uint8ClampedArray,{}", sha256_hex(&image)));
    let mut metal = MetalNatif::new(50_000, 128);
    metal.avancer(3);
    lignes.push(format!("metal=0,{nan},{nan},{nan},null,null,null,objet,{}", metal.dendrite.empreinte()));
    lignes.push(format!("autre=1,{nan},{nan},{nan},null,null,null"));
    lignes.join("\n") + "\n"
}

/// Lance le script et exige qu'il réussisse ; rend sa sortie standard.
fn jouer(epsilon: u32, cote: u32, morceaux: &[u32], taille: usize) -> String {
    let liste: Vec<String> = morceaux.iter().map(u32::to_string).collect();
    let arguments = [
        chemin_du_module(),
        chemin_de_lecture(),
        epsilon.to_string(),
        cote.to_string(),
        liste.join(","),
        taille.to_string(),
    ];
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let sortie = lancer_le_script("six-wasm.mjs", &arguments);
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(sortie.status.success(), "six-wasm.mjs {arguments:?} : {:?}, sortie d'erreur : {erreur}", sortie.status);
    String::from_utf8_lossy(&sortie.stdout).into_owned()
}

/// forme : le module exporte les quatre fonctions du six bras avec leurs signatures (V-P5-M-01) : `givre_six_demarrer (i32, i32) -> i32`, `givre_six_reglage (i32) -> f64`, `givre_six_mesure (i32) -> f64`,
/// `givre_six_case (i32, i32) -> f64` ; il exporte **exactement** les quarante-deux fonctions de la vitrine (les trente-huit d'avant et ces quatre) plus `memory`, sans importation.
///
/// Ne couvre pas : ce que les fonctions calculent (voir `node_joue_les_six_bras_comme_le_natif`) ; les autres tests de forme du module sont ceux de `etape_5_artefact.rs`.
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn le_module_exporte_les_quatre_fonctions_du_six_bras() {
    let module = e5::analyser(&e5::lire_module());
    assert_eq!(module.importations, 0);
    let noms: std::collections::BTreeSet<&str> =
        module.exportations.iter().filter(|e| e.genre == 0).map(|e| e.nom.as_str()).collect();
    let toutes: Vec<&(&str, &[u8], &[u8])> = e5::FONCTIONS
        .iter()
        .chain(e5::FONCTIONS_Z1.iter())
        .chain(e5::FONCTIONS_D3.iter())
        .chain(e5::FONCTIONS_V7.iter())
        .chain(e5::FONCTIONS_G3.iter())
        .chain(e5::FONCTIONS_V8.iter())
        .chain(e5::FONCTIONS_P4.iter())
        .chain(e5::FONCTIONS_P5.iter())
        .collect();
    assert_eq!(toutes.len(), 42, "la liste écrite dans etape_5_commun a quarante-deux fonctions");
    assert_eq!(noms.len(), 42, "le module exporte {} fonctions : {noms:?}", noms.len());
    for (nom, parametres, resultats) in toutes {
        let exportation = module
            .exportations
            .iter()
            .find(|e| e.genre == 0 && e.nom == *nom)
            .unwrap_or_else(|| panic!("la fonction {nom} n'est pas exportée"));
        let type_ = *module.fonctions.get(exportation.indice as usize).expect("l'indice de la fonction");
        let (obtenus, rendus) = module.types.get(type_ as usize).expect("le type");
        assert_eq!(obtenus.as_slice(), *parametres, "{nom} : paramètres");
        assert_eq!(rendus.as_slice(), *resultats, "{nom} : résultats");
    }
    let p5: Vec<(&str, Vec<u8>, Vec<u8>)> =
        e5::FONCTIONS_P5.iter().map(|(n, p, r)| (*n, p.to_vec(), r.to_vec())).collect();
    assert_eq!(
        p5,
        [
            ("givre_six_demarrer", vec![e5::I32, e5::I32], vec![e5::I32]),
            ("givre_six_reglage", vec![e5::I32], vec![e5::F64]),
            ("givre_six_mesure", vec![e5::I32], vec![e5::F64]),
            ("givre_six_case", vec![e5::I32, e5::I32], vec![e5::F64]),
        ],
        "les quatre signatures de la doc"
    );
}

/// juste : **le module commité, sous Node, joue le six bras du code natif au bit près** (V-P5-M-02), lu par `docs/lecture.js` comme la page le lit. Pour chaque cas, le script lit le module **neuf** (les lecteurs du six bras rendent
/// `NaN`, `lecture.js` rend `null`), essaie six démarrages refusés (rien ne démarre), démarre, lit les quatorze réglages (bits), vérifie que les lecteurs du métal à quatre bras ne voient pas le six bras, puis **après chaque morceau** :
/// ce que rend `givre_avancer`, le temps, la durée, **l'empreinte** (celle de `DendriteSix::empreinte()` native), les onze mesures (bits : les deux pointes, l'écart, les relevés, les deux vitesses), **les champs `φ` et `u` entiers**
/// (leurs bits), les sites et le rayon, et ce que rendent les fonctions d'avant ; à la fin les cases hors de portée, **l'image de `imageDuMetal`** tirée des champs du six bras (contre l'image de la doc réécrite en Rust), un métal à
/// quatre bras qui remplace le six bras (son empreinte à 3 pas est celle du natif de P4 : **les quatre bras ne bougent pas**), et un `givre_demarrer(1, 0)` qui remplace un six bras. Les cas : les quatre `ε` de la page et un `ε` hors
/// de sa grille (0,023 456), les côtés 128, 131 (impair), 200 et 256, des morceaux de 0, 1, 499, 500, 501 pas, jusqu'à 1 600 pas, et une taille d'image impaire. **Les trois empreintes écrites** de `etape_p5_bras.rs` (obtenues en natif)
/// sont dans ce que le module écrit : `(0,025 ; 128 ; 1 000 pas)`, `(0,02 ; 131 ; 750)`, `(0,0275 ; 256 ; 300)`.
///
/// Ne couvre pas : les longues croissances (jusqu'au mur : voir `etape_p5_vitrine.rs`, natif) ; une faute que le module et le natif feraient ensemble (la dendrite elle-même est éprouvée par les tests du cœur) ; la page dans un
/// navigateur.
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn node_joue_les_six_bras_comme_le_natif() {
    if !e5::node_est_la() {
        return;
    }
    let cas: [(u32, u32, &[u32], usize, &str); 5] = [
        (
            25_000,
            128,
            &[0, 1, 498, 1, 500, 600],
            96,
            "9f203c42bf2898bd0fa9748c6fab0eb0f010f5942c95b8bb16937bc288a7cec3",
        ),
        (20_000, 131, &[499, 1, 250, 251], 63, "77743336ddd54bec66ffdcabf4ce4de913150ad3ca195f0009f07ad835a3f9c2"),
        (27_500, 256, &[300, 201], 128, "d26f071fedd87e84dae1241da3954637502c4ba5a0b4f4957c783248c0f0ebc9"),
        (22_500, 200, &[1_100], 100, ""),
        (23_456, 128, &[1, 1_500], 32, ""),
    ];
    for (epsilon, cote, morceaux, taille, empreinte) in cas {
        let ecrit = jouer(epsilon, cote, morceaux, taille);
        assert_eq!(
            ecrit,
            attendu_du_script(epsilon, cote, morceaux, taille),
            "ε {epsilon} ppm, côté {cote}, morceaux {morceaux:?}"
        );
        assert!(ecrit.contains(empreinte), "ε {epsilon} ppm, côté {cote} : l'empreinte écrite {empreinte} manque");
    }
}

/// forme : le script refuse des arguments faux avec le code de sortie 1 et un message sur la sortie d'erreur, sans rien écrire sur la sortie standard (V-P5-M-03) : fichier absent, fichier qui n'est pas un module, `lecture.js` absent,
/// trop ou trop peu d'arguments, un nombre qui n'est pas un entier de 32 bits non signé, une liste de morceaux avec un élément vide, et un démarrage que le module refuse (le côté 127, `ε` = 0,05 que seul le métal à quatre bras accepte).
///
/// Ne couvre pas : les arguments justes (voir `node_joue_les_six_bras_comme_le_natif`).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn le_script_des_six_bras_refuse_des_arguments_faux() {
    if !e5::node_est_la() {
        return;
    }
    let module = chemin_du_module();
    let lecture = chemin_de_lecture();
    let absent = racine().join("docs").join("n-existe-pas.wasm");
    let absent = absent.to_str().expect("chemin en UTF-8");
    let pas_un_module = racine().join("Cargo.toml");
    let pas_un_module = pas_un_module.to_str().expect("chemin en UTF-8");
    let (m, l) = (module.as_str(), lecture.as_str());
    let cas: [&[&str]; 12] = [
        &[absent, l, "25000", "128", "1", "8"],
        &[pas_un_module, l, "25000", "128", "1", "8"],
        &[m, "absent.js", "25000", "128", "1", "8"],
        &[],
        &[m, l, "25000", "128", "1"],
        &[m, l, "25000", "128", "1", "8", "en trop"],
        &[m, l, "-1", "128", "1", "8"],
        &[m, l, "25000", "abc", "1", "8"],
        &[m, l, "25000", "128", "1,,2", "8"],
        &[m, l, "25000", "128", "1", "4294967296"],
        &[m, l, "25000", "127", "1", "8"],
        &[m, l, "50000", "128", "1", "8"],
    ];
    for arguments in cas {
        let sortie = lancer_le_script("six-wasm.mjs", arguments);
        assert_eq!(sortie.status.code(), Some(1), "arguments {arguments:?}");
        assert!(sortie.stdout.is_empty(), "arguments {arguments:?} : la sortie standard n'est pas vide");
        assert!(!sortie.stderr.is_empty(), "arguments {arguments:?} : aucun message d'erreur");
    }
}

/// forme : les scripts de Node de l'étape sont du JavaScript valide (modules) : `node --check`, le texte leur étant passé sur l'entrée standard (V-P5-M-04). Le contrôle est sauté, comme les autres, quand Node est absent hors de la CI.
///
/// Ne couvre pas : ce que font les scripts (voir les autres tests).
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn les_scripts_des_six_bras_sont_du_javascript_valide() {
    if !e5::node_est_la() {
        return;
    }
    for script in ["six-wasm.mjs", "six-pur.mjs", "six-absurde.mjs"] {
        let texte = std::fs::read_to_string(racine().join("tests").join("etape_p5").join(script))
            .unwrap_or_else(|erreur| panic!("{script} se lit : {erreur}"));
        let mut node = Command::new("node")
            .args(["--input-type=module", "--check"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("Node se lance");
        node.stdin.take().expect("entrée standard de Node").write_all(texte.as_bytes()).expect("écriture du script");
        let sortie = node.wait_with_output().expect("Node se termine");
        assert!(sortie.status.success(), "{script} n'est pas valide : {}", String::from_utf8_lossy(&sortie.stderr));
    }
}

/// juste : **jamais de panique dans le module, sous Node** (V-P5-M-05). `tests/etape_p5/six-absurde.mjs` fait, sur le module commité, 500 tours d'appels tirés (graine écrite dans le script) des quatre fonctions du six bras, de celles
/// du métal à quatre bras et des fonctions d'avant, avec des arguments absurdes (0, 1, 13, 14, 127, 128, 256, 257, 19 999, 20 000, 27 500, 27 501, `u32::MAX`, et des nombres tirés) ; une panique dans le module est une instruction
/// `unreachable` que Node rattrape : le script la compterait. Il écrit le nombre d'appels, le nombre d'exceptions (0) et le SHA-256 de tout ce que le module a rendu : **le même que celui de la même suite rejouée sur le code natif**
/// (`attendu_de_l_absurde`).
///
/// Ne couvre pas : la mémoire au plus grand côté sous Node ; un appel qui épuiserait la mémoire.
#[test]
#[cfg_attr(not(feature = "etape-p5"), ignore)]
fn node_ne_panique_jamais_sur_des_appels_absurdes_a_six_bras() {
    if !e5::node_est_la() {
        return;
    }
    let module = chemin_du_module();
    let sortie = lancer_le_script("six-absurde.mjs", &[module.as_str()]);
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(sortie.status.success(), "six-absurde.mjs : {:?}, sortie d'erreur : {erreur}", sortie.status);
    assert_eq!(String::from_utf8_lossy(&sortie.stdout), etape_p5_page_commun::attendu_de_l_absurde());
}
