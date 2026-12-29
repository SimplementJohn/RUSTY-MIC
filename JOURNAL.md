# Journal de bord

Où en est RUSTY-MIC, jour par jour. Le plus récent en premier. Les règles de tenue sont dans `CLAUDE.md`.

## Où on en est

- **Version publiée** : aucune.
- **Bloqué** : VB-CABLE n'est pas installé sur le PC de développement. Le passage vers le micro virtuel, son délai et son nouveau nom ne sont donc pas essayés.
- **Ensuite, dans l'ordre** (détail dans `ROADMAP.md`) :
  1. [ ] Installer VB-CABLE, mesurer le délai (`latency`), essayer le renommage. Si l'un des deux ne va pas : en reparler avant la suite
  2. [ ] Essais longs : deux heures, débranchement, veille, Discord et OBS
  3. [ ] Installation, désinstallation, mises à jour signées
  4. [ ] Version 0.1.0, dépôt public

## 2026-12-29

- Début du projet : filtres et presets, moteur WASAPI, fenêtre, petit panneau, icône près de l'horloge.
- Essayé sous Windows 11 avec un vrai micro : la capture et les filtres marchent, aucun trou en 5 s, le bruit de la pièce disparaît. Lancement discret, second lancement, fermeture vers l'icône et panneau : bons.
- Pas essayé : tout ce qui demande VB-CABLE, « M'écouter », le menu de l'icône à la souris, le démarrage avec Windows, la comparaison avec OBS.
- Les micros virtuels de Steam et d'Oculus ne relaient pas le son : ils ne remplacent pas VB-CABLE pour les essais.
- RNNoise enlève bien un bruit de ventilateur (plus de 30 dB), mal un souffle parfaitement régulier. C'est son fonctionnement normal.
