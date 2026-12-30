# Journal de bord

Où en est RUSTY-MIC, jour par jour. Le plus récent en premier. Les règles de tenue sont dans `CLAUDE.md`.

## Où on en est

- **Version publiée** : 0.3.1.
- **À décider** : le son arrive environ 135 ms après le micro (but : 40 ms). VB-CABLE seul en prend 58. Voir plus bas.
- **Ensuite, dans l'ordre** (détail dans `ROADMAP.md`) :
  1. [ ] Délai : redémarrer Windows, puis remesurer avec la réserve de VB-CABLE à 2048
  2. [ ] Essais longs : deux heures, débranchement, veille, Discord et OBS
  3. [ ] Essayer en vrai : désinstallation avec le nom rendu au câble, bouton « Redémarrer » après une mise à jour

## 2026-12-30

- 0.2.0 publiée. Un ancien fichier mis à jour depuis GitHub avec le code du programme : signature acceptée, empreinte identique à celle publiée, l'ancien gardé à côté. Pas encore essayé depuis la fenêtre.
- Logo de l'utilisateur, sans les coins noirs. Jusqu'à 32 px, le R seul : « MIC » n'y est qu'une tache.
- Preset « Comme OBS v2 » : une voix douce était coupée. Expandeur à -50 dB, 2:1, relâchement de 250 ms. « Comme OBS » ne change pas.
- Interface refaite : courbe de la voix en vert, jaune et rouge, pictogrammes, explication derrière un « i », tuiles du bas qui disent leur état en toutes lettres.
- Fermer la fenêtre laisse une mini-fenêtre toujours visible dans le coin. Elle ne prend pas le clavier. Le menu de l'icône la désactive.
- 0.3.0 publiée. Première vraie mise à jour, chez l'utilisateur : la 0.2.0 installée s'est remplacée par la 0.3.0 en dix secondes. Mais l'ancienne tournait encore, et chaque relance rouvrait sa fenêtre : rien n'avait l'air nouveau.
- 0.3.1 : lancer une version plus récente ferme l'ancienne et prend sa place. La mini-fenêtre propose aussi « Redémarrer ». « Débranché » au lieu de « Ouvert » quand le micro manque.
- 0.3.1 publiée et installée en vrai par-dessus la 0.3.0, avec `--install --quiet` : ancienne fermée, réglages identiques, application relancée. Une 0.3.1 lancée pendant que la 0.3.0 tournait l'a bien remplacée.
- Des idées de noms dans `NOM.md`. Rien n'est décidé.

## 2026-12-29

- Début du projet : filtres et presets, moteur WASAPI, fenêtre, petit panneau, icône près de l'horloge.
- Essayé sous Windows 11 avec un vrai micro : la capture et les filtres marchent, aucun trou en 5 s, le bruit de la pièce disparaît. Lancement discret, second lancement, fermeture vers l'icône et panneau : bons.
- VB-CABLE installé. Le renommage écrivait un `VT_BSTR` : Windows l'accepte, mais le micro virtuel n'a alors plus de nom. Il faut un `VT_LPWSTR`. Le nom est maintenant relu après l'écriture. Essayé en vrai : bon.
- Un administrateur ne voit pas les lecteurs réseau de l'utilisateur : depuis un tel lecteur, une copie locale est lancée pour renommer. Pas essayé.
- Délai mesuré avec VB-CABLE, sans la réduction de bruit (qui ajoute 20 ms) : 133 à 138 ms. VB-CABLE seul : 57 à 60 ms, avec sa réserve d'usine de 7168 échantillons. Des réserves plus courtes chez nous gagnent 10 à 20 ms et créent des trous : pas gardé.
- Réserve de VB-CABLE passée de 7168 à 2048 (`HKLM\SOFTWARE\VB-Audio\Cable`, `VBAudioCableWDM_Latency`) sur le PC de développement. Sans effet avant le redémarrage de Windows : 73 ms pour le câble seul. À remesurer ensuite avec les exemples `cable` et `latency`, et à remettre à 7168 si le son a des trous ou si rien ne change.
- Interface plus simple, à la demande de l'utilisateur : micro à sélectionner en grand, presets en un clic, interrupteurs, conseil sur le niveau, version dans le titre et dans le nom du fichier.
- Installation et mises à jour, sur le modèle de LUCID-TEXT. Clé de signature propre à RUSTY-MIC : partie privée dans l'environnement `release` de GitHub, avec une copie chez le mainteneur, à garder hors ligne aussi. Le dépôt devient public : sans cela, le programme ne peut pas lire ses versions.
- Une copie plus ancienne que la 0.2.0 ne connaît pas `--quit` : l'installateur demande alors de la quitter à la main.
- Installateur vu en démonstration seulement.
- Pas essayé : « M'écouter », le menu de l'icône à la souris, le démarrage avec Windows, la comparaison avec OBS.
- Les micros virtuels de Steam et d'Oculus ne relaient pas le son : ils ne remplacent pas VB-CABLE pour les essais.
- RNNoise enlève bien un bruit de ventilateur (plus de 30 dB), mal un souffle parfaitement régulier. C'est son fonctionnement normal.
