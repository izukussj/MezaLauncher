
🎯 Objectif du projet

Créer une application cross-platform (macOS, Windows, Linux) permettant de piloter localement OpenSimulator sans XAMPP ni configuration manuelle.
L’application doit :
	•	Lancer / arrêter les services OpenSim (Grid, Region, Library) via une interface graphique simple.
	•	Être portable (pas d’installation système).
	•	Ne nécessiter aucun port ouvert.
	•	Offrir un tunnel sécurisé (ngrok) pour l’accès distant ponctuel.
	•	Être extensible pour intégrer plus tard le Meza Web3D Manager & Social (WordPress ou front custom).

⚡ POC Quickstart

1. Installer Node.js LTS, Rust (via rustup) et `cargo tauri`.
2. Exécuter `npm install` pour récupérer les dépendances front + Tauri.
3. Lancer le POC :
   - `npm run dev` pour le front seul (utile pour affiner le design).
   - `npm run tauri:dev` pour démarrer l’application native avec Tauri.
4. Mettre à jour `DEFAULT_OPENSIM_ROOT` dans `src-tauri/main.rs` si votre OpenSim est ailleurs.
5. Tester les boutons Start/Stop en pointant vers une installation OpenSim locale.

⚠️ Astuce : en mode `npm run dev`, les commandes restent désactivées et les logs affichent un rappel d’exécuter l’application via Tauri.

⸻

🧱 Pré-requis plateforme

Avant d’intégrer Meza Launcher avec l’écosystème Web3D/WordPress, valider les briques suivantes :
	•	OpenSimulator en mode Standalone ou ROBUST, relié à MySQL/MariaDB et testé (voir Configuration & ROBUST sur opensimulator.org).
	•	Un environnement WordPress local opérationnel (MAMP, XAMPP, Docker, ou `wp-env`).
	•	Un connecteur sécurisé entre WordPress et la base OpenSim (plugin REST ou service backend) avec stockage côté serveur des identifiants (`host`, `db`, `user`, `pass`).
	•	Gestion des secrets (fichier `.env`, coffre ou équivalent) et rôles WordPress limitant l’accès aux données OpenSim.
	•	Scripts ou checklists de provisioning/verif pour confirmer que les services ROBUST et la synchronisation WordPress ↔ OpenSim fonctionnent avant chaque démo.

⸻

⚙️ Architecture technique

1. Technologies

Composant	Choix	Raison
Frontend	React + TypeScript + TailwindCSS	Rapidité de dev, modularité, style responsive
Backend	Tauri (Rust)	Léger, cross-platform, natif, sécurisé
Communication	Tauri Commands (IPC)	Évite HTTP → pas de port réseau
Internationalisation	@tauri-apps/api/os + JSON locales	Auto-détection de la langue système
Base locale	SQLite (via Prisma ou simple JSON config)	Stockage des préférences utilisateur
Tunnel optionnel	ngrok (CLI ou SDK Node)	Publication externe sans port ouvert
Gestion des processus	std::process::Command (Rust)	Exécution directe des binaires .NET / OpenSim
Logging	stdout → stream Tauri → React console	Temps réel + scroll auto


⸻

🧩 Structure du projet

meza-launcher/
├── src/
│   ├── components/
│   │   ├── ControlPanel.tsx      # Start / Stop / Logs
│   │   ├── ConfigPanel.tsx       # Chemins, options DB, langue
│   │   └── TunnelPanel.tsx       # Bouton ngrok + lien public
│   ├── pages/
│   │   └── Home.tsx
│   ├── i18n/
│   │   ├── fr.json
│   │   └── en.json
│   └── main.tsx
├── src-tauri/
│   ├── main.rs                   # Backend Rust
│   ├── commands/
│   │   ├── grid.rs
│   │   ├── region.rs
│   │   ├── library.rs
│   │   ├── logs.rs
│   │   └── tunnel.rs
│   └── tauri.conf.json
├── public/
│   └── icons/
└── package.json


⸻

🚀 MVP (POC) — Étape 1

Fonctionnalités
	•	✅ Démarrer et arrêter OpenSim Grid / Region.
	•	✅ Afficher la sortie console en temps réel.
	•	✅ Interface minimaliste avec 3 boutons :
	•	Start Grid
	•	Start Region
	•	Stop All
	•	✅ Support macOS (ARM64) et Windows.
	•	✅ Auto-détection de la langue système (FR/EN).

Commandes Tauri (Rust)

#[tauri::command]
fn start_grid() {
    std::process::Command::new("dotnet")
        .arg("OpenSim.dll")
        .current_dir("/Users/seydinadiop/Projects/opensim/bin")
        .spawn()
        .expect("Failed to start grid");
}

#[tauri::command]
fn stop_all() {
    // TODO: Graceful kill all running OpenSim processes
}

UI minimale

<Button onClick={() => invoke("start_grid")}>Start Grid</Button>
<Button onClick={() => invoke("start_region")}>Start Region</Button>
<Button onClick={() => invoke("stop_all")}>Stop All</Button>
<textarea id="logs" className="w-full h-64 bg-black text-green-400 font-mono"></textarea>


⸻

🧠 Étape 2 — Configuration et Persistance

Nouvelles fonctionnalités
	•	Sauvegarde du chemin vers OpenSim (/path/to/opensim/bin).
	•	Sélection du backend (SQLite ou MariaDB).
	•	Choix du mode :
	•	Standalone
	•	Grid/ROBUST
	•	Détection automatique du binaire (OpenSim.dll).
	•	Config persistée dans :

~/.meza-launcher/config.json



⸻

🌐 Étape 3 — Tunnel sécurisé (ngrok / Cloudflare)

But

Permettre à l’utilisateur de rendre sa grille locale accessible à distance, sans ouvrir de port.

Implémentation
	•	Frontend : bouton “🔗 Enable Tunnel”
	•	Backend : exécution du CLI ngrok via Tauri Shell

std::process::Command::new("ngrok")
    .args(&["http", "9000"])
    .spawn()
    .expect("Failed to start ngrok");


	•	Récupération du lien public via ngrok api ou parsing stdout.
	•	Affichage du lien public dans la UI.

⸻

🧩 Étape 4 — Interface avancée

Objectifs
	•	Séparer les contrôles Grid / Region / Library.
	•	Indicateurs d’état (Running / Stopped / Error).
	•	Logs unifiés.
	•	Menu “Settings” avec :
	•	langue,
	•	DB provider,
	•	chemins personnalisés,
	•	thème (dark / light).

⸻

🧱 Étape 5 — Intégration Web3D Manager & Social

Objectifs
	•	Ajouter une section “Web Manager” :
	•	ouvre le navigateur sur le site WordPress / Meza.
	•	ou charge un iframe local vers le front du manager.
	•	Synchronisation légère via API REST :
	•	création utilisateur,
	•	import/export régions.

⸻

🧰 Étape 6 — Packaging et distribution

Plateforme	Commande	Sortie
macOS ARM64	npm run tauri build --target aarch64-apple-darwin	.app portable
Windows	npm run tauri build --target x86_64-pc-windows-msvc	.exe portable
Linux	npm run tauri build --target x86_64-unknown-linux-gnu	binaire .AppImage

	•	Signature optionnelle (code signing).
	•	Distribution via GitHub Releases.

⸻

🧩 Étape 7 — Road to Beta

TODO avant Beta
	•	Gestion multi-régions (multi-process).
	•	Monitoring basique (CPU/RAM OpenSim).
	•	Détection d’erreurs (segfault, port already used).
	•	Sauvegardes automatiques (OAR/IAR).
	•	Export config JSON.

⸻

🔐 Sécurité
	•	Aucun port réseau local ouvert (IPC Tauri seulement).
	•	Aucune donnée envoyée en externe sans action explicite.
	•	Tunnel sécurisé (HTTPS ngrok / Cloudflare).
	•	Permissions limitées aux répertoires utilisateur.

⸻

🌍 Internationalisation

Langue	Statut
Français	✅
Anglais	✅
Espagnol	⏳ (facile à ajouter)


⸻

🧪 Tests & QA
	•	Vérifier compatibilité macOS 14+, Windows 10+, Ubuntu 22.04.
	•	Tests de lancement OpenSim avec SQLite et MariaDB.
	•	Vérifier persistance de config entre sessions.
	•	Simuler crashs et vérifier redémarrage safe.

⸻

🧭 Vision long terme
	•	Transformer le Launcher en hub complet Meza Web3D :
	•	gestion de la grille,
	•	interface admin,
	•	lien direct avec WordPress / Meza Social,
	•	intégration d’un “ActivityPub node”.
	•	Publication open source sur GitHub/GitLab.
	•	Licence MIT / Apache 2.0.
