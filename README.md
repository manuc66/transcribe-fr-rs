
# Transcribe-fr-rs

The model is comming from here : https://huggingface.co/bofenghuang/whisper-large-v3-french/tree/main
You need to download the model and put it in the models/ folder with the name `whisper-large-v3-french.bin`

The audio files to transcribe must be in the audio/ folder.

The binary `whisper-cli.exe` must be in the bin/ folder. It have to come from : https://github.com/ggml-org/whisper.cpp/releases and I took this one: `whisper-bin-x64.zip ` from the release v1.8.3.

Then just run the program with `cargo run --release` and the transcription will be in audio/input.wav.txt

I did this to convert the ogg audio file to the best wav expectd format by whisper:

```sh
ffmpeg -i input.ogg -ar 16000 -ac 1 -c:a pcm_f32le input.wav
```

Whisper expects the audio in the following format:

- **Format:** WAV
- **Sample Rate:** 16 kHz
- **Channels:** Mono
- **Sample Format:** PCM float
