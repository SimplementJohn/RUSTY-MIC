# Journal de bord

Où en est RUSTY-MIC, jour par jour. Le plus récent en premier. Les règles de tenue sont dans `CLAUDE.md`.

## Où on en est

- **Version publiée** : aucune.
- **À décider** : le son arrive environ 135 ms après le micro (but : 40 ms). VB-CABLE seul en prend 58. Voir plus bas.
- **Ensuite, dans l'ordre** (détail dans `ROADMAP.md`) :
  1. [ ] Délai : redémarrer Windows, puis remesurer avec la réserve de VB-CABLE à 2048
  2. [ ] Essais longs : deux heures, débranchement, veille, Discord et OBS
  3. [ ] Installation, désinstallation (le câble retrouve son nom), mises à jour signées
  4. [ ] Version 0.1.0, dépôt public

## 2026-12-29

- Début du projet : filtres et presets, moteur WASAPI, fenêtre, petit panneau, icône près de l'horloge.
- Essayé sous Windows 11 avec un vrai micro : la capture et les filtres marchent, aucun trou en 5 s, le bruit de la pièce disparaît. Lancement discret, second lancement, fermeture vers l'icône et panneau : bons.
- VB-CABLE installé. Le renommage écrivait un `VT_BSTR` : Windows l'accepte, mais le micro virtuel n'a alors plus de nom. Il faut un `VT_LPWSTR`. Le nom est maintenant relu après l'écriture. Essayé en vrai : bon.
- Un administrateur ne voit pas les lecteurs réseau de l'utilisateur : depuis un tel lecteur, une copie locale est lancée pour renommer. Pas essayé.
- Délai mesuré avec VB-CABLE, sans la réduction de bruit (qui ajoute 20 ms) : 133 à 138 ms. VB-CABLE seul : 57 à 60 ms, avec sa réserve d'usine de 7168 échantillons. Des réserves plus courtes chez nous gagnent 10 à 20 ms et créent des trous : pas gardé.
- Réserve de VB-CABLE passée de 7168 à 2048 (`HKLM\SOFTWARE\VB-Audio\Cable`, `VBAudioCableWDM_Latency`) sur le PC de développement. Sans effet avant le redémarrage de Windows : 73 ms pour le câble seul. À remesurer ensuite avec les exemples `cable` et `latency`, et à remettre à 7168 si le son a des trous ou si rien ne change.
- Interface plus simple, à la demande de l'utilisateur : micro à sélectionner en grand, presets en un clic, interrupteurs, conseil sur le niveau, version dans le titre et dans le nom du fichier.
- Pas essayé : « M'écouter », le menu de l'icône à la souris, le démarrage avec Windows, la comparaison avec OBS.
- Les micros virtuels de Steam et d'Oculus ne relaient pas le son : ils ne remplacent pas VB-CABLE pour les essais.
- RNNoise enlève bien un bruit de ventilateur (plus de 30 dB), mal un souffle parfaitement régulier. C'est son fonctionnement normal.
