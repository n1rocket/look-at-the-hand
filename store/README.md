# Microsoft Store submission kit

**Look at the Hand** · Windows Desktop x64 · Productivity · Free

Use the [MSIX guide](../docs/windows-store.md) for identity and audience settings. This directory contains draft listing text and 1600 × 900 screenshots. The charts contain fictional sign-ups. The captures use a clean X11 display with the live Slint panel and overlay. Compare with the Windows build before submitting and replace any shot that differs from the Windows experience. Include the app’s actual supported languages. See Microsoft's [listing guidance](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/add-and-edit-store-listing-info).

## Notes for certification

The app is a Rust Win32 desktop utility. It requests `runFullTrust` for a click-through, topmost layered window, system-wide shortcuts and a tray icon, all in the current user's session. It needs no administrator privileges or driver. It reads pointer position and mouse button activity for local visual effects. It does not record the screen or transmit input. Startup is optional and disabled by default.

Open the app from Start. Press Ctrl+Alt+H to follow the pointer, then left-click and right-click over an empty part of the desktop. Press Ctrl+Alt+J to tap the current spot six times. Move the mouse to see that the effect stays pinned. Press Ctrl+Alt+K to hide the hand. Close the panel, reopen from the tray, then quit from the tray menu. No login, sample account or network connection is required.

## English · en-US

**Short description** · Make your pointer easy to follow in presentations, tutorials and screen shares.

Put a cartoon glove over your desktop. Point to a number on a slide, highlight a click or hold the audience’s attention on one spot with six quick taps. The taps are visual and never click the slide. Share the entire display so everyone sees the glove.

Choose a color and size, customize the shortcuts or use reduced motion. Look at the Hand works offline and keeps your preferences on your PC.

**Search terms** · pointer, presentation, screen sharing, mouse, teaching, click effects, tutorial

[Six taps on a chart](en/attention.png) · [Left-click ripple](en/left.png) · [Right-click frame and settings](en/right.png)

## Español · es-ES

**Descripción breve** · Haz que sea fácil seguir el puntero al presentar, grabar un tutorial o compartir pantalla.

Señala una cifra con un guante de dibujos animados. Cada clic se distingue por su efecto. Con un atajo, la mano da seis golpecitos en el mismo sitio aunque muevas el ratón. Los golpes son visuales y nunca avanzan la diapositiva. Comparte la pantalla completa para que los demás vean la mano.

Elige el tamaño y el color, personaliza los atajos o reduce el movimiento. La aplicación funciona sin conexión y guarda las preferencias en tu equipo.

**Palabras clave** · puntero, presentación, compartir pantalla, ratón, clases, clic, tutorial

[Seis golpes sobre un gráfico](es/attention.png) · [Ondas del clic izquierdo](es/left.png) · [Clic derecho y ajustes](es/right.png)

## Français · fr-FR

**Description courte** · Rendez votre pointeur facile à suivre pendant les présentations, les cours et les partages d’écran.

Montrez un chiffre avec un gant de dessin animé. Les clics gauche et droit ont chacun leur effet. Un raccourci permet de tapoter six fois au même endroit, même si vous déplacez la souris. Ces gestes ne déclenchent aucun clic. Partagez l’écran entier pour que tout le monde voie le gant.

Réglez la taille, la couleur et les raccourcis ou réduisez les animations. L’application fonctionne hors ligne et conserve vos préférences sur votre ordinateur.

**Mots-clés** · pointeur, présentation, partage d’écran, souris, cours, clic, tutoriel

[Six petits coups](fr/attention.png) · [Ondes du clic gauche](fr/left.png) · [Clic droit et réglages](fr/right.png)

## Deutsch · de-DE

**Kurzbeschreibung** · Machen Sie den Mauszeiger bei Präsentationen, Tutorials und Bildschirmfreigaben gut sichtbar.

Zeigen Sie mit einem Comic-Handschuh auf eine Zahl. Linke und rechte Mausklicks haben eigene Effekte. Per Tastenkürzel tippt die Hand sechsmal auf dieselbe Stelle, auch wenn Sie die Maus bewegen. Dabei wird kein Klick ausgelöst. Geben Sie den gesamten Bildschirm frei, damit alle den Handschuh sehen.

Wählen Sie Größe, Farbe und Tastenkürzel oder reduzieren Sie die Bewegung. Die App funktioniert offline und speichert Ihre Einstellungen auf Ihrem PC.

**Suchbegriffe** · Mauszeiger, Präsentation, Bildschirmfreigabe, Maus, Unterricht, Klick, Anleitung

[Sechsmal tippen](de/attention.png) · [Linksklick mit Wellen](de/left.png) · [Rechtsklick und Einstellungen](de/right.png)

## Italiano · it-IT

**Descrizione breve** · Rendi il puntatore facile da seguire durante le presentazioni, le lezioni e la condivisione dello schermo.

Indica un numero con un guanto da cartone animato. Il clic sinistro e quello destro hanno effetti diversi. Con una scorciatoia, la mano dà sei colpetti nello stesso punto anche se sposti il mouse. I colpetti non generano clic. Condividi lo schermo intero per mostrare il guanto a tutti.

Scegli dimensioni e colore, personalizza le scorciatoie o riduci il movimento. L’app funziona offline e salva le preferenze sul tuo PC.

**Parole chiave** · puntatore, presentazione, condivisione schermo, mouse, lezioni, clic, tutorial

[Sei colpetti sul grafico](it/attention.png) · [Onde del clic sinistro](it/left.png) · [Clic destro e impostazioni](it/right.png)

## Português · pt-PT

**Descrição breve** · Torne o ponteiro fácil de seguir em apresentações, tutoriais e partilhas de ecrã.

Aponte para um número com uma luva de desenho animado. Os cliques esquerdo e direito têm efeitos diferentes. Com um atalho, a mão dá seis toques no mesmo ponto mesmo que mova o rato. Os toques não geram cliques. Partilhe o ecrã inteiro para que todos vejam a luva.

Escolha o tamanho e a cor, personalize os atalhos ou reduza o movimento. A aplicação funciona sem ligação à Internet e guarda as preferências no computador.

**Palavras-chave** · ponteiro, apresentação, partilha de ecrã, rato, aulas, clique, tutorial

[Seis toques no gráfico](pt/attention.png) · [Ondas do clique esquerdo](pt/left.png) · [Clique direito e definições](pt/right.png)
