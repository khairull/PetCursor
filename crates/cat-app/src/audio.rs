use cat_core::{Act, Animal};
use rodio::{Decoder, OutputStream, Sink};
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::mpsc::{self, Sender};
use std::time::Instant;

struct SoundJob {
    name: &'static str,
    volume: f32,
}

pub struct SoundPlayer {
    tx: Sender<SoundJob>,
    last_played: HashMap<&'static str, Instant>,
}

impl Default for SoundPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl SoundPlayer {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<SoundJob>();
        std::thread::Builder::new()
            .name("cat-audio".into())
            .spawn(move || {
                let Ok((_stream, handle)) = OutputStream::try_default() else {
                    return;
                };
                while let Ok(job) = rx.recv() {
                    let bytes = sound_bytes(job.name);
                    if let Ok(source) = Decoder::new_wav(Cursor::new(bytes)) {
                        if let Ok(sink) = Sink::try_new(&handle) {
                            sink.set_volume(job.volume.clamp(0.0, 1.0));
                            sink.append(source);
                            sink.detach();
                        }
                    }
                }
            })
            .ok();

        Self {
            tx,
            last_played: HashMap::new(),
        }
    }

    pub fn play(&mut self, act: Act, animal: Animal, volume: f32) {
        let Some(name) = sound_name(act, animal) else {
            return;
        };
        let now = Instant::now();
        if !name.starts_with("tap") {
            if let Some(prev) = self.last_played.get(name) {
                if now.duration_since(*prev).as_secs_f32() < 0.45 {
                    return;
                }
            }
        }
        self.last_played.insert(name, now);
        let _ = self.tx.send(SoundJob { name, volume });
    }

    pub fn play_ambient(&mut self, animal: Animal, volume: f32) {
        let name = match animal {
            Animal::Cat => "voice-cat",
            Animal::Dog => "voice-dog",
            Animal::Fox => "voice-fox",
            Animal::Bunny => "voice-bunny",
            Animal::Bear => "voice-bear",
            Animal::Picture => "voice-picture",
        };
        self.last_played.insert(name, Instant::now());
        let _ = self.tx.send(SoundJob { name, volume });
    }
}

fn sound_name(act: Act, animal: Animal) -> Option<&'static str> {
    match act {
        Act::LeftPaw | Act::BothPaws => Some("tap"),
        Act::RightPaw => Some("tap2"),
        Act::Roll => Some("roll"),
        Act::Purr => Some(match animal {
            Animal::Cat => "purr-cat",
            Animal::Dog => "purr-dog",
            Animal::Fox => "purr-fox",
            Animal::Bunny => "purr-bunny",
            Animal::Bear => "purr-bear",
            Animal::Picture => "purr-picture",
        }),
        Act::Fall => Some("fall"),
        Act::Meow => Some(match animal {
            Animal::Cat => "voice-cat",
            Animal::Dog => "voice-dog",
            Animal::Fox => "voice-fox",
            Animal::Bunny => "voice-bunny",
            Animal::Bear => "voice-bear",
            Animal::Picture => "voice-picture",
        }),
        _ => None,
    }
}

fn sound_bytes(name: &str) -> &'static [u8] {
    match name {
        "tap" => include_bytes!("../../../assets/Sounds/tap.wav"),
        "tap2" => include_bytes!("../../../assets/Sounds/tap2.wav"),
        "roll" => include_bytes!("../../../assets/Sounds/roll.wav"),
        "purr" | "purr-cat" => include_bytes!("../../../assets/Sounds/purr-cat.wav"),
        "purr-dog" => include_bytes!("../../../assets/Sounds/purr-dog.wav"),
        "purr-fox" => include_bytes!("../../../assets/Sounds/purr-fox.wav"),
        "purr-bunny" => include_bytes!("../../../assets/Sounds/purr-bunny.wav"),
        "purr-bear" => include_bytes!("../../../assets/Sounds/purr-bear.wav"),
        "purr-picture" => include_bytes!("../../../assets/Sounds/purr-picture.wav"),
        "fall" => include_bytes!("../../../assets/Sounds/fall.wav"),
        "voice-cat" => include_bytes!("../../../assets/Sounds/voice-cat.wav"),
        "voice-fox" => include_bytes!("../../../assets/Sounds/voice-fox.wav"),
        "voice-bunny" => include_bytes!("../../../assets/Sounds/voice-bunny.wav"),
        "voice-bear" => include_bytes!("../../../assets/Sounds/voice-bear.wav"),
        "voice-dog" => include_bytes!("../../../assets/Sounds/voice-dog.wav"),
        _ => include_bytes!("../../../assets/Sounds/voice-picture.wav"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_embedded_wavs_decode_cleanly() {
        for name in [
            "tap",
            "tap2",
            "roll",
            "purr",
            "purr-cat",
            "purr-dog",
            "purr-fox",
            "purr-bunny",
            "purr-bear",
            "purr-picture",
            "fall",
            "voice-cat",
            "voice-fox",
            "voice-bunny",
            "voice-bear",
            "voice-dog",
            "voice-picture",
        ] {
            let bytes = sound_bytes(name);
            let dec = Decoder::new_wav(Cursor::new(bytes));
            assert!(dec.is_ok(), "failed to decode {name}");
        }
    }
}
