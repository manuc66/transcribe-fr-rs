use anyhow::{Result, bail};
use std::env;
use std::process::Command;
use std::path::PathBuf;
use sysinfo::System;

fn main() -> Result<()> {
    let base: PathBuf = find_base_dir();

    println!("Base dir utilisée: {:?}", base);

    // Vérifier la mémoire disponible (le modèle large-v3 nécessite ~3GB)
    let mut sys = System::new_all();
    sys.refresh_memory();
    let available_mb = sys.available_memory() / 1024 / 1024;
    let required_mb = 3200; // 3.2 GB pour le modèle large-v3
    
    println!("Mémoire disponible: {} MB", available_mb);
    println!("Mémoire requise: {} MB", required_mb);
    
    if available_mb < required_mb {
        bail!(
            "Mémoire insuffisante! Disponible: {} MB, Requis: {} MB.\n\
            Libérez de la mémoire ou utilisez un modèle plus petit (medium/small/base).",
            available_mb, required_mb
        );
    }

    let whisper_path = base.join("bin/whisper-cli.exe");
    let model_path = base.join("models/whisper-large-v3-french.bin");
    let audio_path = base.join("audio/input.wav");

    // Vérifications
    if !whisper_path.exists() {
        bail!("whisper-cli.exe introuvable: {:?}", whisper_path);
    }
    if !model_path.exists() {
        bail!("modèle ggml-large-v3.bin introuvable: {:?}", model_path);
    }
    if !audio_path.exists() {
        bail!("input.wav introuvable: {:?}", audio_path);
    }

    // Appel Whisper
    // Essayer avec GPU d'abord (peut mieux gérer la mémoire)
    let status = Command::new(&whisper_path)
        .args([
            "-m", model_path.to_str().unwrap(),
            "-f", audio_path.to_str().unwrap(),
            "-l", "fr",
            "--output-txt",
        ])
        .status()?;

    if !status.success() {
        bail!("whisper-cli a échoué");
    }

    println!("✅ Transcription terminée");
    Ok(())
}


/// Trouve une racine "logique" pour le projet / binaire.
/// - en dev (cargo run) : racine du repo
/// - en prod (exe lancé) : dossier de lancement
pub fn find_base_dir() -> PathBuf {
    // 1️⃣ Candidat : dossier courant (cargo run depuis la racine)
    if let Ok(cwd) = env::current_dir() {
        if cwd.join("Cargo.toml").exists() {
            return cwd;
        }
    }

    // 2️⃣ Candidat : dossier du binaire
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.to_path_buf();
        }
    }

    // 3️⃣ Fallback (très rare)
    env::current_dir().unwrap()
}