use std::io::Cursor;

use symphonia::core::{
    errors::Error,
    formats::{TrackType, probe::Hint},
    io::MediaSourceStream,
};

pub fn load_wav(bytes: &[u8]) -> Result<(Vec<f32>, u32), Box<dyn std::error::Error>> {
    let mut reader = hound::WavReader::new(bytes)?;
    let spec = reader.spec();
    if spec.bits_per_sample != 16 || spec.sample_format != hound::SampleFormat::Int {
        return Err("seul le WAV 16 bits est géré".into());
    }
    let samples = reader
        .samples::<i16>()
        .map(|s| s.map(|v| v as f32 / 32768.0))
        .collect::<Result<Vec<f32>, _>>()?;

    let mono = samples
        .chunks(spec.channels as usize)
        .map(|b| b.iter().sum::<f32>() / b.len() as f32)
        .collect();

    Ok((mono, spec.sample_rate))
}

pub fn encode_wav(samples: &[f32], sample_rate: u32) -> Result<Vec<u8>, hound::Error> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut bytes = Vec::new();
    {
        let mut writer = hound::WavWriter::new(Cursor::new(&mut bytes), spec)?;
        for &sample in samples {
            let clamped = sample.clamp(-1.0, 1.0);
            let value = (clamped * i16::MAX as f32) as i16;
            writer.write_sample(value)?;
        }
        writer.finalize()?;
    }

    Ok(bytes)
}

pub fn load_audio(bytes: &[u8]) -> Result<(Vec<f32>, u32), Box<dyn std::error::Error>> {
    let cursor = Cursor::new(bytes.to_vec());
    let mss = MediaSourceStream::new(Box::new(cursor), Default::default());

    let hint = Hint::new();
    // hint.with_extension("mp3");

    let mut format = symphonia::default::get_probe().probe(
        &hint,
        mss,
        Default::default(),
        Default::default(),
    )?;

    let track = format
        .default_track(TrackType::Audio)
        .ok_or("Aucune piste audio détectée")?;

    let audio = track
        .codec_params
        .as_ref()
        .ok_or("pas de codec")?
        .audio()
        .ok_or("pas d'audio")?;

    let channels = audio
        .channels
        .clone()
        .ok_or("Nombre de canaux indétectables")?;

    let sample_rate = audio.sample_rate.clone().unwrap_or(48_000);

    let mut decoder =
        symphonia::default::get_codecs().make_audio_decoder(audio, &Default::default())?;

    let track_id = track.id;

    let mut samples = Vec::new();

    loop {
        let packet = match match format.next_packet() {
            Ok(p) => p,
            Err(Error::ResetRequired) => continue,
            Err(err) => return Err(err.into()),
        } {
            Some(p) => p,
            None => break, // fin normale
        };

        if packet.track_id != track_id {
            continue; // ce packet n'appartient pas à mes samples
        }

        match decoder.decode(&packet) {
            Ok(decoded_packet) => {
                let mut sample_buf: Vec<f32> = Vec::new();
                decoded_packet.copy_to_vec_interleaved(&mut sample_buf);
                samples.extend_from_slice(&sample_buf);
            }
            Err(Error::DecodeError(_) | Error::IoError(_)) => continue,
            Err(err) => return Err(err.into()),
        }
    }

    // conversion en mono
    let mono = samples
        .chunks(channels.count())
        .map(|b| b.iter().sum::<f32>() / b.len() as f32)
        .collect();

    Ok((mono, sample_rate))
}
