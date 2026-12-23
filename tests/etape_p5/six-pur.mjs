// Éprouve les fonctions du métal à six bras de `docs/lecture.js` sur un FAUX module qui change d'état (sans WebAssembly) : ce qu'elles lisent, l'image qu'elles permettent de dessiner et les textes qu'elles écrivent.
//
// Usage : node six-pur.mjs <lecture.js>
//
// Le faux module a **les deux métaux** : `givre_six_demarrer(e, c)` rend 1 si `e < 20000` ou `e > 27500`, 2 si `c` n'est pas de 1 à 4, sinon démarre un six bras (le temps à 0) et rend 0 ; `givre_metal_demarrer(e, c)` rend 1 si
// `e > 60000`, 2 si `c` n'est pas de 1 à 4, sinon démarre un métal à quatre bras et rend 0 ; un démarrage réussi remplace l'autre métal ; `givre_avancer(n)` ajoute `n` au temps et le rend ; `oublier()` efface tout. Sans six bras en
// cours (rien, ou un métal à quatre bras), les trois lecteurs `givre_six_*` rendent NaN ; sans métal à quatre bras en cours, les trois lecteurs `givre_metal_*` rendent NaN. Avec un six bras `(e, c)` au temps `t` :
//   givre_six_reglage(k) : 0 → e / 1000000 ; 1 → 0,65 ; 10 → c ; 11 → 2,5 ; sinon (k de 2 à 13) → 10 k + 0,5 ; NaN pour k > 13 ;
//   givre_six_mesure(k)  : 2 → 1 si t >= 50, sinon 0 ; 3 → 0 ; 5 → 0,03125 ; 9 → NaN si t < 3, sinon 0,125 ; 10 → NaN si t < 3, sinon 0,25 ; sinon (k de 0 à 10) → 100 k + t + 0,25 ; NaN pour k > 10 ;
//   givre_six_case(f, i) : NaN si f > 1 ou i >= c² ; φ (f = 0) = ((37 i + t) mod 17) / 8 − 1 ; u (f = 1) = ((11 i + t) mod 13) / 20 − 0,65.
// Avec un métal à quatre bras `(e, c)` : `givre_metal_reglage(k)` → 0 : e / 1000000 ; 10 : c ; sinon 7 ; `givre_metal_mesure(k)` → 7 ; `givre_metal_case(f, i)` → 0,5.
// Le script écrit, une par ligne, `clé=valeur` (les nombres par `String(x)` de JavaScript ; les octets d'une image en hexadécimal, deux chiffres par octet) :
//   avant    : `lireReglagesSix`, `lireMesuresSix`, `lireChampsSix` sur le faux module neuf : `null,null,null` ;
//   refus    : les codes de `givre_six_demarrer(19999, 2)`, `(27501, 2)` et `(25000, 9)` puis encore les trois lectures : `1,1,2,null,null,null` ;
//   quatre   : après `givre_metal_demarrer(50000, 3)` (un métal à QUATRE bras tourne) : les trois lectures du six bras, puis `lireReglagesMetal(m) === null` : `null,null,null,false` ;
//   reglages : après `givre_six_demarrer(25000, 3)` : les quatorze champs de `lireReglagesSix` dans l'ordre du module ;
//   croise   : avec ce six bras en cours, les trois lectures du métal à quatre bras (`lireReglagesMetal`, `lireMesuresMetal`, `lireChampsMetal`) : `null,null,null` ;
//   mesures  : les onze champs de `lireMesuresSix` (axe, temps, auMur, diverge, oblique, ecart, releve.temps, releve.axe, releve.oblique, vitesseAxe, vitesseOblique) ;
//   champs   : `cote`, `delta`, puis les neuf `φ`, puis les neuf `u` de `lireChampsSix` (des `Float64Array`) : `cote;delta;phi…;u…;sortes` ;
//   image    : les octets de `imageDuMetal(lireChampsSix(m), 5)` (5 × 5 pixels) puis `<largeur>x<hauteur>,<sorte>` ;
//   apres    : après `givre_avancer(3)` : `mesures` et `champs` de nouveau, puis les octets de `imageDuMetal(champs, 4)` ;
//   textes   : `texteReglagesSix(reglages)`, `texteMesuresSix(mesures)` (après les 3 pas), `texteMesuresSix` d'une mesure sans écart ni vitesses (NaN), séparés par `|` ;
//   fins     : `texteFinSix` d'un six bras au mur, à la durée, divergé, séparés par `|` ;
//   au_mur   : après `givre_avancer(47)` : `lireMesuresSix(m).auMur` ;
//   refus_texte : `texteRefusSix(c)` pour les codes 1, 2, 3 et 9, séparés par `|` ;
//   blocs    : `blocsSix(4, false)`, `blocsSix(6, false)`, `blocsSix(6, true)`, `blocsSix(4, true)` : chacun `curseurQuatre,curseurSix,legendeQuatre,legendeSix`, séparés par `|` ;
//   oublie   : après `oublier()` : les trois lectures : `null,null,null`.
// Si `lecture.js` manque ou n'exporte pas une fonction : un message sur la sortie d'erreur, le code 1, rien sur la sortie standard.

import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const FONCTIONS = [
  "lireReglagesSix",
  "lireMesuresSix",
  "lireChampsSix",
  "texteReglagesSix",
  "texteMesuresSix",
  "texteFinSix",
  "texteRefusSix",
  "blocsSix",
  "imageDuMetal",
  "lireReglagesMetal",
  "lireMesuresMetal",
  "lireChampsMetal",
];

function fauxModule() {
  let six = null;
  let metal = null;
  return {
    givre_six_demarrer(e, c) {
      if (e < 20000 || e > 27500) return 1;
      if (c < 1 || c > 4) return 2;
      six = { e, c, t: 0 };
      metal = null;
      return 0;
    },
    givre_metal_demarrer(e, c) {
      if (e > 60000) return 1;
      if (c < 1 || c > 4) return 2;
      metal = { e, c };
      six = null;
      return 0;
    },
    givre_avancer(n) {
      if (six === null) return 0;
      six.t += n;
      return n;
    },
    oublier() {
      six = null;
      metal = null;
    },
    givre_six_reglage(k) {
      if (six === null || k > 13) return NaN;
      if (k === 0) return six.e / 1000000;
      if (k === 1) return 0.65;
      if (k === 10) return six.c;
      if (k === 11) return 2.5;
      return 10 * k + 0.5;
    },
    givre_six_mesure(k) {
      if (six === null || k > 10) return NaN;
      const t = six.t;
      if (k === 2) return t >= 50 ? 1 : 0;
      if (k === 3) return 0;
      if (k === 5) return 0.03125;
      if (k === 9) return t < 3 ? NaN : 0.125;
      if (k === 10) return t < 3 ? NaN : 0.25;
      return 100 * k + t + 0.25;
    },
    givre_six_case(f, i) {
      if (six === null || f > 1 || i >= six.c * six.c) return NaN;
      return f === 0 ? ((37 * i + six.t) % 17) / 8 - 1 : ((11 * i + six.t) % 13) / 20 - 0.65;
    },
    givre_metal_reglage(k) {
      if (metal === null || k > 14) return NaN;
      if (k === 0) return metal.e / 1000000;
      if (k === 10) return metal.c;
      return 7;
    },
    givre_metal_mesure(k) {
      return metal === null || k > 10 ? NaN : 7;
    },
    givre_metal_case(f, i) {
      return metal === null || f > 1 || i >= metal.c * metal.c ? NaN : 0.5;
    },
  };
}

const hexa = (octets) => Array.from(octets, (o) => o.toString(16).padStart(2, "0")).join("");

async function principal() {
  const args = process.argv.slice(2);
  if (args.length !== 1) {
    throw new Error("usage : node six-pur.mjs <lecture.js>");
  }
  const lecture = await import(pathToFileURL(resolve(args[0])).href);
  for (const nom of FONCTIONS) {
    if (typeof lecture[nom] !== "function") {
      throw new Error(`lecture.js n'exporte pas la fonction ${nom}`);
    }
  }
  const m = fauxModule();
  const sortie = [];
  const lectures = () => [lecture.lireReglagesSix(m), lecture.lireMesuresSix(m), lecture.lireChampsSix(m)].map((v) => (v === null ? "null" : "objet"));
  sortie.push(`avant=${lectures().join(",")}`);
  sortie.push(`refus=${[m.givre_six_demarrer(19999, 2), m.givre_six_demarrer(27501, 2), m.givre_six_demarrer(25000, 9), ...lectures()].join(",")}`);
  m.givre_metal_demarrer(50000, 3);
  sortie.push(`quatre=${[...lectures(), lecture.lireReglagesMetal(m) === null].join(",")}`);
  m.givre_six_demarrer(25000, 3);
  const cles = ["epsilon", "delta", "d0", "diffusivite", "w0", "lambda", "tau0", "dx", "dt", "rayon", "cote", "limite", "duree", "releve"];
  const reglages = lecture.lireReglagesSix(m);
  sortie.push(`reglages=${cles.map((cle) => reglages[cle]).join(",")}`);
  sortie.push(`croise=${[lecture.lireReglagesMetal(m), lecture.lireMesuresMetal(m), lecture.lireChampsMetal(m)].map((v) => (v === null ? "null" : "objet")).join(",")}`);
  const ecrireMesures = (me) => [me.axe, me.temps, me.auMur, me.diverge, me.oblique, me.ecart, me.releve.temps, me.releve.axe, me.releve.oblique, me.vitesseAxe, me.vitesseOblique].join(",");
  const ecrireChamps = (c) => `${c.cote};${c.delta};${Array.from(c.phi).join(",")};${Array.from(c.u).join(",")};${c.phi.constructor.name}.${c.u.constructor.name}`;
  sortie.push(`mesures=${ecrireMesures(lecture.lireMesuresSix(m))}`);
  const champs = lecture.lireChampsSix(m);
  sortie.push(`champs=${ecrireChamps(champs)}`);
  const image = lecture.imageDuMetal(champs, 5);
  sortie.push(`image=${hexa(image.rgba)},${image.largeur}x${image.hauteur},${image.rgba.constructor.name}`);
  m.givre_avancer(3);
  const mesures = lecture.lireMesuresSix(m);
  const champs3 = lecture.lireChampsSix(m);
  sortie.push(`apres=${ecrireMesures(mesures)}|${ecrireChamps(champs3)}|${hexa(lecture.imageDuMetal(champs3, 4).rgba)}`);
  const sans = { ...mesures, ecart: NaN, oblique: NaN, vitesseAxe: NaN, vitesseOblique: NaN };
  sortie.push(`textes=${lecture.texteReglagesSix(reglages)}|${lecture.texteMesuresSix(mesures)}|${lecture.texteMesuresSix(sans)}`);
  sortie.push(`fins=${[{ auMur: true, diverge: false }, { auMur: false, diverge: false }, { auMur: true, diverge: true }].map((f) => lecture.texteFinSix(f)).join("|")}`);
  m.givre_avancer(47);
  sortie.push(`au_mur=${lecture.lireMesuresSix(m).auMur}`);
  sortie.push(`refus_texte=${[1, 2, 3, 9].map((c) => lecture.texteRefusSix(c)).join("|")}`);
  const blocs = (b) => [b.curseurQuatre, b.curseurSix, b.legendeQuatre, b.legendeSix].join(",");
  sortie.push(`blocs=${[lecture.blocsSix(4, false), lecture.blocsSix(6, false), lecture.blocsSix(6, true), lecture.blocsSix(4, true)].map(blocs).join("|")}`);
  m.oublier();
  sortie.push(`oublie=${lectures().join(",")}`);
  process.stdout.write(`${sortie.join("\n")}\n`);
}

principal().catch((erreur) => {
  process.stderr.write(`six-pur.mjs : ${erreur.message}\n`);
  process.exit(1);
});
