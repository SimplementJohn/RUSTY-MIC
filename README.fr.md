<div align="center">

<img src="crates/app/assets/icon/rusty-mic-256.png" alt="Logo de RUSTY-MIC" width="120">

# RUSTY-MIC

**Filtre votre micro et donne le résultat à un micro virtuel, pour Discord, Teams, OBS et tout autre programme.**

[![Test](https://github.com/SimplementJohn/RUSTY-MIC/actions/workflows/test.yml/badge.svg)](https://github.com/SimplementJohn/RUSTY-MIC/actions/workflows/test.yml)
[![Release](https://img.shields.io/github/v/release/SimplementJohn/RUSTY-MIC)](https://github.com/SimplementJohn/RUSTY-MIC/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea043)](LICENSE)

[Télécharger](#télécharger) · [Ce qu'il faut](#ce-quil-faut) · [Mises à jour](#mises-à-jour) · [Vos données](#vos-données) · [Limites](#limites) · [Compiler](#compiler) · [English](README.md)

</div>

![La fenêtre, avec des appareils inventés](docs/images/window.png)

> [!WARNING]
> **Le projet est jeune.** C'est la version 0.3. Le son arrive environ 135 ms en retard, plus que nous ne le voulons : voir [Limites](#limites). [Dites ce qui ne va pas](https://github.com/SimplementJohn/RUSTY-MIC/issues).

- **Des filtres comme dans OBS** : réduction de bruit (RNNoise), égaliseur à 3 bandes, compresseur, expandeur, limiteur. Dans l'ordre voulu, chacun activé ou non.
- **Des presets** : huit au départ, et les vôtres. Enregistrer, renommer, dupliquer, importer, exporter : chacun est un petit fichier JSON.
- **Vous voyez votre voix** : une courbe des dernières secondes, verte, jaune ou rouge, avec les décibels. Un « i » à côté de chaque réglage dit ce qu'il fait.
- **Toujours sous la main** : fermez la fenêtre, une petite reste dans le coin avec la courbe, le preset et le bouton pour couper le micro. Les filtres continuent. Elle se masque, ou se désactive dans le menu de l'icône près de l'horloge.
- **À chaque micro** ses propres filtres.
- **Privé** : le son ne quitte jamais votre ordinateur. Ni compte, ni télémétrie.

![Le petit panneau près de l'horloge](docs/images/panel.png)

## Télécharger

Pour Windows 11, 64 bits (x64). Tout est dans la [dernière version](https://github.com/SimplementJohn/RUSTY-MIC/releases/latest) :

| Fichier | Ce qu'il fait |
|---|---|
| **`windows-x64-setup.exe`** | Installe RUSTY-MIC |
| `windows-x64.exe` | Portable : marche tel quel, sans rien installer |

Lancez le `setup.exe` et suivez la fenêtre. Aucun droit d'administrateur n'est demandé. RUSTY-MIC est alors dans le menu Démarrer et dans les applications installées de Windows, où vous pouvez le désinstaller. Vos réglages et vos presets restent.

Les deux fichiers sont le même programme. Pour les scripts : `--install --quiet`, et `--uninstall --quiet`, qui laisse son nom au micro virtuel.

Le programme n'a pas de signature Authenticode : Windows peut afficher « Windows a protégé votre ordinateur » au premier lancement. [Vérifiez d'abord le téléchargement](#vérifier-un-téléchargement).

## Ce qu'il faut

Windows n'accepte un micro virtuel que s'il vient d'un pilote signé. RUSTY-MIC utilise [VB-CABLE](https://vb-audio.com/Cable/) (www.vb-cable.com), un donationware de VB-Audio : toute participation est bienvenue, et l'usage professionnel demande une licence. Installez-le en administrateur, puis redémarrez Windows.

RUSTY-MIC peut ensuite donner au micro virtuel le nom du vôtre, par exemple « Rusty - Studio One ». Windows demande pour cela les droits d'administrateur. Choisissez ce micro dans vos autres programmes.

## Mises à jour

RUSTY-MIC cherche une nouvelle version sur GitHub peu après le lancement, puis toutes les quelques heures. **Mises à jour automatiques**, dans le menu de l'icône près de l'horloge, arrête cela, et **Rechercher une mise à jour** cherche tout de suite.

Une mise à jour n'est installée que si elle est signée par ce projet. Elle sert au lancement suivant, ou tout de suite avec **Redémarrer**. Le programme ne redémarre jamais tout seul : vous êtes peut-être en train de parler.

### Vérifier un téléchargement

Chaque fichier est construit par GitHub depuis les sources, avec une attestation :

```sh
gh attestation verify rusty-mic-<version>-windows-x64.exe --repo SimplementJohn/RUSTY-MIC
```

Ou comparez son empreinte avec la ligne de `SHA256SUMS` : `Get-FileHash <fichier>`. Le détail est dans [SECURITY.md](SECURITY.md).

## Vos données

Le son reste dans la mémoire de votre ordinateur. Il n'est jamais enregistré, écrit dans un fichier ni envoyé. Le programme n'accède au réseau que pour les mises à jour, sur GitHub.

| Quoi | Où |
|---|---|
| Réglages | `%APPDATA%\Rusty Mic\settings.json` |
| Vos presets | `%APPDATA%\Rusty Mic\presets` |

## Limites

- **Le son est en retard** : environ 135 ms, mesurés avec VB-CABLE, qui en prend 58. La réduction de bruit ajoute environ 20 ms. Le but est de passer sous 40 ms.
- RNNoise enlève bien un bruit de ventilateur, et mal un souffle parfaitement régulier.
- Pas encore essayé : deux heures sans pause, un micro débranché, la mise en veille, la comparaison avec le son d'OBS, et Windows 10.
- Pas de version ARM64.

La suite est dans [ROADMAP.md](ROADMAP.md).

## Compiler

Avec [Rust](https://rustup.rs) et les [Build Tools for Visual Studio](https://visualstudio.microsoft.com/downloads/) avec « Développement Desktop en C++ » :

```powershell
git clone https://github.com/SimplementJohn/RUSTY-MIC
cd RUSTY-MIC
cargo run --release -p app
```

Avec `-- --demo` à la fin, il montre des appareils inventés. Les commandes courantes et le plan du code sont dans [AGENTS.md](AGENTS.md), et les raisons des principaux choix dans [docs/decisions](docs/decisions/README.md).

## Contribuer

Les issues et les pull requests sont les bienvenues, en français ou en anglais. Commencez par [CONTRIBUTING.md](CONTRIBUTING.md), puis [GUARDRAILS.md](GUARDRAILS.md).

## Licence

[MIT](LICENSE). Les parties qui viennent d'autres projets sont nommées dans [NOTICE](NOTICE). Chaque version a les licences de tout ce que contient le programme dans son fichier `THIRD_PARTY_LICENSES`.
