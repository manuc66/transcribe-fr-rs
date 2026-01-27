
# Transcribe-fr-rs

The model is comming from here : <https://huggingface.co/bofenghuang/whisper-large-v3-french/tree/main>
You need to download the model and put it in the models/ folder with the name `whisper-large-v3-french.bin`

The audio files to transcribe must be in the audio/ folder.

The binary `whisper-cli.exe` must be in the bin/ folder. It have to come from : <https://github.com/ggml-org/whisper.cpp/releases> and I took this one: `whisper-bin-x64.zip` from the release v1.8.3.

Then just run the program with `cargo run --release` and the transcription will be in audio/input.wav.txt

## Configuration

Le programme inclut une vérification de mémoire avant le chargement du modèle. Le modèle large-v3 nécessite ~3.2 GB de RAM.

## ⚠️ Problème connu : Échec d'allocation mémoire

**État actuel :** Le programme compile et s'exécute correctement, mais échoue au chargement du modèle large-v3 avec l'erreur :

```text
ggml_backend_cpu_buffer_type_alloc_buffer: failed to allocate buffer of size 3094359040
```

Même avec 13+ GB de RAM disponible, l'allocation échoue. Ce problème semble lié à :

- Une limitation du runtime MinGW (le binaire whisper-cli.exe est compilé avec MinGW)
- Une fragmentation de la mémoire empêchant l'allocation d'un bloc contigu de 3GB
- Voir : <https://github.com/ggml-org/whisper.cpp/issues/3554>

**Solutions possibles :**

1. **Utiliser un modèle plus petit** : `whisper-medium`, `whisper-small` ou `whisper-base` (recommandé)
2. Télécharger une version CUDA/Vulkan de whisper-cli si vous avez un GPU compatible
3. Recompiler whisper.cpp avec MSVC au lieu de MinGW
4. Redémarrer l'ordinateur pour défragmenter la mémoire

## Audio Conversion

```sh
ffmpeg -i input.ogg -ar 16000 -ac 1 -c:a pcm_f32le input.wav
```

Whisper expects the audio in the following format:

- **Format:** WAV
- **Sample Rate:** 16 kHz
- **Channels:** Mono
- **Sample Format:** PCM float
