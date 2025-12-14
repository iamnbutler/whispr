# whispr

Rust client for OpenAI's Audio API.

```toml
[dependencies]
whispr = "0.1"
tokio = { version = "1", features = ["full"] }
```

## Text to Speech

```rust
use whispr::{Client, TtsModel, Voice, voice_prompts};

#[tokio::main]
async fn main() -> Result<(), whispr::Error> {
    let client = Client::from_env()?; // reads OPENAI_API_KEY

    let audio = client
        .speech()
        .text("Hello, world!")
        .voice(Voice::Nova)
        .model(TtsModel::Gpt4oMiniTts)
        .instructions(voice_prompts::FITNESS_COACH) // or any string
        .generate()
        .await?;

    std::fs::write("out.mp3", &audio)?;
    Ok(())
}
```

## Speech to Text

```rust
let result = client
    .transcription()
    .file("audio.mp3").await?
    .language("en")
    .transcribe()
    .await?;

println!("{}", result.text);
```

## Audio to Audio

```rust
let (transcript, audio) = client.audio_to_audio("input.mp3").await?;
```
