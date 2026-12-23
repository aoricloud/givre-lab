// La vitrine de Givre Lab (étape 5) : le module givre.wasm piloté par des nombres, dessiné sur un canvas. Z1 y ajoute la mesure de D
// par la corrélation ; D3 le claquage diélectrique (le curseur η) et la courbe D(η) calculée un amas à la fois ; V7 l'image nette des
// flocons de Reiter (chaque case un hexagone lisse, calculé par le module) sur un second canvas, sans `image-rendering: pixelated` ; G3 la neige de Gravner et Griffeath
// (un jeu de réglages nommé, quatre curseurs, ses mesures), jouée par la même boucle et dessinée par la même image nette ; P4 le métal (la dendrite à quatre bras du champ de phase : un curseur ε, un côté, ses mesures de
// pointe), joué par la même boucle et dessiné sur son propre canvas d'après les champs φ et u que la page lit dans le module.

import {
  formater,
  lireCorrelation,
  lireCourbe,
  lireEmpreinte,
  lireGraine,
  lireImage,
  lireImageNette,
  lireJeuxNeige,
  lireMesuresNeige,
  lireReglagesNeige,
  blocsCaches,
  blocsNeige,
  formaterReglage,
  imagesCachees,
  numeroDuModele,
  texteAvancement,
  texteDeLaFormeNeige,
  texteDuJeuNeige,
  texteFinNeige,
  texteMesuresNeige,
  texteRefusNeige,
  texteRepereEta,
  texteSourceNeige,
  blocsMetal,
  imageDuMetal,
  lireChampsMetal,
  lireMesuresMetal,
  lireReglagesMetal,
  texteFinMetal,
  texteMesuresMetal,
  texteRefusMetal,
  texteReglagesMetal,
  blocsSix,
  lireChampsSix,
  lireMesuresSix,
  lireReglagesSix,
  texteFinSix,
  texteMesuresSix,
  texteRefusSix,
  texteReglagesSix,
} from "./lecture.js";

// Huit appels de givre_empreinte_mot recalculent huit fois tout l'état : on lit l'empreinte au plus toutes les 500 ms.
const INTERVALLE_EMPREINTE_MS = 500;

// Le repère publié du zinc (Matsushita et coll. 1984) : une phrase, une constante, jamais une mesure du banc.
const ZINC_DIMENSION = 1.66;
const ZINC_DEMI_LARGEUR = 0.03;
const ZINC_PLAGE = 0.25;

// Le claquage : une unité de temps y coûte la relaxation du champ ; la page n'en joue qu'une par appel et rend la main quand BUDGET_IMAGE_MS sont écoulées.
const BUDGET_IMAGE_MS = 30;

// La neige : un pas coûte de l'ordre de la milliseconde en natif (mesuré dans un domaine de rayon 100, et autant par appel pour refaire l'image d'un pixel par case ; le module sous Node, de l'ordre du double pour l'image nette,
// n'était pas mesuré pour la neige quand ce fichier a été écrit) ; la page en joue par lots de PAS_PAR_APPEL_NEIGE et rend la main quand BUDGET_IMAGE_MS sont écoulées.
// Comme le claquage, une image de l'animation ne dure donc pas plus que ce budget (plus l'image nette) : un curseur de vitesse élevé ralentit la page, il ne la fige pas.
const PAS_PAR_APPEL_NEIGE = 5;

// La courbe D(η) : un amas par appel de givre_courbe_pas, avec une pause entre deux appels pour que la page se redessine. La taille et le
// nombre de graines sont ceux que le module accepte (jusqu'à 100 sites et de 2 à 8 graines).
const COURBE_TAILLE = 100;
const COURBE_GRAINES = 6;
const PAUSE_COURBE_MS = 20;

// L'image nette (modèles sur la grille hexagonale) : le module la calcule à la demande, `cote` pixels de côté, `sur × sur` échantillons par pixel (bornes du module :
// cote pair jusqu'à 2048, sur jusqu'à 4, cote × sur jusqu'à 4096). Pendant l'animation une image légère (768² échantillons : 26 ms pour le module sous Node, 28 ms avec la lecture) ; quand le
// scénario s'arrête, une image plus fine (3072² échantillons : 0,4 s sous Node) : le navigateur met ensuite le canvas à la taille de l'écran en le lissant, jamais en gros carrés.
const NETTE_COTE_ANIMATION = 384;
const NETTE_SUR_ANIMATION = 2;
const NETTE_COTE_FIN = 1024;
const NETTE_SUR_FIN = 3;

// Le métal : un pas coûte de l'ordre de 1,8 ms sous Node au plus grand côté (256 cases), et une image en lit les champs (2,6 ms) puis la dessine ; la page joue les pas un par un et rend la main quand BUDGET_IMAGE_MS sont
// écoulées (une image ne fige pas la page). L'image de l'animation est plus légère que celle de la fin.
const PAS_PAR_APPEL_METAL = 1;
const METAL_IMAGE_ANIMATION = 384;
const METAL_IMAGE_FIN = 768;

const canvas = document.getElementById("vitrine");
const canvasNette = document.getElementById("vitrine-nette");
const legendeNette = document.getElementById("legende-nette");
const choixModele = document.getElementById("modele");
const commandesNeige = document.getElementById("commandes-neige");
const menuJeuNeige = document.getElementById("jeu-neige");
const curseurNeigeRho = document.getElementById("neige-rho");
const curseurNeigeBeta = document.getElementById("neige-beta");
const curseurNeigeKappa = document.getElementById("neige-kappa");
const curseurNeigeMu = document.getElementById("neige-mu");
const valeurNeigeRho = document.getElementById("valeur-neige-rho");
const valeurNeigeBeta = document.getElementById("valeur-neige-beta");
const valeurNeigeKappa = document.getElementById("valeur-neige-kappa");
const valeurNeigeMu = document.getElementById("valeur-neige-mu");
const affichageSourceNeige = document.getElementById("source-neige");
const blocMesuresNeige = document.getElementById("mesures-neige-bloc");
const affichageReglagesNeige = document.getElementById("reglages-neige");
const affichageMesuresNeige = document.getElementById("mesures-neige");
const affichageFormeNeige = document.getElementById("forme-neige");
const commandesMetal = document.getElementById("commandes-metal");
const curseurMetalEpsilon = document.getElementById("metal-epsilon");
const valeurMetalEpsilon = document.getElementById("valeur-metal-epsilon");
const choixMetalCote = document.getElementById("metal-cote");
const choixMetalBras = document.getElementById("metal-bras");
const commandeMetalEpsilon = document.getElementById("commande-metal-epsilon");
const commandeSixEpsilon = document.getElementById("commande-six-epsilon");
const curseurSixEpsilon = document.getElementById("six-epsilon");
const valeurSixEpsilon = document.getElementById("valeur-six-epsilon");
const legendeSix = document.getElementById("legende-six");
const canvasMetal = document.getElementById("vitrine-metal");
const legendeMetal = document.getElementById("legende-metal");
const blocMesuresMetal = document.getElementById("mesures-metal-bloc");
const affichageReglagesMetal = document.getElementById("reglages-metal");
const affichageMesuresMetal = document.getElementById("mesures-metal");
const commandeEta = document.getElementById("commande-eta");
const curseurEta = document.getElementById("eta");
const valeurEta = document.getElementById("valeur-eta");
const champGraine = document.getElementById("graine");
const boutonRelancer = document.getElementById("relancer");
const curseurVitesse = document.getElementById("vitesse");
const valeurVitesse = document.getElementById("valeur-vitesse");
const affichageTemps = document.getElementById("temps");
const affichageEmpreinte = document.getElementById("empreinte");
const affichageMesures = document.getElementById("mesures");
const affichageEtat = document.getElementById("etat");
const boutonMesurer = document.getElementById("mesurer");
const canvasCourbe = document.getElementById("courbe");
const affichageResultat = document.getElementById("resultat");
const blocZinc = document.getElementById("bloc-zinc");
const marqueD = document.getElementById("marque-d");
const affichageCompatible = document.getElementById("compatible");
const affichageHorsBarre = document.getElementById("hors-barre");
const blocRepereEta = document.getElementById("bloc-repere-eta");
const affichageRepereEta = document.getElementById("repere-eta");
const affichageEcartEta = document.getElementById("ecart-eta");
const affichagePasUnAccord = document.getElementById("pas-un-accord");
const boutonCalculerCourbe = document.getElementById("calculer-courbe");
const affichageAvancement = document.getElementById("avancement-courbe");
const canvasCourbeEta = document.getElementById("courbe-eta");
const contexte = canvas.getContext("2d");
const contexteNette = canvasNette.getContext("2d");
const contexteCourbe = canvasCourbe.getContext("2d");
const contexteCourbeEta = canvasCourbeEta.getContext("2d");
const contexteMetal = canvasMetal.getContext("2d");

let m = null;
let enCours = false;
let derniereEmpreinte = -Infinity;
let minuterieCourbe = null;
// Le modèle en cours est celui du dernier démarrage réussi, pas celui des commandes : une graine invalide laisse l'ancien modèle tourner.
let claquageEnCours = false;
let etaDuModele = 0;
// De même pour la neige : elle tourne si le dernier démarrage réussi est celui de la neige, quels que soient les curseurs. Les jeux nommés sont lus dans le module (aucun réglage n'est écrit dans la page).
let neigeEnCours = false;
let jeuxNeige = [];
// De même pour le métal : il tourne si le dernier démarrage réussi est celui du métal, quels que soient le curseur ε et le côté choisis depuis.
let metalEnCours = false;
// Et pour ses six bras : `sixEnCours` est vrai quand le dernier démarrage réussi est celui du métal à six bras (`givre_six_demarrer` a rendu 0), quel que soit le nombre de bras choisi depuis. `metalEnCours` est vrai pour les
// deux métaux (le même panneau, le même canvas) ; `sixEnCours` dit lequel le module fait tourner, donc par quelles fonctions le lire.
let sixEnCours = false;

/** Vrai si le modèle choisi est le claquage (le curseur η donne alors le modèle 4 + η). */
function claquageChoisi() {
  return choixModele.value === "claquage";
}

/** L'exposant η du curseur, un entier de 0 à 3. */
function etaChoisi() {
  return Number(curseurEta.value);
}

/** Vrai si le modèle choisi est la neige (les quatre curseurs et le jeu nommé donnent alors son démarrage, pas `givre_demarrer`). */
function neigeChoisie() {
  return choixModele.value === "neige";
}

/** Vrai si le modèle choisi est le métal (le curseur ε et le côté donnent alors son démarrage, pas `givre_demarrer`). */
function metalChoisi() {
  return choixModele.value === "metal";
}

/** Le nombre de bras choisi dans le panneau du métal : 4 ou 6 (une commande : ce que le prochain démarrage du métal demandera). */
function brasChoisis() {
  return Number(choixMetalBras.value);
}

/** Pose une image lue dans le module sur un canvas, aux dimensions qu'elle a maintenant. */
function poser(cible, contexteCible, { largeur, hauteur, rgba }) {
  if (largeur === 0 || hauteur === 0) {
    return;
  }
  if (cible.width !== largeur || cible.height !== hauteur) {
    cible.width = largeur;
    cible.height = hauteur;
  }
  contexteCible.putImageData(new ImageData(rgba, largeur, hauteur), 0, 0);
}

/**
 * Dessine l'image de l'état courant : l'image nette (des hexagones lisses, sur le canvas sans `pixelated`) pour les modèles sur la grille hexagonale, l'image d'un pixel par case
 * (sur le canvas qui agrandit sans lisser) pour les autres : la DLA et le claquage, dont c'est la vraie géométrie. `fin` vaut vrai quand l'animation s'arrête : l'image nette est alors plus fine.
 */
function dessiner(fin) {
  if (metalEnCours) {
    dessinerLeMetal(fin);
    return;
  }
  const nette = lireImageNette(m, fin ? NETTE_COTE_FIN : NETTE_COTE_ANIMATION, fin ? NETTE_SUR_FIN : NETTE_SUR_ANIMATION);
  const caches = imagesCachees(nette.code);
  canvas.hidden = caches.carree;
  canvasNette.hidden = caches.nette;
  legendeNette.hidden = caches.nette;
  if (nette.code === 0) {
    poser(canvasNette, contexteNette, nette);
  } else {
    poser(canvas, contexte, lireImage(m));
  }
}

/** Dessine le métal sur son canvas : les champs lus dans le module, l'image tirée par `imageDuMetal` (plus fine quand l'animation s'arrête) ; les deux autres canvas sont cachés. */
function dessinerLeMetal(fin) {
  canvas.hidden = true;
  canvasNette.hidden = true;
  legendeNette.hidden = true;
  const champs = sixEnCours ? lireChampsSix(m) : lireChampsMetal(m);
  if (champs !== null) {
    poser(canvasMetal, contexteMetal, imageDuMetal(champs, fin ? METAL_IMAGE_FIN : METAL_IMAGE_ANIMATION));
  }
}

function afficherTemps() {
  affichageTemps.textContent = `${m.givre_temps() >>> 0} / ${m.givre_duree() >>> 0}`;
}

/** Écrit l'empreinte. Celle de la neige hache tout l'état huit fois (de l'ordre de 25 ms en natif, non mesuré sous Node quand ce fichier a été écrit) : pendant l'animation de la neige elle n'est pas calculée (`complete` faux), seulement à l'arrêt. */
function afficherEmpreinte(complete) {
  affichageEmpreinte.textContent = (!neigeEnCours && !metalEnCours) || complete ? lireEmpreinte(m) : "calculée à l'arrêt";
}

function afficherMesures() {
  const sites = m.givre_sites() >>> 0;
  const rayon = m.givre_rayon() >>> 0;
  const compacite = m.givre_compacite();
  const complement = Number.isNaN(compacite) ? "" : ` · compacité ${compacite.toFixed(4)}`;
  affichageMesures.textContent = `${sites} sites · rayon ${rayon}${complement}`;
  if (neigeEnCours) {
    afficherLaNeige();
  }
  if (metalEnCours) {
    afficherLeMetal();
  }
}

/** Écrit ce que le module dit du métal en cours (ses réglages, ses mesures de pointe), jamais ce que disent les commandes. */
function afficherLeMetal() {
  if (sixEnCours) {
    const reglagesSix = lireReglagesSix(m);
    const mesuresSix = lireMesuresSix(m);
    if (reglagesSix !== null && mesuresSix !== null) {
      affichageReglagesMetal.textContent = texteReglagesSix(reglagesSix);
      affichageMesuresMetal.textContent = texteMesuresSix(mesuresSix);
    }
    return;
  }
  const reglages = lireReglagesMetal(m);
  const mesures = lireMesuresMetal(m);
  if (reglages === null || mesures === null) {
    return;
  }
  affichageReglagesMetal.textContent = texteReglagesMetal(reglages);
  affichageMesuresMetal.textContent = texteMesuresMetal(mesures);
}

/** Écrit la valeur du curseur ε du métal à côté de lui (ce que dit le curseur, pas ce que le module a démarré : voir `afficherLeMetal`). */
function afficherLeCurseurMetal() {
  valeurMetalEpsilon.textContent = (Number(curseurMetalEpsilon.value) / 1000000).toFixed(3).replace(".", ",");
}

/** Écrit la valeur du curseur ε du six bras à côté de lui (quatre décimales : son pas est de 0,0025). */
function afficherLeCurseurSix() {
  valeurSixEpsilon.textContent = (Number(curseurSixEpsilon.value) / 1000000).toFixed(4).replace(".", ",");
}

/** Montre le curseur ε du nombre de bras choisi et cache l'autre ; montre la légende du métal en cours (quatre ou six bras) quand un métal tourne. */
function montrerLesBras() {
  const caches = blocsSix(brasChoisis(), sixEnCours);
  commandeMetalEpsilon.hidden = caches.curseurQuatre;
  commandeSixEpsilon.hidden = caches.curseurSix;
  legendeMetal.hidden = !metalEnCours || caches.legendeQuatre;
  legendeSix.hidden = !metalEnCours || caches.legendeSix;
}

/** Démarre le métal à six bras avec son curseur ε (en millionièmes) et le côté choisi ; rend le code du module (0 : démarré). C'est le seul endroit qui lit le curseur ε du six bras. */
function demarrerLeSix() {
  return m.givre_six_demarrer(Number(curseurSixEpsilon.value), Number(choixMetalCote.value)) >>> 0;
}

/** Démarre le métal avec le curseur ε (en millionièmes) et le côté choisi ; rend le code du module (0 : démarré). C'est le seul endroit qui lit les commandes du métal. */
function demarrerLeMetal() {
  return m.givre_metal_demarrer(Number(curseurMetalEpsilon.value), Number(choixMetalCote.value)) >>> 0;
}

/** Écrit ce que le module dit de la neige en cours (ses réglages, ses mesures, son étiquette), jamais ce que disent les curseurs. */
function afficherLaNeige() {
  const reglages = lireReglagesNeige(m);
  const mesures = lireMesuresNeige(m);
  if (reglages === null || mesures === null) {
    return;
  }
  const r = reglages.reglages;
  affichageReglagesNeige.textContent = `Démarrée avec ρ ${formaterReglage(r.rho)} · β ${formaterReglage(r.beta)} · κ ${formaterReglage(r.kappa)} · μ ${formaterReglage(r.mu)} (et α ${formaterReglage(r.alpha)} · θ ${formaterReglage(r.theta)} · γ ${formaterReglage(r.gamma)} du jeu), ${reglages.pas} pas au plus.`;
  affichageMesuresNeige.textContent = texteMesuresNeige(mesures);
  affichageFormeNeige.textContent = texteDeLaFormeNeige(mesures.forme);
}

/** Écrit les valeurs des quatre curseurs de la neige à côté d'eux, et dit s'ils sont encore ceux du jeu du menu (ce que disent les curseurs, pas ce que le module a démarré : voir `afficherLaNeige`). */
function afficherLesCurseursNeige() {
  valeurNeigeRho.textContent = formaterReglage(Number(curseurNeigeRho.value));
  valeurNeigeBeta.textContent = formaterReglage(Number(curseurNeigeBeta.value));
  valeurNeigeKappa.textContent = formaterReglage(Number(curseurNeigeKappa.value));
  valeurNeigeMu.textContent = formaterReglage(Number(curseurNeigeMu.value));
  const jeu = jeuxNeige[Number(menuJeuNeige.value)];
  if (jeu !== undefined) {
    const modifie =
      curseurNeigeRho.value !== String(jeu.reglages.rho) ||
      curseurNeigeBeta.value !== String(jeu.reglages.beta) ||
      curseurNeigeKappa.value !== String(jeu.reglages.kappa) ||
      curseurNeigeMu.value !== String(jeu.reglages.mu);
    affichageSourceNeige.textContent = texteSourceNeige(jeu, modifie);
  }
}

/** Remplit le menu des jeux nommés d'après le module (la page n'écrit ni leur nombre ni leurs réglages) et pose les curseurs sur le premier. */
function remplirLeMenuNeige() {
  jeuxNeige = lireJeuxNeige(m);
  for (const jeu of jeuxNeige) {
    const option = document.createElement("option");
    option.value = String(jeu.indice);
    option.textContent = texteDuJeuNeige(jeu);
    menuJeuNeige.append(option);
  }
  poserLesCurseursNeige();
}

/** Pose les quatre curseurs sur les réglages du jeu du menu (lus dans le module) et dit d'où ils viennent. */
function poserLesCurseursNeige() {
  const jeu = jeuxNeige[Number(menuJeuNeige.value)];
  if (jeu === undefined) {
    return;
  }
  curseurNeigeRho.value = String(jeu.reglages.rho);
  curseurNeigeBeta.value = String(jeu.reglages.beta);
  curseurNeigeKappa.value = String(jeu.reglages.kappa);
  curseurNeigeMu.value = String(jeu.reglages.mu);
  afficherLesCurseursNeige();
}

/** Démarre la neige du jeu du menu avec les quatre curseurs, en millionièmes dans l'ordre ρ β κ μ du module ; rend le code du module (0 : démarrée). C'est le seul endroit qui lit les curseurs de la neige. */
function demarrerLaNeige() {
  return (
    m.givre_neige_demarrer(
      Number(menuJeuNeige.value),
      Number(curseurNeigeRho.value),
      Number(curseurNeigeBeta.value),
      Number(curseurNeigeKappa.value),
      Number(curseurNeigeMu.value),
    ) >>> 0
  );
}

/** Le texte de fin du scénario : celui de la neige dit pourquoi elle s'arrête (le mur ou la durée), d'après le module. */
function texteDeFin() {
  if (sixEnCours) {
    const six = lireMesuresSix(m);
    if (six !== null) {
      return texteFinSix(six);
    }
  }
  if (metalEnCours) {
    const metal = lireMesuresMetal(m);
    if (metal !== null) {
      return texteFinMetal(metal);
    }
  }
  const mesures = neigeEnCours ? lireMesuresNeige(m) : null;
  return mesures === null ? "Scénario terminé : recommencez ou choisissez un autre modèle." : texteFinNeige(mesures);
}

function afficherVitesse() {
  valeurVitesse.textContent = curseurVitesse.value;
}

function afficherEta() {
  valeurEta.textContent = curseurEta.value;
}

/** Dessine C(r) en échelle log-log et la droite ajustée, de pente D - 2 (la même en log10 qu'en ln). */
function dessinerCourbe({ rayons, valeurs, dimension }) {
  const largeur = canvasCourbe.width;
  const hauteur = canvasCourbe.height;
  const ctx = contexteCourbe;
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, largeur, hauteur);
  ctx.fillStyle = "#0b1118";
  ctx.fillRect(0, 0, largeur, hauteur);
  const marge = { gauche: 58, droite: 16, haut: 18, bas: 38 };
  if (rayons.length < 2) {
    ctx.fillStyle = "#8da2b8";
    ctx.font = "15px system-ui, sans-serif";
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText("Aucune courbe : mesurez la DLA ou le claquage.", largeur / 2, hauteur / 2);
    return;
  }
  const xs = rayons.map((rayon) => Math.log10(rayon));
  const ys = valeurs.map((valeur) => Math.log10(valeur));
  let xMin = Math.min(...xs);
  let xMax = Math.max(...xs);
  let yMin = Math.min(...ys);
  let yMax = Math.max(...ys);
  if (xMin === xMax) {
    xMin -= 0.5;
    xMax += 0.5;
  }
  if (yMin === yMax) {
    yMin -= 0.5;
    yMax += 0.5;
  }
  const reperesX = (xMax - xMin) * 0.06;
  const reperesY = (yMax - yMin) * 0.08;
  xMin -= reperesX;
  xMax += reperesX;
  yMin -= reperesY;
  yMax += reperesY;
  const px = (x) => marge.gauche + ((x - xMin) / (xMax - xMin)) * (largeur - marge.gauche - marge.droite);
  const py = (y) => hauteur - marge.bas - ((y - yMin) / (yMax - yMin)) * (hauteur - marge.haut - marge.bas);

  ctx.font = "12px ui-monospace, monospace";
  ctx.lineWidth = 1;
  for (let puissance = Math.ceil(xMin); puissance <= Math.floor(xMax); puissance++) {
    const x = px(puissance);
    ctx.strokeStyle = "#1e2a38";
    ctx.beginPath();
    ctx.moveTo(x, marge.haut);
    ctx.lineTo(x, hauteur - marge.bas);
    ctx.stroke();
    ctx.fillStyle = "#8da2b8";
    ctx.textAlign = "center";
    ctx.textBaseline = "top";
    ctx.fillText(`10^${puissance}`, x, hauteur - marge.bas + 6);
  }
  for (let puissance = Math.ceil(yMin); puissance <= Math.floor(yMax); puissance++) {
    const y = py(puissance);
    ctx.strokeStyle = "#1e2a38";
    ctx.beginPath();
    ctx.moveTo(marge.gauche, y);
    ctx.lineTo(largeur - marge.droite, y);
    ctx.stroke();
    ctx.fillStyle = "#8da2b8";
    ctx.textAlign = "right";
    ctx.textBaseline = "middle";
    ctx.fillText(`10^${puissance}`, marge.gauche - 6, y);
  }

  if (Number.isFinite(dimension)) {
    const pente = dimension - 2;
    let sommeX = 0;
    let sommeY = 0;
    for (let i = 0; i < xs.length; i++) {
      sommeX += xs[i];
      sommeY += ys[i];
    }
    const ordonnee = sommeY / ys.length - pente * (sommeX / xs.length);
    ctx.strokeStyle = "#6cc4ff";
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(px(xMin), py(pente * xMin + ordonnee));
    ctx.lineTo(px(xMax), py(pente * xMax + ordonnee));
    ctx.stroke();
  }

  ctx.fillStyle = "#e6edf3";
  for (let i = 0; i < xs.length; i++) {
    ctx.beginPath();
    ctx.arc(px(xs[i]), py(ys[i]), 3, 0, 2 * Math.PI);
    ctx.fill();
  }

  ctx.strokeStyle = "#4a5b6c";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(marge.gauche, marge.haut);
  ctx.lineTo(marge.gauche, hauteur - marge.bas);
  ctx.lineTo(largeur - marge.droite, hauteur - marge.bas);
  ctx.stroke();
  ctx.fillStyle = "#8da2b8";
  ctx.textAlign = "left";
  ctx.textBaseline = "top";
  ctx.fillText("C(r)", 8, marge.haut);
  ctx.textAlign = "right";
  ctx.fillText("r", largeur - marge.droite, hauteur - 16);
}

/** Efface l'affichage de la mesure : les phrases du repère (zinc et η), la marque et la courbe. */
function effacerMesure() {
  affichageCompatible.hidden = true;
  affichageHorsBarre.hidden = true;
  marqueD.hidden = true;
  affichageRepereEta.textContent = "";
  affichageEcartEta.textContent = "";
  affichageEcartEta.hidden = true;
  affichagePasUnAccord.hidden = true;
  affichageResultat.textContent = "Aucune mesure pour l'instant.";
  dessinerCourbe({ rayons: [], valeurs: [], dimension: NaN });
}

/** Montre ou cache les blocs du repère selon le modèle : le zinc pour la DLA et les flocons, le repère de η pour le claquage. */
function montrerLesReperes() {
  const caches = blocsCaches(choixModele.value);
  blocZinc.hidden = caches.zinc;
  blocRepereEta.hidden = caches.repereEta;
  commandeEta.hidden = caches.commandeEta;
  const cachesNeige = blocsNeige(neigeEnCours);
  commandesNeige.hidden = cachesNeige.commandes;
  blocMesuresNeige.hidden = cachesNeige.mesures;
  const cachesMetal = blocsMetal(metalEnCours);
  commandesMetal.hidden = cachesMetal.commandes;
  canvasMetal.hidden = cachesMetal.image;
  blocMesuresMetal.hidden = cachesMetal.mesures;
  montrerLesBras();
}

/** Écrit le repère publié de l'η du curseur, lu dans le module, l'écart du banc et la phrase « ce n'est pas un accord ». */
function ecrireLeRepereEta(dimension) {
  const eta = etaDuModele;
  const textes = texteRepereEta(eta, m.givre_courbe_repere(eta), dimension);
  affichageRepereEta.textContent = textes.repere;
  affichageEcartEta.textContent = textes.ecart ?? "";
  affichageEcartEta.hidden = textes.ecart === null;
  affichagePasUnAccord.hidden = textes.ecart === null;
}

/** Mesure la corrélation de l'amas du moment, puis écrit D, la courbe et le repère (celui du zinc pour la DLA, celui de η pour le claquage). */
function mesurer() {
  if (m === null) {
    return;
  }
  const points = m.givre_mesurer() >>> 0;
  const sites = m.givre_sites() >>> 0;
  const courbe = lireCorrelation(m);
  dessinerCourbe(courbe);
  if (points === 0 || courbe.rayons.length === 0) {
    affichageResultat.textContent = "Pas de mesure : la DLA ou le claquage seulement, et un amas assez grand.";
    affichageCompatible.hidden = true;
    affichageHorsBarre.hidden = true;
    marqueD.hidden = true;
    affichageRepereEta.textContent = "";
    affichageEcartEta.hidden = true;
    affichagePasUnAccord.hidden = true;
    return;
  }
  const dimension = courbe.dimension;
  affichageResultat.textContent = `mesuré par le banc : D = ${formater(dimension)} à ${sites} sites`;
  if (claquageEnCours) {
    ecrireLeRepereEta(dimension);
    return;
  }
  const dansLaBarre = Math.abs(dimension - ZINC_DIMENSION) <= ZINC_DEMI_LARGEUR;
  affichageCompatible.hidden = !dansLaBarre;
  affichageHorsBarre.hidden = dansLaBarre;
  const position = ((dimension - (ZINC_DIMENSION - ZINC_PLAGE)) / (2 * ZINC_PLAGE)) * 100;
  marqueD.style.left = `${Math.max(0, Math.min(100, position))}%`;
  marqueD.hidden = false;
}

/**
 * Joue les unités d'une image et rend le nombre jouées (0 : le scénario est fini). Le claquage ne joue qu'une unité par appel de
 * givre_avancer et s'arrête dès que BUDGET_IMAGE_MS sont écoulées : une unité y coûte la relaxation du champ.
 */
function avancer() {
  const vitesse = Number(curseurVitesse.value);
  if (neigeEnCours) {
    return avancerLaNeige(vitesse);
  }
  if (metalEnCours) {
    return avancerLeMetal(vitesse);
  }
  if (!claquageEnCours) {
    return m.givre_avancer(vitesse) >>> 0;
  }
  const debut = performance.now();
  let joue = 0;
  while (joue < vitesse) {
    const unite = m.givre_avancer(1) >>> 0;
    if (unite === 0) {
      break;
    }
    joue += unite;
    if (performance.now() - debut >= BUDGET_IMAGE_MS) {
      break;
    }
  }
  return joue;
}

/** Joue les pas de la neige par lots de PAS_PAR_APPEL_NEIGE, au plus `vitesse` pas, et s'arrête dès que BUDGET_IMAGE_MS sont écoulées ; rend le nombre de pas joués (0 : le scénario est fini, durée atteinte ou mur). */
function avancerLaNeige(vitesse) {
  const debut = performance.now();
  let joue = 0;
  while (joue < vitesse) {
    const lot = m.givre_avancer(Math.min(PAS_PAR_APPEL_NEIGE, vitesse - joue)) >>> 0;
    if (lot === 0) {
      break;
    }
    joue += lot;
    if (performance.now() - debut >= BUDGET_IMAGE_MS) {
      break;
    }
  }
  return joue;
}

/** Joue les pas du métal par lots de PAS_PAR_APPEL_METAL, au plus `vitesse` pas, et s'arrête dès que BUDGET_IMAGE_MS sont écoulées ; rend le nombre de pas joués (0 : le scénario est fini, le mur, la durée ou une divergence). */
function avancerLeMetal(vitesse) {
  const debut = performance.now();
  let joue = 0;
  while (joue < vitesse) {
    const lot = m.givre_avancer(Math.min(PAS_PAR_APPEL_METAL, vitesse - joue)) >>> 0;
    if (lot === 0) {
      break;
    }
    joue += lot;
    if (performance.now() - debut >= BUDGET_IMAGE_MS) {
      break;
    }
  }
  return joue;
}

/** Une image de l'animation : joue les unités du curseur, dessine, puis se rappelle. */
function image(maintenant) {
  if (!enCours) {
    return;
  }
  const joue = avancer();
  dessiner(joue === 0);
  afficherTemps();
  if (joue === 0 || maintenant - derniereEmpreinte >= INTERVALLE_EMPREINTE_MS) {
    afficherEmpreinte(joue === 0);
    afficherMesures();
    derniereEmpreinte = maintenant;
  }
  if (joue === 0) {
    enCours = false;
    affichageEtat.textContent = texteDeFin();
    return;
  }
  requestAnimationFrame(image);
}

/** Le texte d'état d'un démarrage : le modèle, l'η et la graine quand ils comptent. */
function texteDEtat(modele, graine) {
  if (sixEnCours) {
    return "Métal : six bras par une anisotropie d'ordre 6 du champ de phase (pas de hasard : la graine ne sert pas).";
  }
  if (metalEnCours) {
    return "Métal : la dendrite à quatre bras du champ de phase (pas de hasard : la graine ne sert pas).";
  }
  if (neigeEnCours) {
    return "Neige de Gravner et Griffeath (pas de hasard : la graine ne sert pas).";
  }
  if (claquageEnCours) {
    return `Claquage diélectrique, η = ${etaDuModele}, graine ${graine}.`;
  }
  return modele === 0 ? `DLA, graine ${graine}.` : "Flocon de Reiter (la graine ne sert qu'à la DLA).";
}

/** (Re)démarre le modèle choisi avec la graine lue dans le champ (et l'η du curseur pour le claquage). */
function relancer() {
  if (m === null) {
    return;
  }
  const neige = neigeChoisie();
  const metal = metalChoisi();
  const graine = lireGraine(champGraine.value);
  if (!neige && !metal && graine === null) {
    affichageEtat.textContent = "Graine invalide : un entier de 0 à 4294967295.";
    return;
  }
  const modele = neige || metal ? -1 : numeroDuModele(choixModele.value, etaChoisi());
  const six = metal && brasChoisis() === 6;
  if (six) {
    const code = demarrerLeSix();
    if (code !== 0) {
      affichageEtat.textContent = texteRefusSix(code);
      return;
    }
  } else if (metal) {
    const code = demarrerLeMetal();
    if (code !== 0) {
      affichageEtat.textContent = texteRefusMetal(code);
      return;
    }
  } else if (neige) {
    const code = demarrerLaNeige();
    if (code !== 0) {
      affichageEtat.textContent = texteRefusNeige(code);
      return;
    }
  } else if ((m.givre_demarrer(modele, graine) >>> 0) !== 1) {
    affichageEtat.textContent = "Modèle inconnu.";
    return;
  }
  claquageEnCours = claquageChoisi();
  etaDuModele = etaChoisi();
  neigeEnCours = neige;
  metalEnCours = metal;
  sixEnCours = six;
  montrerLesReperes();
  dessiner(false);
  afficherTemps();
  afficherEmpreinte(false);
  afficherMesures();
  effacerMesure();
  derniereEmpreinte = performance.now();
  affichageEtat.textContent = texteDEtat(modele, graine);
  if (!enCours) {
    enCours = true;
    requestAnimationFrame(image);
  }
}

/** Dessine les quatre points de la courbe D(η) : la moyenne du banc et sa barre d'erreur, le repère publié à côté, une grille et des axes. */
function dessinerCourbeEta(courbe) {
  const largeur = canvasCourbeEta.width;
  const hauteur = canvasCourbeEta.height;
  const ctx = contexteCourbeEta;
  const marge = { gauche: 58, droite: 24, haut: 20, bas: 44 };
  const dMin = 0.8;
  const dMax = 2.2;
  const px = (eta) => marge.gauche + ((eta + 0.5) / 4) * (largeur - marge.gauche - marge.droite);
  const py = (d) => marge.haut + ((dMax - d) / (dMax - dMin)) * (hauteur - marge.haut - marge.bas);
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, largeur, hauteur);
  ctx.fillStyle = "#0b1118";
  ctx.fillRect(0, 0, largeur, hauteur);

  ctx.font = "12px ui-monospace, monospace";
  ctx.lineWidth = 1;
  for (let d = 1; d <= 2.0001; d += 0.25) {
    ctx.strokeStyle = "#1e2a38";
    ctx.beginPath();
    ctx.moveTo(marge.gauche, py(d));
    ctx.lineTo(largeur - marge.droite, py(d));
    ctx.stroke();
    ctx.fillStyle = "#8da2b8";
    ctx.textAlign = "right";
    ctx.textBaseline = "middle";
    ctx.fillText(d.toFixed(2).replace(".", ","), marge.gauche - 6, py(d));
  }
  for (let eta = 0; eta < 4; eta++) {
    ctx.fillStyle = "#8da2b8";
    ctx.textAlign = "center";
    ctx.textBaseline = "top";
    ctx.fillText(`η = ${eta}`, px(eta), hauteur - marge.bas + 8);
  }
  ctx.strokeStyle = "#4a5b6c";
  ctx.beginPath();
  ctx.moveTo(marge.gauche, marge.haut);
  ctx.lineTo(marge.gauche, hauteur - marge.bas);
  ctx.lineTo(largeur - marge.droite, hauteur - marge.bas);
  ctx.stroke();
  ctx.fillStyle = "#8da2b8";
  ctx.textAlign = "left";
  ctx.textBaseline = "top";
  ctx.fillText("D", 8, marge.haut);

  for (const point of courbe.points) {
    const x = px(point.eta);
    if (Number.isFinite(point.moyenne)) {
      ctx.strokeStyle = "#6cc4ff";
      ctx.fillStyle = "#6cc4ff";
      ctx.lineWidth = 2;
      const haut = py(point.moyenne + point.erreurType);
      const bas = py(point.moyenne - point.erreurType);
      ctx.beginPath();
      ctx.moveTo(x, haut);
      ctx.lineTo(x, bas);
      ctx.moveTo(x - 5, haut);
      ctx.lineTo(x + 5, haut);
      ctx.moveTo(x - 5, bas);
      ctx.lineTo(x + 5, bas);
      ctx.stroke();
      ctx.beginPath();
      ctx.arc(x, py(point.moyenne), 4, 0, 2 * Math.PI);
      ctx.fill();
      ctx.lineWidth = 1;
    }
    if (Number.isFinite(point.repere)) {
      ctx.fillStyle = "#ff6b6b";
      ctx.fillRect(x + 12 - 4, py(point.repere) - 4, 8, 8);
    }
  }
}

/** Un pas du calcul de la courbe : un amas, puis une pause (setTimeout) avant le suivant pour que la page se redessine. */
function pasDeLaCourbe() {
  m.givre_courbe_pas();
  const courbe = lireCourbe(m);
  dessinerCourbeEta(courbe);
  affichageAvancement.textContent = texteAvancement(courbe);
  if (courbe.code === 0 && courbe.suivant !== null) {
    minuterieCourbe = setTimeout(pasDeLaCourbe, PAUSE_COURBE_MS);
  } else {
    boutonCalculerCourbe.disabled = false;
  }
}

/** Démarre le calcul de la courbe D(η) : un nouveau travail du module, puis le premier pas après une pause. */
function calculerLaCourbe() {
  if (m === null) {
    return;
  }
  clearTimeout(minuterieCourbe);
  m.givre_courbe_demarrer(COURBE_TAILLE, COURBE_GRAINES);
  const courbe = lireCourbe(m);
  dessinerCourbeEta(courbe);
  affichageAvancement.textContent = texteAvancement(courbe);
  if (courbe.code !== 0) {
    return;
  }
  boutonCalculerCourbe.disabled = true;
  minuterieCourbe = setTimeout(pasDeLaCourbe, PAUSE_COURBE_MS);
}

/** Un autre jeu nommé : les curseurs prennent ses réglages (lus dans le module), puis la neige repart. */
function choisirUnJeuNeige() {
  poserLesCurseursNeige();
  relancer();
}

async function charger() {
  try {
    const reponse = await fetch("givre.wasm");
    if (!reponse.ok) {
      throw new Error(`givre.wasm : ${reponse.status}`);
    }
    const { instance } = await WebAssembly.instantiate(await reponse.arrayBuffer(), {});
    m = instance.exports;
  } catch (erreur) {
    affichageEtat.textContent = `Le module ne se charge pas : ${erreur.message}`;
    return;
  }
  boutonRelancer.addEventListener("click", relancer);
  boutonMesurer.addEventListener("click", mesurer);
  boutonCalculerCourbe.addEventListener("click", calculerLaCourbe);
  choixModele.addEventListener("change", relancer);
  menuJeuNeige.addEventListener("change", choisirUnJeuNeige);
  for (const curseur of [curseurNeigeRho, curseurNeigeBeta, curseurNeigeKappa, curseurNeigeMu]) {
    curseur.addEventListener("input", afficherLesCurseursNeige);
    curseur.addEventListener("change", relancer);
  }
  curseurMetalEpsilon.addEventListener("input", afficherLeCurseurMetal);
  curseurMetalEpsilon.addEventListener("change", relancer);
  choixMetalCote.addEventListener("change", relancer);
  choixMetalBras.addEventListener("change", () => {
    montrerLesBras();
    relancer();
  });
  curseurSixEpsilon.addEventListener("input", afficherLeCurseurSix);
  curseurSixEpsilon.addEventListener("change", relancer);
  curseurEta.addEventListener("input", afficherEta);
  curseurEta.addEventListener("change", relancer);
  champGraine.addEventListener("keydown", (evenement) => {
    if (evenement.key === "Enter") {
      relancer();
    }
  });
  curseurVitesse.addEventListener("input", afficherVitesse);
  afficherVitesse();
  afficherEta();
  afficherLeCurseurMetal();
  afficherLeCurseurSix();
  remplirLeMenuNeige();
  dessinerCourbeEta(lireCourbe(m));
  relancer();
}

charger();
